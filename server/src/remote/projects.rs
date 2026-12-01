//! Reads which projects were taken out of Cursor's Agents Window, so a phone lists the same ones.
use std::{collections::BTreeSet, path::Path};

use sqlx::{sqlite::SqliteConnectOptions, ConnectOptions, Row as _};

use crate::Result;

const REMOVED_PROJECTS: &str = "cursor/glass.removedProjects";

/// The project folders the Agents Window no longer lists; none when Cursor's state is not there.
pub(super) async fn removed(state_db: &Path) -> Result<BTreeSet<String>> {
    if !state_db.is_file() {
        return Ok(BTreeSet::new());
    }
    let mut connection = SqliteConnectOptions::new()
        .filename(state_db)
        .read_only(true)
        .connect()
        .await?;
    let value: Option<String> = sqlx::query("SELECT value FROM ItemTable WHERE key = ?")
        .bind(REMOVED_PROJECTS)
        .fetch_optional(&mut connection)
        .await?
        .map(|row| row.get(0));
    Ok(value.as_deref().map(paths).unwrap_or_default())
}

/// The folders of a removed-projects list, which is a JSON array of projects.
fn paths(value: &str) -> BTreeSet<String> {
    serde_json::from_str::<serde_json::Value>(value)
        .ok()
        .and_then(|listed| {
            listed.as_array().map(|projects| {
                projects
                    .iter()
                    .filter_map(|project| {
                        let folder = &project["workspaceIdentifier"]["uri"]["fsPath"];
                        folder.as_str().map(str::to_owned)
                    })
                    .collect()
            })
        })
        .unwrap_or_default()
}

#[cfg(test)]
pub(super) mod testing {
    use super::*;

    /// Cursor's state with these projects taken out of its Agents Window.
    pub async fn removed_state(paths: &[&str]) -> std::path::PathBuf {
        let path = tempfile::tempdir().unwrap().keep().join("state.vscdb");
        let mut connection = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .connect()
            .await
            .unwrap();
        sqlx::query("CREATE TABLE ItemTable (key TEXT, value TEXT)")
            .execute(&mut connection)
            .await
            .unwrap();
        let listed = paths
            .iter()
            .map(|path| serde_json::json!({"workspaceIdentifier": {"uri": {"fsPath": path}}}))
            .collect::<Vec<_>>();
        sqlx::query("INSERT INTO ItemTable VALUES (?, ?)")
            .bind(REMOVED_PROJECTS)
            .bind(serde_json::Value::Array(listed).to_string())
            .execute(&mut connection)
            .await
            .unwrap();
        path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_folders_of_well_formed_projects_are_read() {
        let listed = r#"[
            {"type":"workspace","name":"test01","workspaceIdentifier":{"uri":{"fsPath":"/w/test01"}}},
            {"type":"workspace","workspaceIdentifier":{"uri":{}}},
            {"type":"workspace"}
        ]"#;
        assert_eq!(paths(listed), BTreeSet::from(["/w/test01".to_owned()]));
        assert!(paths("not json").is_empty());
    }

    #[tokio::test]
    async fn a_state_database_without_the_key_removes_nothing() {
        let path = tempfile::tempdir().unwrap().keep().join("state.vscdb");
        let mut connection = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .connect()
            .await
            .unwrap();
        sqlx::query("CREATE TABLE ItemTable (key TEXT, value TEXT)")
            .execute(&mut connection)
            .await
            .unwrap();
        assert!(removed(&path).await.unwrap().is_empty());
        sqlx::query("INSERT INTO ItemTable VALUES (?, ?)")
            .bind(REMOVED_PROJECTS)
            .bind(r#"[{"workspaceIdentifier":{"uri":{"fsPath":"/w/gone"}}}]"#)
            .execute(&mut connection)
            .await
            .unwrap();
        assert_eq!(
            removed(&path).await.unwrap(),
            BTreeSet::from(["/w/gone".to_owned()])
        );
        assert!(removed(Path::new("/nowhere/state.vscdb"))
            .await
            .unwrap()
            .is_empty());
    }
}
