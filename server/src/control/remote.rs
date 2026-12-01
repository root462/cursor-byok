//! Local-only remote-control management. The phone and tunnel never use this router.
use std::time::Duration;

use axum::{
    extract::{Path, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Extension, Json, Router,
};
use serde::Deserialize;

use crate::{
    network::NetworkClients,
    remote::{PairingLink, RemoteControl, RemoteStatus},
    store::RelaySettings,
    Result,
};

const CNOD_MANIFEST: &str =
    "https://raw.githubusercontent.com/root462/cursor-byok/master/apps/mobile/updates.json";

pub(crate) fn router(remote: RemoteControl, clients: NetworkClients) -> Router {
    Router::new()
        .route("/__byok-api__/api/remote", get(status).put(set_enabled))
        .route("/__byok-api__/api/remote/android-apk", get(android_apk))
        .route("/__byok-api__/api/remote/relay", put(set_relay))
        .route("/__byok-api__/api/remote/pairing", post(pair))
        .route(
            "/__byok-api__/api/remote/devices/{id}",
            delete(remove_device),
        )
        .layer(Extension(clients))
        .layer(middleware::from_fn(local_page))
        .with_state(remote)
}

#[derive(Deserialize)]
struct CnodReleases {
    #[serde(rename = "android-aarch64")]
    android: Option<String>,
}

async fn android_apk(
    Extension(clients): Extension<NetworkClients>,
) -> std::result::Result<Json<Option<String>>, StatusCode> {
    let unavailable = |_: reqwest::Error| StatusCode::BAD_GATEWAY;
    let releases = clients
        .default_client()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?
        .get(CNOD_MANIFEST)
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(unavailable)?
        .json::<CnodReleases>()
        .await
        .map_err(unavailable)?;
    releases
        .android
        .as_deref()
        .map(android_apk_url)
        .transpose()
        .map(Json)
}

fn android_apk_url(version: &str) -> std::result::Result<String, StatusCode> {
    if !version.starts_with(|c: char| c.is_ascii_digit())
        || !version
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-+".contains(&c))
    {
        return Err(StatusCode::BAD_GATEWAY);
    }
    Ok(format!(
        "https://github.com/root462/cursor-byok/releases/download/cnod-v{version}/Cnod-android-aarch64.apk"
    ))
}

async fn local_page(request: Request, next: Next) -> Response {
    let headers = request.headers();
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .or_else(|| {
            request
                .uri()
                .authority()
                .map(|authority| authority.as_str())
        });
    let trusted = host
        .and_then(|value| value.parse::<axum::http::uri::Authority>().ok())
        .is_some_and(|host| matches!(host.host(), "127.0.0.1" | "[::1]" | "localhost"));
    let same_site = headers
        .get("sec-fetch-site")
        .is_none_or(|value| value == "same-origin");
    let same_origin = headers.get(header::ORIGIN).is_none_or(|origin| {
        host.is_some_and(|host| origin.as_bytes() == format!("http://{host}").as_bytes())
    });
    if !trusted || !same_site || !same_origin {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    response
}

#[derive(Deserialize)]
struct EnableInput {
    enabled: bool,
}

async fn status(State(remote): State<RemoteControl>) -> Result<Json<RemoteStatus>> {
    Ok(Json(remote.status().await?))
}

async fn set_enabled(
    State(remote): State<RemoteControl>,
    Json(input): Json<EnableInput>,
) -> Result<Json<RemoteStatus>> {
    if input.enabled {
        remote.enable().await?;
    } else {
        remote.disable().await?;
    }
    status(State(remote)).await
}

async fn set_relay(
    State(remote): State<RemoteControl>,
    Json(relay): Json<RelaySettings>,
) -> Result<Json<RemoteStatus>> {
    remote.set_relay(relay).await?;
    status(State(remote)).await
}

async fn pair(State(remote): State<RemoteControl>) -> Result<Json<PairingLink>> {
    Ok(Json(remote.pairing_link().await?))
}

async fn remove_device(
    State(remote): State<RemoteControl>,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    remote.remove_device(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use tower::ServiceExt;

    use super::*;

    #[test]
    fn android_download_uses_the_versioned_cnod_asset() {
        let releases: CnodReleases =
            serde_json::from_str(r#"{"android-aarch64":"0.1.1","darwin-aarch64":"0.2.0"}"#)
                .unwrap();
        assert_eq!(
            android_apk_url(releases.android.as_deref().unwrap()).unwrap(),
            "https://github.com/root462/cursor-byok/releases/download/cnod-v0.1.1/Cnod-android-aarch64.apk"
        );
        let releases: CnodReleases = serde_json::from_str("{}").unwrap();
        assert!(releases.android.is_none());
        for invalid in ["", "../desktop", "1/../../other", "1?query"] {
            assert!(android_apk_url(invalid).is_err());
        }
    }

    #[tokio::test]
    async fn management_accepts_only_local_same_origin_requests() {
        let router = Router::new()
            .route("/pair", post(|| async { StatusCode::OK }))
            .layer(middleware::from_fn(local_page));
        for (host, origin, site, expected) in [
            (
                "127.0.0.1:3000",
                "http://127.0.0.1:3000",
                "same-origin",
                StatusCode::OK,
            ),
            (
                "127.0.0.1:3000",
                "http://127.0.0.1:3001",
                "same-site",
                StatusCode::FORBIDDEN,
            ),
            (
                "example.test:3000",
                "http://example.test:3000",
                "same-origin",
                StatusCode::FORBIDDEN,
            ),
        ] {
            let response = router
                .clone()
                .oneshot(
                    Request::post("/pair")
                        .header(header::HOST, host)
                        .header(header::ORIGIN, origin)
                        .header("sec-fetch-site", site)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
            if expected == StatusCode::OK {
                assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            }
        }
    }
}
