//! Fetches and selects versions from the community plugin registry.
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::manifest::{parse_version, validate_id, version_at_least};
use crate::{network, store::Store, Error, Result};

const REGISTRY_URLS: &[&str] = &[
    "https://cdn.jsdelivr.net/gh/root462/cursor-byok-plugins@main/registry.json",
    "https://raw.githubusercontent.com/root462/cursor-byok-plugins/main/registry.json",
];
const REGISTRY_TIMEOUT: Duration = Duration::from_secs(8);
const MAX_REGISTRY_BYTES: usize = 2 * 1024 * 1024;
const RESERVED_PREFIX: &str = "dev.cursorbyok.";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryDocument {
    pub schema_version: u32,
    #[serde(default)]
    pub plugins: Vec<RegistryPlugin>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryPlugin {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub summary: serde_json::Value,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub versions: Vec<RegistryVersion>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryVersion {
    pub version: String,
    pub min_app_version: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityPlugin {
    pub id: String,
    pub name: String,
    pub summary: serde_json::Value,
    pub author: Option<String>,
    pub license: Option<String>,
    pub homepage: Option<String>,
    pub installed_version: Option<String>,
    pub latest_version: Option<String>,
    pub latest_min_app_version: Option<String>,
    pub update_available: bool,
}

pub async fn fetch(store: &Store) -> Result<RegistryDocument> {
    let client = network::client_builder(store).await?.build()?;
    let mut last_error = None;
    for url in REGISTRY_URLS {
        match fetch_from(&client, url).await {
            Ok(document) => return Ok(document),
            Err(error) => {
                tracing::warn!(%error, url, "plugin registry source failed");
                last_error = Some(error);
            }
        }
    }
    Err(last_error.unwrap_or_else(|| Error::Config("no plugin registry source available".into())))
}

async fn fetch_from(client: &reqwest::Client, url: &str) -> Result<RegistryDocument> {
    let response = client
        .get(url)
        .timeout(REGISTRY_TIMEOUT)
        .send()
        .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::Config(format!(
            "plugin registry returned HTTP {status} from {url}"
        )));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_REGISTRY_BYTES as u64)
    {
        return Err(Error::Config(
            "plugin registry response is larger than allowed".into(),
        ));
    }
    let bytes = response.bytes().await?;
    if bytes.len() > MAX_REGISTRY_BYTES {
        return Err(Error::Config(
            "plugin registry response is larger than allowed".into(),
        ));
    }
    let document: RegistryDocument = serde_json::from_slice(&bytes)?;
    validate_document(&document)?;
    Ok(document)
}

fn valid_summary(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::String(text) => !text.trim().is_empty(),
        serde_json::Value::Object(map) => {
            !map.is_empty()
                && map
                    .values()
                    .all(|entry| entry.as_str().is_some_and(|text| !text.trim().is_empty()))
        }
        _ => false,
    }
}

fn validate_document(document: &RegistryDocument) -> Result<()> {
    if document.schema_version != 1 {
        return Err(Error::Config(format!(
            "unsupported plugin registry schema version {}",
            document.schema_version
        )));
    }
    for plugin in &document.plugins {
        validate_id(&plugin.id, "registry plugin id")?;
        if plugin.id.starts_with(RESERVED_PREFIX) {
            return Err(Error::Config(format!(
                "registry plugin '{}' uses the reserved namespace",
                plugin.id
            )));
        }
        if !valid_summary(&plugin.summary) {
            return Err(Error::Config(format!(
                "registry plugin '{}' has an invalid summary",
                plugin.id
            )));
        }
        for version in &plugin.versions {
            if parse_version(&version.version).is_none() {
                return Err(Error::Config(format!(
                    "registry plugin '{}' has invalid version '{}'",
                    plugin.id, version.version
                )));
            }
            if parse_version(&version.min_app_version).is_none() {
                return Err(Error::Config(format!(
                    "registry plugin '{}' version '{}' has invalid minAppVersion",
                    plugin.id, version.version
                )));
            }
            if !version.url.starts_with("https://") {
                return Err(Error::Config(format!(
                    "registry plugin '{}' version '{}' must use an HTTPS download URL",
                    plugin.id, version.version
                )));
            }
            let checksum_ok = version.sha256.len() == 64
                && version
                    .sha256
                    .chars()
                    .all(|character| character.is_ascii_hexdigit());
            if !checksum_ok {
                return Err(Error::Config(format!(
                    "registry plugin '{}' version '{}' has an invalid sha256",
                    plugin.id, version.version
                )));
            }
        }
    }
    Ok(())
}

pub fn latest_compatible<'a>(
    plugin: &'a RegistryPlugin,
    app_version: &str,
) -> Option<&'a RegistryVersion> {
    plugin
        .versions
        .iter()
        .filter(|version| version_at_least(app_version, &version.min_app_version))
        .max_by_key(|version| parse_version(&version.version).unwrap_or((0, 0, 0)))
}

pub fn select_version<'a>(
    plugin: &'a RegistryPlugin,
    requested: Option<&str>,
    app_version: &str,
) -> Result<&'a RegistryVersion> {
    let Some(requested) = requested else {
        return latest_compatible(plugin, app_version).ok_or_else(|| {
            Error::Config(format!(
                "plugin '{}' has no version compatible with app version {app_version}",
                plugin.id
            ))
        });
    };
    let version = plugin
        .versions
        .iter()
        .find(|version| version.version == requested)
        .ok_or_else(|| Error::RunNotFound(format!("plugin {} version {requested}", plugin.id)))?;
    if !version_at_least(app_version, &version.min_app_version) {
        return Err(Error::Config(format!(
            "plugin '{}' {} requires app version {} or newer (current {app_version})",
            plugin.id, version.version, version.min_app_version
        )));
    }
    Ok(version)
}

pub fn installed_view(
    plugin: &RegistryPlugin,
    installed_version: Option<String>,
    app_version: &str,
) -> CommunityPlugin {
    let latest = latest_compatible(plugin, app_version);
    let update_available =
        installed_version
            .as_deref()
            .zip(latest)
            .is_some_and(|(installed, latest)| {
                parse_version(&latest.version) > parse_version(installed)
            });
    CommunityPlugin {
        id: plugin.id.clone(),
        name: plugin.name.clone(),
        summary: plugin.summary.clone(),
        author: plugin.author.clone(),
        license: plugin.license.clone(),
        homepage: plugin.homepage.clone(),
        installed_version,
        latest_version: latest.map(|version| version.version.clone()),
        latest_min_app_version: latest.map(|version| version.min_app_version.clone()),
        update_available,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin() -> RegistryPlugin {
        RegistryPlugin {
            id: "com.example.echo".into(),
            name: "Echo".into(),
            summary: serde_json::json!({ "en": "Echo", "zh": "回显" }),
            author: None,
            license: None,
            homepage: None,
            versions: vec![
                RegistryVersion {
                    version: "0.1.0".into(),
                    min_app_version: "1.0.0".into(),
                    url: "https://example.com/echo-0.1.0.zip".into(),
                    sha256: "a".repeat(64),
                    size: 10,
                },
                RegistryVersion {
                    version: "0.2.0".into(),
                    min_app_version: "2.0.0".into(),
                    url: "https://example.com/echo-0.2.0.zip".into(),
                    sha256: "b".repeat(64),
                    size: 20,
                },
            ],
        }
    }

    #[test]
    fn selects_the_highest_version_the_app_supports() {
        let plugin = plugin();
        assert_eq!(
            latest_compatible(&plugin, "1.5.0").map(|version| version.version.as_str()),
            Some("0.1.0")
        );
        assert_eq!(
            latest_compatible(&plugin, "2.0.0").map(|version| version.version.as_str()),
            Some("0.2.0")
        );
        assert!(select_version(&plugin, None, "0.9.0").is_err());
    }

    #[test]
    fn reports_updates_only_when_registry_is_newer() {
        let plugin = plugin();
        let view = installed_view(&plugin, Some("0.1.0".into()), "1.5.0");
        assert!(!view.update_available);
        assert_eq!(view.latest_version.as_deref(), Some("0.1.0"));

        let view = installed_view(&plugin, Some("0.0.9".into()), "1.5.0");
        assert!(view.update_available);
    }

    fn document(plugin: RegistryPlugin) -> RegistryDocument {
        RegistryDocument {
            schema_version: 1,
            plugins: vec![plugin],
        }
    }

    #[test]
    fn accepts_a_valid_registry_document() {
        validate_document(&document(plugin())).unwrap();
    }

    #[test]
    fn rejects_reserved_ids_and_insecure_downloads() {
        let mut reserved = plugin();
        reserved.id = "dev.cursorbyok.echo".into();
        assert!(validate_document(&document(reserved)).is_err());

        let mut insecure = plugin();
        insecure.versions[0].url = "http://example.com/echo.zip".into();
        assert!(validate_document(&document(insecure)).is_err());
    }
}
