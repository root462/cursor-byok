//! Builds the top-level server router.

use crate::{cursor::transport::TransportRegistry, network::NetworkClients, Result};

pub fn router(
    registry: TransportRegistry,
    clients: NetworkClients,
    remote: Option<&crate::remote::RemoteControl>,
) -> Result<axum::Router> {
    let router = super::cursor::router(registry, clients)?;
    Ok(match remote {
        Some(remote) => router.merge(remote.presence_router()),
        None => router,
    })
}
