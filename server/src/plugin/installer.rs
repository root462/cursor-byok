//! Downloads, verifies, and installs community plugin archives.
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use tokio::task;

use super::{community::RegistryVersion, manifest::PluginManifest};
use crate::{config, network, store::Store, Error, Result};

const ARCHIVE_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_ARCHIVE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_EXTRACTED_BYTES: u64 = 64 * 1024 * 1024;
const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_FILES: usize = 2048;
const RESERVED_PREFIX: &str = "dev.cursorbyok.";

pub(super) struct StagedPlugin {
    root: PathBuf,
    source: PathBuf,
    pub manifest: PluginManifest,
    committed: bool,
}

impl StagedPlugin {
    pub fn source(&self) -> &Path {
        &self.source
    }

    pub fn entry(&self) -> PathBuf {
        self.source.join(&self.manifest.entry)
    }

    pub async fn commit(self) -> Result<PathBuf> {
        let installed = installed_dir()?;
        self.commit_to(&installed).await
    }

    async fn commit_to(mut self, installed: &Path) -> Result<PathBuf> {
        tokio::fs::create_dir_all(installed).await?;
        let destination = installed.join(&self.manifest.id);
        let removed = installed.join(format!(".removed-{}", uuid::Uuid::new_v4()));
        let backup = if destination.exists() {
            tokio::fs::rename(&destination, &removed).await?;
            Some(removed)
        } else {
            None
        };
        match tokio::fs::rename(&self.source, &destination).await {
            Ok(()) => {
                self.committed = true;
                let _ = tokio::fs::remove_dir_all(&self.root).await;
                if let Some(removed) = backup {
                    let _ = tokio::fs::remove_dir_all(removed).await;
                }
                Ok(destination)
            }
            Err(error) => {
                if let Some(removed) = backup {
                    let _ = tokio::fs::rename(removed, &destination).await;
                }
                Err(error.into())
            }
        }
    }
}

impl Drop for StagedPlugin {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
}

pub(super) async fn stage(
    store: &Store,
    plugin_id: &str,
    expected_version: &str,
    version: &RegistryVersion,
) -> Result<StagedPlugin> {
    let archive = download(store, version).await?;
    stage_archive(archive, plugin_id, expected_version, staging_dir()?).await
}

async fn stage_archive(
    archive: Vec<u8>,
    plugin_id: &str,
    expected_version: &str,
    root: PathBuf,
) -> Result<StagedPlugin> {
    let extraction_root = root.clone();
    let extracted = task::spawn_blocking(move || extract(&archive, &extraction_root)).await;
    let (source, manifest) = match extracted {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => {
            let _ = fs::remove_dir_all(&root);
            return Err(error);
        }
        Err(error) => {
            let _ = fs::remove_dir_all(&root);
            return Err(Error::Config(format!(
                "plugin extraction task failed: {error}"
            )));
        }
    };
    if manifest.id != plugin_id {
        let _ = fs::remove_dir_all(&root);
        return Err(Error::Config(format!(
            "plugin archive contains '{}' instead of '{plugin_id}'",
            manifest.id
        )));
    }
    if manifest.version != expected_version {
        let _ = fs::remove_dir_all(&root);
        return Err(Error::Config(format!(
            "plugin archive contains version '{}' instead of '{expected_version}'",
            manifest.version
        )));
    }
    Ok(StagedPlugin {
        root,
        source,
        manifest,
        committed: false,
    })
}

async fn download(store: &Store, version: &RegistryVersion) -> Result<Vec<u8>> {
    let url = url::Url::parse(&version.url)
        .map_err(|error| Error::Config(format!("invalid plugin download URL: {error}")))?;
    if url.scheme() != "https" {
        return Err(Error::Config("plugin download URL must use HTTPS".into()));
    }
    if version.size > MAX_ARCHIVE_BYTES {
        return Err(Error::Config(format!(
            "plugin archive is larger than {MAX_ARCHIVE_BYTES} bytes"
        )));
    }
    let client = network::client_builder(store)
        .await?
        .timeout(ARCHIVE_TIMEOUT)
        .build()?;
    let response = client.get(url).send().await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::Config(format!(
            "plugin download returned HTTP {status}"
        )));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_ARCHIVE_BYTES)
    {
        return Err(Error::Config(
            "plugin archive is larger than allowed".into(),
        ));
    }
    let mut stream = response.bytes_stream();
    let mut archive = Vec::with_capacity(version.size as usize);
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        if archive.len() as u64 + chunk.len() as u64 > MAX_ARCHIVE_BYTES {
            return Err(Error::Config(
                "plugin archive is larger than allowed".into(),
            ));
        }
        archive.extend_from_slice(&chunk);
    }
    if archive.len() as u64 != version.size {
        return Err(Error::Config(format!(
            "plugin archive size mismatch: expected {}, got {}",
            version.size,
            archive.len()
        )));
    }
    let digest = hex::encode(Sha256::digest(&archive));
    if digest != version.sha256.to_ascii_lowercase() {
        return Err(Error::Config("plugin archive checksum mismatch".into()));
    }
    Ok(archive)
}

fn extract(archive: &[u8], root: &Path) -> Result<(PathBuf, PluginManifest)> {
    fs::create_dir_all(root)?;
    let mut zip = zip::ZipArchive::new(io::Cursor::new(archive))
        .map_err(|error| Error::Config(format!("invalid plugin archive: {error}")))?;
    if zip.len() > MAX_FILES {
        return Err(Error::Config(format!(
            "plugin archive contains more than {MAX_FILES} entries"
        )));
    }
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|error| Error::Config(format!("invalid plugin archive: {error}")))?;
        let relative = entry
            .enclosed_name()
            .ok_or_else(|| Error::Config("plugin archive contains an unsafe path".into()))?;
        if let Some(mode) = entry.unix_mode() {
            let kind = mode & 0o170000;
            if kind == 0o120000 {
                return Err(Error::Config(
                    "plugin archive contains a symbolic link".into(),
                ));
            }
            if kind != 0 && kind != 0o100000 && kind != 0o040000 {
                return Err(Error::Config(
                    "plugin archive contains an unsupported file type".into(),
                ));
            }
        }
        let destination = root.join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(&destination)?;
            continue;
        }
        if entry.size() > MAX_FILE_BYTES {
            return Err(Error::Config(format!(
                "plugin file '{}' is larger than allowed",
                relative.display()
            )));
        }
        total = total.saturating_add(entry.size());
        if total > MAX_EXTRACTED_BYTES {
            return Err(Error::Config(
                "plugin archive expands beyond the allowed size".into(),
            ));
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::File::create(&destination)?;
        io::copy(&mut entry, &mut file)?;
    }
    let source = plugin_source(root)?;
    let manifest: PluginManifest = serde_json::from_slice(&fs::read(source.join("plugin.json"))?)?;
    manifest.validate(&source)?;
    if manifest.id.starts_with(RESERVED_PREFIX) {
        return Err(Error::Config(format!(
            "plugin '{}' uses the reserved namespace",
            manifest.id
        )));
    }
    Ok((source, manifest))
}

fn plugin_source(root: &Path) -> Result<PathBuf> {
    if root.join("plugin.json").is_file() {
        return Ok(root.to_path_buf());
    }
    let mut directories = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            directories.push(entry.path());
        }
    }
    if directories.len() == 1 && directories[0].join("plugin.json").is_file() {
        return Ok(directories.remove(0));
    }
    Err(Error::Config(
        "plugin archive must contain plugin.json at its root or inside a single top-level directory"
            .into(),
    ))
}

fn staging_dir() -> Result<PathBuf> {
    let root = config::managed_data_dir()?.join("plugins/staging");
    fs::create_dir_all(&root)?;
    Ok(root.join(uuid::Uuid::new_v4().to_string()))
}

fn installed_dir() -> Result<PathBuf> {
    let directory = config::managed_data_dir()?.join("plugins/installed");
    fs::create_dir_all(&directory)?;
    Ok(directory)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        for (name, content) in files {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    const MANIFEST: &[u8] = br#"{
        "apiVersion": 1,
        "id": "com.example.echo",
        "name": "Echo",
        "version": "0.1.0",
        "icon": "assets/echo.svg",
        "entry": "main.ts",
        "permissions": { "network": ["api.example.com"] }
    }"#;

    #[test]
    fn extracts_a_plugin_inside_a_single_top_level_directory() {
        let directory = tempfile::tempdir().unwrap();
        let bytes = archive(&[
            ("pkg/plugin.json", MANIFEST),
            ("pkg/main.ts", b"export default {};"),
            ("pkg/assets/echo.svg", b"<svg/>"),
        ]);
        let (source, manifest) = extract(&bytes, directory.path()).unwrap();
        assert_eq!(manifest.id, "com.example.echo");
        assert_eq!(source, directory.path().join("pkg"));
        assert!(source.join("main.ts").is_file());
    }

    #[test]
    fn rejects_paths_that_escape_the_archive_root() {
        let directory = tempfile::tempdir().unwrap();
        let bytes = archive(&[("../evil.txt", b"no")]);
        assert!(extract(&bytes, directory.path()).is_err());
    }

    #[test]
    fn rejects_archives_without_a_plugin_manifest() {
        let directory = tempfile::tempdir().unwrap();
        let bytes = archive(&[("pkg/main.ts", b"export default {};")]);
        assert!(extract(&bytes, directory.path()).is_err());
    }

    #[tokio::test]
    async fn stages_and_replaces_an_installed_plugin() {
        let directory = tempfile::tempdir().unwrap();
        let installed = directory.path().join("installed");
        let files = |main: &'static [u8]| {
            vec![
                ("pkg/plugin.json", MANIFEST),
                ("pkg/main.ts", main),
                ("pkg/assets/echo.svg", b"<svg/>"),
            ]
        };
        let staged = stage_archive(
            archive(&files(b"export default 1;")),
            "com.example.echo",
            "0.1.0",
            directory.path().join("staging-one"),
        )
        .await
        .unwrap();
        let destination = staged.commit_to(&installed).await.unwrap();
        assert_eq!(
            fs::read_to_string(destination.join("main.ts")).unwrap(),
            "export default 1;"
        );

        let staged = stage_archive(
            archive(&files(b"export default 2;")),
            "com.example.echo",
            "0.1.0",
            directory.path().join("staging-two"),
        )
        .await
        .unwrap();
        let destination = staged.commit_to(&installed).await.unwrap();
        assert_eq!(
            fs::read_to_string(destination.join("main.ts")).unwrap(),
            "export default 2;"
        );
        assert_eq!(fs::read_dir(&installed).unwrap().count(), 1);
    }
}
