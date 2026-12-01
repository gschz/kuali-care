use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};

use crate::dictionary::DictionaryEntry;

pub const STATUS_ACTIVE: &str = "ACTIVE";
pub const STATUS_EXPORTED: &str = "EXPORTED";
pub const STATUS_SUPERSEDED: &str = "SUPERSEDED";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalContribution {
    pub id: i64,
    pub language_code: String,
    pub spanish_text: String,
    pub translated_text: String,
    pub category: String,
    pub notes: String,
    pub corrects_entry: Option<String>,
    pub status: String,
    pub fingerprint: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewLocalContribution {
    pub language_code: String,
    pub spanish_text: String,
    pub translated_text: String,
    pub category: String,
    pub notes: String,
    pub corrects_entry: Option<String>,
}

fn iso_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, min, s) = (rem / 3_600, (rem % 3_600) / 60, rem % 60);

    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{s:02}Z")
}

fn db_path() -> Option<PathBuf> {
    crate::corpus::data_dir().map(|dir| dir.join(crate::history::DB_FILE_NAME))
}

pub fn open_connection() -> Result<Connection, String> {
    let path = db_path()
        .ok_or_else(|| "El directorio de datos de la app aún no está inicializado.".to_string())?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear el directorio de datos: {}", e))?;
    }

    let conn =
        Connection::open(&path).map_err(|e| format!("No se pudo abrir la base local: {}", e))?;

    init_schema(&conn)?;

    Ok(conn)
}

fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS local_contributions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            language_code TEXT NOT NULL,
            spanish_text TEXT NOT NULL,
            translated_text TEXT NOT NULL,
            category TEXT NOT NULL,
            notes TEXT NOT NULL,
            corrects_entry TEXT,
            status TEXT NOT NULL,
            fingerprint TEXT,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_local_contributions_status
            ON local_contributions (status);
        ",
    )
    .map_err(|e| format!("Error al inicializar el esquema de contribuciones: {}", e))?;

    Ok(())
}

fn row_to_contribution(row: &rusqlite::Row<'_>) -> Result<LocalContribution, rusqlite::Error> {
    Ok(LocalContribution {
        id: row.get(0)?,
        language_code: row.get(1)?,
        spanish_text: row.get(2)?,
        translated_text: row.get(3)?,
        category: row.get(4)?,
        notes: row.get(5)?,
        corrects_entry: row.get(6)?,
        status: row.get(7)?,
        fingerprint: row.get(8)?,
        created_at: row.get(9)?,
    })
}

const SELECT_COLUMNS: &str = "id, language_code, spanish_text, translated_text, category, notes, corrects_entry, status, fingerprint, created_at FROM local_contributions";

pub fn list_contributions(
    conn: &Connection,
    status: Option<&str>,
) -> Result<Vec<LocalContribution>, String> {
    let (sql, values): (String, Vec<&str>) = match status {
        Some(status) => (
            format!("SELECT {SELECT_COLUMNS} WHERE status = ?1 ORDER BY id DESC"),
            vec![status],
        ),
        None => (
            format!("SELECT {SELECT_COLUMNS} ORDER BY id DESC"),
            Vec::new(),
        ),
    };

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("No se pudo preparar la consulta de contribuciones: {}", e))?;

    let rows = stmt
        .query_map(rusqlite::params_from_iter(values), row_to_contribution)
        .map_err(|e| format!("No se pudo listar las contribuciones: {}", e))?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Error al leer contribuciones: {}", e))
}

fn supported_language_codes() -> Vec<String> {
    crate::get_engine()
        .list_languages()
        .into_iter()
        .map(|lang| lang.code)
        .collect()
}

fn validate(
    language_code: &str,
    spanish_text: &str,
    translated_text: &str,
    category: &str,
) -> Result<(), String> {
    if spanish_text.trim().is_empty() {
        return Err("El texto en español no puede estar vacío.".to_string());
    }
    if translated_text.trim().is_empty() {
        return Err("La traducción propuesta no puede estar vacía.".to_string());
    }
    if category.trim().is_empty() {
        return Err("La categoría no puede estar vacía.".to_string());
    }
    let canonical = crate::packages::canonical_language_code(language_code);
    if !supported_language_codes()
        .iter()
        .any(|code| code == &canonical)
    {
        return Err(format!("Lengua no soportada: '{}'.", language_code));
    }
    Ok(())
}

pub fn insert_contribution(
    conn: &Connection,
    input: &NewLocalContribution,
) -> Result<LocalContribution, String> {
    let created_at = iso_now();

    conn.execute(
        "INSERT INTO local_contributions (
            language_code, spanish_text, translated_text, category,
            notes, corrects_entry, status, fingerprint, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8)",
        params![
            crate::packages::canonical_language_code(&input.language_code),
            input.spanish_text,
            input.translated_text,
            input.category,
            input.notes,
            input.corrects_entry,
            STATUS_ACTIVE,
            created_at,
        ],
    )
    .map_err(|e| format!("No se pudo guardar la contribución: {}", e))?;

    Ok(LocalContribution {
        id: conn.last_insert_rowid(),
        language_code: crate::packages::canonical_language_code(&input.language_code),
        spanish_text: input.spanish_text.clone(),
        translated_text: input.translated_text.clone(),
        category: input.category.clone(),
        notes: input.notes.clone(),
        corrects_entry: input.corrects_entry.clone(),
        status: STATUS_ACTIVE.to_string(),
        fingerprint: None,
        created_at,
    })
}

pub fn update_contribution(
    conn: &Connection,
    contribution: &LocalContribution,
) -> Result<LocalContribution, String> {
    validate(
        &contribution.language_code,
        &contribution.spanish_text,
        &contribution.translated_text,
        &contribution.category,
    )?;

    let updated = conn
        .execute(
            "UPDATE local_contributions
             SET language_code = ?1, spanish_text = ?2, translated_text = ?3,
                 category = ?4, notes = ?5, corrects_entry = ?6, status = ?7
             WHERE id = ?8",
            params![
                contribution.language_code,
                contribution.spanish_text,
                contribution.translated_text,
                contribution.category,
                contribution.notes,
                contribution.corrects_entry,
                STATUS_ACTIVE,
                contribution.id,
            ],
        )
        .map_err(|e| format!("No se pudo actualizar la contribución: {}", e))?;

    if updated == 0 {
        return Err(format!("La contribución {} no existe.", contribution.id));
    }

    let mut updated = contribution.clone();
    updated.status = STATUS_ACTIVE.to_string();
    Ok(updated)
}

pub fn delete_contribution(conn: &Connection, id: i64) -> Result<bool, String> {
    let deleted = conn
        .execute("DELETE FROM local_contributions WHERE id = ?1", params![id])
        .map_err(|e| format!("No se pudo eliminar la contribución: {}", e))?;

    Ok(deleted > 0)
}

pub(crate) fn active_contributions_as_dictionary() -> Vec<DictionaryEntry> {
    let path = match db_path() {
        Some(path) => path,
        None => return Vec::new(),
    };

    let conn = match Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(conn) => conn,
        Err(_) => return Vec::new(),
    };

    let rows = match list_contributions(&conn, Some(STATUS_ACTIVE)) {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("Ignorando contribuciones locales ilegibles: {}", e);
            return Vec::new();
        }
    };

    rows.iter()
        .map(|c| {
            let mut translations = HashMap::from([
                ("es".to_string(), c.spanish_text.clone()),
                (
                    crate::packages::canonical_language_code(&c.language_code),
                    c.translated_text.clone(),
                ),
            ]);
            translations.shrink_to_fit();
            DictionaryEntry {
                id: 2_000_000i32 + i32::try_from(c.id).unwrap_or(0),
                concept: c.spanish_text.clone(),
                translations,
                categoria: c.category.clone(),
                notas: c.notes.clone(),
            }
        })
        .collect()
}

pub fn supersede_on_lexicon_import(pkg: &crate::packages::LexiconPackage) {
    let conn = match open_connection() {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("Auto-superseión de contribuciones omitida: {}", e);
            return;
        }
    };

    match supersede_in_connection(&conn, pkg) {
        Ok(count) if count > 0 => {
            eprintln!(
                "Auto-superseión: {} contribuciones pasaron a SUPERSEDED.",
                count
            );
        }
        Ok(_) => {}
        Err(e) => eprintln!("Auto-superseión de contribuciones omitida: {}", e),
    }
}

fn supersede_in_connection(
    conn: &Connection,
    pkg: &crate::packages::LexiconPackage,
) -> Result<usize, String> {
    let Some(lang) = pkg.header.language_code.as_deref() else {
        return Ok(0);
    };
    let lang = crate::packages::canonical_language_code(lang);

    let norm = |s: &str| s.trim().to_lowercase();
    let active = list_contributions(conn, Some(STATUS_ACTIVE))?;

    let mut ids: Vec<i64> = Vec::new();
    for translation in &pkg.translations {
        if translation.status != "APPROVED"
            || crate::packages::canonical_language_code(&translation.language_code) != lang
        {
            continue;
        }
        let Some(concept) = pkg.concepts.iter().find(|c| c.id == translation.concept_id) else {
            continue;
        };

        for contribution in &active {
            if crate::packages::canonical_language_code(&contribution.language_code) == lang
                && norm(&contribution.spanish_text) == norm(&concept.spanish_text)
                && norm(&contribution.translated_text) == norm(&translation.text)
                && !ids.contains(&contribution.id)
            {
                ids.push(contribution.id);
            }
        }
    }

    let mut superseded = 0;
    for id in ids {
        superseded += conn
            .execute(
                "UPDATE local_contributions SET status = ?1 WHERE id = ?2 AND status = ?3",
                params![STATUS_SUPERSEDED, id, STATUS_ACTIVE],
            )
            .map_err(|e| format!("No se pudo marcar la contribución como SUPERSEDED: {}", e))?;
    }

    Ok(superseded)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportedHeader {
    package_version: &'static str,
    format_version: u32,
    language_code: String,
    kind: &'static str,
    created_at: String,
    counts: BTreeMap<String, usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportedContribution {
    spanish_text: String,
    translated_text: String,
    category: String,
    notes: String,
    corrects_entry: Option<String>,
    fingerprint: Option<String>,
    created_at: String,
}

#[derive(Serialize)]
struct ExportFile {
    header: ExportedHeader,
    contributions: Vec<ExportedContribution>,
}

pub fn export_contributions(
    conn: &Connection,
    out_path: &str,
    ids: Option<&[i64]>,
    fingerprint: Option<&str>,
) -> Result<usize, String> {
    let active = list_contributions(conn, Some(STATUS_ACTIVE))?;

    let selected: Vec<LocalContribution> = match ids {
        None => active,
        Some(wanted) => {
            let set: HashSet<i64> = wanted.iter().copied().collect();
            active.into_iter().filter(|c| set.contains(&c.id)).collect()
        }
    };

    if selected.is_empty() {
        return Err("No hay contribuciones activas para exportar.".to_string());
    }

    let mut codes: Vec<&str> = selected.iter().map(|c| c.language_code.as_str()).collect();
    codes.sort_unstable();
    codes.dedup();
    let language_code = if codes.len() == 1 {
        codes[0].to_string()
    } else {
        "mixed".to_string()
    };

    let file = ExportFile {
        header: ExportedHeader {
            package_version: env!("CARGO_PKG_VERSION"),
            format_version: crate::packages::SUPPORTED_FORMAT_VERSION,
            language_code,
            kind: "local-contributions",
            created_at: iso_now(),
            counts: BTreeMap::from([("contributions".to_string(), selected.len())]),
        },
        contributions: selected
            .iter()
            .map(|c| ExportedContribution {
                spanish_text: c.spanish_text.clone(),
                translated_text: c.translated_text.clone(),
                category: c.category.clone(),
                notes: c.notes.clone(),
                corrects_entry: c.corrects_entry.clone(),
                fingerprint: fingerprint.map(String::from),
                created_at: c.created_at.clone(),
            })
            .collect(),
    };

    let contents = serde_json::to_string_pretty(&file)
        .map_err(|e| format!("Error serializando la exportación: {}", e))?;
    std::fs::write(out_path, contents)
        .map_err(|e| format!("No se pudo escribir '{}': {}", out_path, e))?;

    Ok(selected.len())
}

fn resolve_fingerprint() -> Option<String> {
    let dir = crate::corpus::data_dir()?;
    crate::identity::get_or_create_fingerprint(dir).ok()
}

#[tauri::command(rename_all = "snake_case")]
pub fn add_local_contribution(
    contribution: NewLocalContribution,
) -> Result<LocalContribution, String> {
    validate(
        &contribution.language_code,
        &contribution.spanish_text,
        &contribution.translated_text,
        &contribution.category,
    )?;

    let conn = open_connection()?;
    insert_contribution(&conn, &contribution)
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_local_contributions(status: Option<String>) -> Result<Vec<LocalContribution>, String> {
    let conn = open_connection()?;
    list_contributions(&conn, status.as_deref())
}

#[tauri::command(rename_all = "snake_case")]
pub fn update_local_contribution(
    contribution: LocalContribution,
) -> Result<LocalContribution, String> {
    let conn = open_connection()?;
    update_contribution(&conn, &contribution)
}

#[tauri::command(rename_all = "snake_case")]
pub fn remove_local_contribution(id: i64) -> Result<bool, String> {
    let conn = open_connection()?;
    delete_contribution(&conn, id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn export_local_contributions(
    path: String,
    include_fingerprint: bool,
    ids: Option<Vec<i64>>,
) -> Result<String, String> {
    let conn = open_connection()?;
    let fingerprint = if include_fingerprint {
        resolve_fingerprint()
    } else {
        None
    };

    let count = export_contributions(&conn, &path, ids.as_deref(), fingerprint.as_deref())?;

    Ok(format!(
        "Se exportaron {} contribuciones a '{}'.",
        count, path
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::{CorpusConcept, CorpusTranslation};
    use crate::packages::{LexiconPackage, PackageHeader, PackageKind};

    fn mem_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        conn
    }

    fn sample(lang: &str, spanish: &str, translated: &str) -> NewLocalContribution {
        NewLocalContribution {
            language_code: lang.to_string(),
            spanish_text: spanish.to_string(),
            translated_text: translated.to_string(),
            category: "sintomas".to_string(),
            notes: "nota de prueba".to_string(),
            corrects_entry: None,
        }
    }

    fn lexicon_fixture() -> LexiconPackage {
        LexiconPackage {
            header: PackageHeader {
                kind: PackageKind::Lexicon,
                package_version: "1.0.0".to_string(),
                format_version: 1,
                language_code: Some("wix".to_string()),
                language_name: Some("Wixárika".to_string()),
                created_at: "2026-10-08T00:00:00Z".to_string(),
                generated_by: "test".to_string(),
                counts: BTreeMap::new(),
                checksum: String::new(),
                sources: vec![],
            },
            concepts: vec![CorpusConcept {
                id: "c1".to_string(),
                spanish_text: "Dolor de cabeza".to_string(),
                category: "sintomas".to_string(),
                subcategory: None,
                description: None,
                criticality: 2,
            }],
            translations: vec![CorpusTranslation {
                id: "t1".to_string(),
                concept_id: "c1".to_string(),
                language_code: "wix".to_string(),
                text: "kuali-pkgtest-xyzzyq".to_string(),
                variant: None,
                notes: None,
                source: Some("curated".to_string()),
                status: "APPROVED".to_string(),
                created_at: "2026-10-08T00:00:00Z".to_string(),
            }],
        }
    }

    #[test]
    fn insert_list_update_delete_roundtrip() {
        let conn = mem_conn();

        let first =
            insert_contribution(&conn, &sample("wix", "kuali-test-fiebre", "kawai")).unwrap();
        insert_contribution(&conn, &sample("nay", "kuali-test-tos", "test-nay")).unwrap();

        let all = list_contributions(&conn, None).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].status, "ACTIVE");
        assert!(all[0].created_at.ends_with('Z'));
        assert!(all[0].fingerprint.is_none());

        let only_wix = list_contributions(&conn, Some("ACTIVE")).unwrap();
        assert_eq!(only_wix.len(), 2);
        assert!(list_contributions(&conn, Some("SUPERSEDED"))
            .unwrap()
            .is_empty());

        let mut edited = first.clone();
        edited.translated_text = "kawai-tamizado".to_string();
        edited.corrects_entry = Some("entrada-42".to_string());
        let updated = update_contribution(&conn, &edited).unwrap();
        assert_eq!(updated.translated_text, "kawai-tamizado");
        assert_eq!(updated.corrects_entry.as_deref(), Some("entrada-42"));

        assert!(delete_contribution(&conn, first.id).unwrap());
        assert!(!delete_contribution(&conn, first.id).unwrap());
        assert_eq!(list_contributions(&conn, None).unwrap().len(), 1);
    }

    #[test]
    fn update_missing_contribution_fails() {
        let conn = mem_conn();
        let mut missing = LocalContribution {
            id: 999,
            language_code: "wix".to_string(),
            spanish_text: "x".to_string(),
            translated_text: "y".to_string(),
            category: "general".to_string(),
            notes: String::new(),
            corrects_entry: None,
            status: STATUS_ACTIVE.to_string(),
            fingerprint: None,
            created_at: iso_now(),
        };
        missing.translated_text = "y".to_string();
        let err = update_contribution(&conn, &missing).unwrap_err();
        assert!(err.contains("no existe"), "error inesperado: {}", err);
    }

    #[test]
    fn validate_rejects_empty_texts_and_unknown_language() {
        assert!(validate("wix", "  ", "algo", "general").is_err());
        assert!(validate("wix", "algo", "", "general").is_err());
        assert!(validate("wix", "algo", "algo", "  ").is_err());
        let err = validate("zz", "algo", "algo", "general").unwrap_err();
        assert!(err.contains("no soportada"), "error inesperado: {}", err);
        assert!(validate("wix", "algo", "algo", "general").is_ok());
    }

    #[test]
    fn export_json_matches_section_4_5_with_and_without_fingerprint() {
        let conn = mem_conn();
        let _a = insert_contribution(&conn, &sample("wix", "kuali-test-a", "ka-a")).unwrap();
        let b = insert_contribution(&conn, &sample("wix", "kuali-test-b", "ka-b")).unwrap();

        let out = std::env::temp_dir().join("kuali-contrib-export-test.json");
        let _ = std::fs::remove_file(&out);

        let count = export_contributions(&conn, out.to_str().unwrap(), None, None).unwrap();
        assert_eq!(count, 2);

        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        let header = &value["header"];
        assert_eq!(header["packageVersion"], env!("CARGO_PKG_VERSION"));
        assert_eq!(header["formatVersion"], 1);
        assert_eq!(header["languageCode"], "hch");
        assert_eq!(header["kind"], "local-contributions");
        assert_eq!(header["counts"]["contributions"], 2);

        let items = value["contributions"].as_array().unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|i| i["fingerprint"].is_null()));
        assert!(items
            .iter()
            .all(|i| i["spanishText"].is_string() && i["createdAt"].is_string()));
        assert!(items.iter().any(|i| i["spanishText"] == "kuali-test-a"));

        let count = export_contributions(
            &conn,
            out.to_str().unwrap(),
            Some(&[b.id]),
            Some("fp-test-123"),
        )
        .unwrap();
        assert_eq!(count, 1);

        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        let items = value["contributions"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["spanishText"], "kuali-test-b");
        assert_eq!(items[0]["fingerprint"], "fp-test-123");

        let err = export_contributions(&conn, out.to_str().unwrap(), Some(&[]), None).unwrap_err();
        assert!(
            err.contains("No hay contribuciones"),
            "error inesperado: {}",
            err
        );

        let _ = std::fs::remove_file(&out);
    }

    #[test]
    fn export_mixed_languages_uses_mixed_marker() {
        let conn = mem_conn();
        insert_contribution(&conn, &sample("wix", "kuali-test-a", "ka-a")).unwrap();
        insert_contribution(&conn, &sample("nay", "kuali-test-b", "ka-b")).unwrap();

        let out = std::env::temp_dir().join("kuali-contrib-export-mixed-test.json");
        export_contributions(&conn, out.to_str().unwrap(), None, None).unwrap();

        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(value["header"]["languageCode"], "mixed");

        let _ = std::fs::remove_file(&out);
    }

    #[test]
    fn supersede_marks_only_exact_content_matches() {
        let conn = mem_conn();

        insert_contribution(
            &conn,
            &sample("wix", "  dolor de cabeza ", "KUALI-PKGTEST-XYZZYQ"),
        )
        .unwrap();
        insert_contribution(&conn, &sample("hch", "dolor de cabeza", "otra-propuesta")).unwrap();
        insert_contribution(
            &conn,
            &sample("nay", "dolor de cabeza", "kuali-pkgtest-xyzzyq"),
        )
        .unwrap();

        let superseded = supersede_in_connection(&conn, &lexicon_fixture()).unwrap();
        assert_eq!(superseded, 1);

        let all = list_contributions(&conn, None).unwrap();
        let statuses: Vec<&str> = all.iter().map(|c| c.status.as_str()).collect();
        assert_eq!(
            statuses,
            vec!["ACTIVE", "ACTIVE", "SUPERSEDED"],
            "solo la contribución idéntica se supera"
        );

        let mut headless = lexicon_fixture();
        headless.header.language_code = None;
        assert_eq!(supersede_in_connection(&conn, &headless).unwrap(), 0);
    }
}
