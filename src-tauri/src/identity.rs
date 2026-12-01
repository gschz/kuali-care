use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::Manager;

const CONTRIBUTOR_FILE: &str = "contributor.json";

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContributorIdentity {
    pub fingerprint: String,
    pub source: String,
}

fn contributor_path(data_dir: &PathBuf) -> PathBuf {
    data_dir.join(CONTRIBUTOR_FILE)
}

pub fn read_identity(path: &PathBuf) -> Option<ContributorIdentity> {
    let contents = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&contents).ok()
}

pub fn write_identity(path: &PathBuf, identity: &ContributorIdentity) -> Result<(), String> {
    let contents = serde_json::to_string_pretty(identity).map_err(|e| e.to_string())?;
    std::fs::write(path, contents).map_err(|e| e.to_string())
}

pub fn generate_fingerprint() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn get_or_create_fingerprint(data_dir: &PathBuf) -> Result<String, String> {
    let path = contributor_path(data_dir);

    if let Some(identity) = read_identity(&path) {
        return Ok(identity.fingerprint);
    }

    let identity = ContributorIdentity {
        fingerprint: generate_fingerprint(),
        source: "desktop".to_string(),
    };

    write_identity(&path, &identity)?;
    Ok(identity.fingerprint)
}

#[tauri::command(rename_all = "snake_case")]
pub async fn get_or_create_fingerprint_command(
    app_handle: tauri::AppHandle,
) -> Result<String, String> {
    let data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo obtener el directorio de datos: {e}"))?;
    std::fs::create_dir_all(&data_dir)
        .map_err(|e| format!("No se pudo crear el directorio de datos: {e}"))?;
    get_or_create_fingerprint(&data_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_or_create_fingerprint_creates_and_reuses_identity() {
        let tmp = std::env::temp_dir().join("kuali-care-identity-test");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let first = get_or_create_fingerprint(&tmp).unwrap();
        assert!(!first.is_empty());

        let second = get_or_create_fingerprint(&tmp).unwrap();
        assert_eq!(first, second);

        let path = contributor_path(&tmp);
        let identity = read_identity(&path).unwrap();
        assert_eq!(identity.fingerprint, first);
        assert_eq!(identity.source, "desktop");

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
