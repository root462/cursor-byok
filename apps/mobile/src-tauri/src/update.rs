//! Checks the release manifest for this Cnod build and opens a matching download.
use std::{collections::HashMap, time::Duration};

use semver::Version;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

const MANIFEST: &str =
    "https://raw.githubusercontent.com/root462/cursor-byok/master/apps/mobile/updates.json";
const DOWNLOADS: &str = "https://github.com/root462/cursor-byok/releases/download";

type Releases = HashMap<String, String>;

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub(crate) enum Update {
    Unsupported,
    Unpublished,
    Current,
    Available { version: String },
}

fn target() -> Option<(&'static str, &'static str)> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("android", "aarch64") => Some(("android-aarch64", "apk")),
        ("macos", "aarch64") => Some(("darwin-aarch64", "dmg")),
        ("macos", "x86_64") => Some(("darwin-x86_64", "dmg")),
        _ => None,
    }
}

fn available(releases: &Releases, target: &str, installed: &Version) -> Result<Update, String> {
    let Some(published) = releases.get(target) else {
        return Ok(Update::Unpublished);
    };
    let published = Version::parse(published).map_err(|error| error.to_string())?;
    Ok(if published.cmp_precedence(installed).is_gt() {
        Update::Available {
            version: published.to_string(),
        }
    } else {
        Update::Current
    })
}

#[tauri::command]
pub(crate) async fn check_update(app: AppHandle) -> Result<Update, String> {
    let Some((target, _)) = target() else {
        return Ok(Update::Unsupported);
    };
    let releases = reqwest::Client::new()
        .get(MANIFEST)
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| error.to_string())?
        .json::<Releases>()
        .await
        .map_err(|error| error.to_string())?;
    available(&releases, target, &app.package_info().version)
}

fn download_url(
    version: &str,
    installed: &Version,
    target: &str,
    ext: &str,
) -> Result<String, String> {
    let version = Version::parse(version).map_err(|error| error.to_string())?;
    if !version.cmp_precedence(installed).is_gt() {
        return Err("the version is not newer than this build".into());
    }
    Ok(format!("{DOWNLOADS}/cnod-v{version}/Cnod-{target}.{ext}"))
}

#[tauri::command]
pub(crate) fn open_update(app: AppHandle, version: String) -> Result<(), String> {
    let (target, ext) = target().ok_or("updates are not published for this platform")?;
    let url = download_url(&version, &app.package_info().version, target, ext)?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_only_the_installed_platform_and_compares_semver() {
        let published = Releases::from([("android-aarch64".into(), "0.1.0".into())]);
        let installed = |version| Version::parse(version).unwrap();
        let check = |target, version| available(&published, target, &installed(version)).unwrap();
        assert_eq!(check("darwin-aarch64", "0.1.0-beta"), Update::Unpublished);
        assert_eq!(check("android-aarch64", "0.1.0"), Update::Current);
        assert_eq!(check("android-aarch64", "0.1.0+local"), Update::Current);
        assert_eq!(check("android-aarch64", "0.1.1"), Update::Current);
        assert_eq!(
            check("android-aarch64", "0.1.0-beta"),
            Update::Available {
                version: "0.1.0".into()
            }
        );
    }

    #[test]
    fn downloads_are_pinned_to_cnod_and_require_a_newer_version() {
        let installed = Version::new(0, 1, 0);
        let url = |version| download_url(version, &installed, "android-aarch64", "apk");
        assert_eq!(
            url("0.1.1").unwrap(),
            format!("{DOWNLOADS}/cnod-v0.1.1/Cnod-android-aarch64.apk")
        );
        assert!(url("0.1.0").is_err());
        assert!(url("https://example.com/").is_err());
    }
}
