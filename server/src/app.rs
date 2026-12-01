//! Assembles server dependencies and starts the application services.
use std::{future::IntoFuture, net::SocketAddr, time::Duration};

use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use crate::{
    api,
    config::{Config, ConsoleSource},
    control,
    cursor::{
        prompting::{PromptAssets, PromptCompiler},
        transport::TransportRegistry,
    },
    local_app::CursorHarness,
    plugin::{PluginRegistry, PluginRuntime},
    provider::ProviderRouter,
    search::WebCache,
    store::Store,
    Result,
};

pub struct App {
    config: Config,
    router: axum::Router,
    registry: TransportRegistry,
    harness: CursorHarness,
    control: control::ControlService,
    remote: Option<crate::remote::RemoteControl>,
    service_addr: crate::local_app::ServiceAddr,
    store: Store,
}

impl App {
    pub async fn new(mut config: Config) -> Result<Self> {
        let store = Store::connect(&config.database_url).await?;
        if config.use_persisted_ports {
            config
                .listen_addr
                .set_port(store.port_settings().await?.service_port);
        }
        let assets = PromptAssets::embedded()?;
        let compiler = PromptCompiler::new(assets);
        let plugin_runtime = PluginRuntime::managed()?;
        let plugins = PluginRegistry::managed(
            store.clone(),
            plugin_runtime.clone(),
            config.app_version.clone(),
        )?;
        let clients = crate::network::NetworkClients::new(store.clone());
        let provider = std::sync::Arc::new(ProviderRouter::new(
            store.clone(),
            plugins.clone(),
            clients.clone(),
            config.provider_request_timeout,
            config.provider_stream_idle_timeout,
        ));
        let byok = api::byok::router(
            store.clone(),
            plugins.clone(),
            provider.clone(),
            Some(api::byok::NativeForwarder::new(
                store.clone(),
                clients.clone(),
                config.provider_request_timeout,
                config.provider_stream_idle_timeout,
            )),
        );
        let registry = TransportRegistry::with_plugins(
            store.clone(),
            provider.clone(),
            compiler,
            WebCache::managed()?,
            plugins.clone(),
            crate::config::managed_data_dir()?.join("rules"),
        );
        let remote = config.listen_addr.ip().is_loopback().then(|| {
            crate::remote::RemoteControl::new(
                store.clone(),
                plugins.clone(),
                registry.message_modes().clone(),
                registry.live().clone(),
            )
        });
        let service_addr = crate::local_app::ServiceAddr::default();
        let control = control::ControlService::new(
            store.clone(),
            service_addr.clone(),
            provider,
            plugin_runtime,
            plugins,
            clients.clone(),
            registry.runtime_compatibility().clone(),
        )?;
        let harness = control.cursor_harness().clone();
        let mut router =
            api::router(registry.clone(), clients.clone(), remote.as_ref())?.merge(byok);
        if let Some(remote) = &remote {
            router = router.merge(control::remote::router(remote.clone(), clients));
        }
        router = match &config.console {
            Some(ConsoleSource::Directory(directory)) => {
                router.merge(control::web_router(control.clone(), directory))
            }
            Some(ConsoleSource::Proxy(target)) => {
                router.merge(control::proxy_web_router(control.clone(), target.clone()))
            }
            None => router.merge(control::api_router(control.clone())),
        };
        Ok(Self {
            router,
            registry,
            harness,
            control,
            remote,
            service_addr,
            store,
            config,
        })
    }

    pub fn merge_router(mut self, router: axum::Router) -> Self {
        self.router = self.router.merge(router);
        self
    }

    pub async fn bind(&self) -> Result<TcpListener> {
        let requested = self.config.listen_addr;
        let listener = bind_service_listener(requested, self.config.use_persisted_ports).await?;
        let address = listener.local_addr()?;
        self.store.set_service_port(address.port()).await?;
        self.service_addr.set(address);
        // 监听端口此时才确定，Claude / Codex 写出的网关地址必须以它为准。
        self.control.spawn_client_harness_sync();
        Ok(listener)
    }

    pub fn harness(&self) -> CursorHarness {
        self.harness.clone()
    }

    pub fn store(&self) -> Store {
        self.store.clone()
    }

    pub async fn serve(self) -> Result<()> {
        let listener = self.bind().await?;
        let shutdown = CancellationToken::new();
        let signal_shutdown = shutdown.clone();
        let running = self.serve_on(listener, shutdown);
        tokio::pin!(running);
        tokio::select! {
            result = &mut running => result,
            () = shutdown_signal() => {
                tracing::info!("shutdown signal received; cancelling active runs");
                signal_shutdown.cancel();
                running.await
            }
        }
    }

    pub async fn serve_on(self, listener: TcpListener, shutdown: CancellationToken) -> Result<()> {
        let address = listener.local_addr()?;
        let remote = self.remote;
        if remote.is_some() && !address.ip().is_loopback() {
            return Err(crate::Error::Config(
                "remote control requires a loopback management listener".into(),
            ));
        }
        let restore = tokio::spawn({
            let remote = remote.clone();
            async move {
                if let Some(remote) = remote {
                    if let Err(error) = remote.restore().await {
                        tracing::warn!(%error, "failed to restore remote control");
                    }
                }
            }
        });
        self.registry.web_cache().set_service_addr(address);
        self.harness.set_backend_addr(address);
        tracing::info!(%address, "cursor server listening");
        let registry = self.registry;
        let harness = self.harness;
        let graceful = shutdown.clone();
        let server = axum::serve(listener, self.router)
            .with_graceful_shutdown(async move {
                graceful.cancelled().await;
            })
            .into_future();
        tokio::pin!(server);

        let (result, stopping) = tokio::select! {
            result = &mut server => (result, false),
            () = shutdown.cancelled() => (Ok(()), true),
        };
        restore.abort();
        let _ = restore.await;
        if let Some(remote) = &remote {
            remote.shutdown().await;
        }
        if let Err(error) = harness.disable().await {
            tracing::warn!(%error, "failed to disable Cursor harness during shutdown");
        }
        result?;
        if stopping {
            registry.shutdown().await;
            match tokio::time::timeout(Duration::from_secs(10), &mut server).await {
                Ok(result) => result?,
                Err(_) => tracing::warn!("graceful shutdown timed out; forcing server close"),
            }
        }
        Ok(())
    }
}

async fn bind_service_listener(
    requested: SocketAddr,
    allow_random_fallback: bool,
) -> Result<TcpListener> {
    match TcpListener::bind(requested).await {
        Ok(listener) => Ok(listener),
        Err(error) if allow_random_fallback && requested.port() != 0 => {
            tracing::warn!(%requested, %error, "configured service port unavailable; selecting a random port");
            Ok(TcpListener::bind(SocketAddr::new(requested.ip(), 0)).await?)
        }
        Err(error) => Err(error.into()),
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
}
