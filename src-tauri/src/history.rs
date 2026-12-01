use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;
use tauri::Manager;

pub(crate) const DB_FILE_NAME: &str = "kuali_care_history.db";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewConsultationRecord {
    pub source_lang: String,
    pub target_lang: String,
    pub direction: String,
    pub source_text: String,
    pub translated_text: String,
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsultationRecord {
    pub id: String,
    pub created_at: i64,
    pub source_lang: String,
    pub target_lang: String,
    pub direction: String,
    pub source_text: String,
    pub translated_text: String,
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListConsultationResponse {
    pub total: usize,
    pub items: Vec<ConsultationRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearHistoryResponse {
    pub deleted: usize,
}

fn db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de datos: {}", e))?;

    Ok(dir.join(DB_FILE_NAME))
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

static ID_SEQ: AtomicU64 = AtomicU64::new(0);

fn new_id() -> String {
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{:x}{:08x}", now_millis(), seq)
}

fn open_connection(app: &AppHandle) -> Result<Connection, String> {
    let path = db_path(app)?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear el directorio de datos: {}", e))?;
    }

    let conn = Connection::open(&path)
        .map_err(|e| format!("No se pudo abrir la base de historial: {}", e))?;

    init_schema(&conn)?;

    Ok(conn)
}

fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS consultation_records (
            id TEXT PRIMARY KEY NOT NULL,
            created_at INTEGER NOT NULL,
            source_lang TEXT NOT NULL,
            target_lang TEXT NOT NULL,
            direction TEXT NOT NULL,
            source_text TEXT NOT NULL,
            translated_text TEXT NOT NULL,
            confidence TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_consultation_created_at
            ON consultation_records (created_at DESC);
        ",
    )
    .map_err(|e| format!("Error al inicializar el esquema de historial: {}", e))?;

    Ok(())
}

fn row_to_record(row: &rusqlite::Row<'_>) -> Result<ConsultationRecord, rusqlite::Error> {
    Ok(ConsultationRecord {
        id: row.get(0)?,
        created_at: row.get(1)?,
        source_lang: row.get(2)?,
        target_lang: row.get(3)?,
        direction: row.get(4)?,
        source_text: row.get(5)?,
        translated_text: row.get(6)?,
        confidence: row.get(7)?,
    })
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_consultation_record(
    app: AppHandle,
    record: NewConsultationRecord,
) -> Result<ConsultationRecord, String> {
    if record.source_text.trim().is_empty() {
        return Err("El texto de origen no puede estar vacío.".to_string());
    }

    let conn = open_connection(&app)?;
    let id = new_id();
    let created_at = now_millis();

    conn.execute(
        "INSERT INTO consultation_records (
            id, created_at, source_lang, target_lang, direction,
            source_text, translated_text, confidence
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id,
            created_at,
            record.source_lang,
            record.target_lang,
            record.direction,
            record.source_text,
            record.translated_text,
            record.confidence,
        ],
    )
    .map_err(|e| format!("No se pudo guardar la consulta: {}", e))?;

    Ok(ConsultationRecord {
        id,
        created_at,
        source_lang: record.source_lang,
        target_lang: record.target_lang,
        direction: record.direction,
        source_text: record.source_text,
        translated_text: record.translated_text,
        confidence: record.confidence,
    })
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_consultation_records(
    app: AppHandle,
    limit: Option<u32>,
    offset: Option<u32>,
) -> Result<ListConsultationResponse, String> {
    let conn = open_connection(&app)?;
    let limit = limit.unwrap_or(50).min(200) as i64;
    let offset = offset.unwrap_or(0) as i64;

    let total: usize = conn
        .query_row("SELECT COUNT(*) FROM consultation_records", [], |row| {
            row.get(0)
        })
        .map_err(|e| format!("No se pudo contar el historial: {}", e))?;

    let mut stmt = conn
        .prepare(
            "SELECT id, created_at, source_lang, target_lang, direction,
                    source_text, translated_text, confidence
             FROM consultation_records
             ORDER BY created_at DESC
             LIMIT ?1 OFFSET ?2",
        )
        .map_err(|e| format!("No se pudo preparar la consulta: {}", e))?;

    let items = stmt
        .query_map(params![limit, offset], row_to_record)
        .map_err(|e| format!("No se pudo listar el historial: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Error al leer filas del historial: {}", e))?;

    Ok(ListConsultationResponse { total, items })
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_consultation_record(app: AppHandle, id: String) -> Result<bool, String> {
    let conn = open_connection(&app)?;
    let deleted = conn
        .execute(
            "DELETE FROM consultation_records WHERE id = ?1",
            params![id],
        )
        .map_err(|e| format!("No se pudo eliminar la consulta: {}", e))?;

    Ok(deleted > 0)
}

#[tauri::command(rename_all = "snake_case")]
pub fn clear_consultation_history(app: AppHandle) -> Result<ClearHistoryResponse, String> {
    let conn = open_connection(&app)?;
    let deleted = conn
        .execute("DELETE FROM consultation_records", [])
        .map_err(|e| format!("No se pudo vaciar el historial: {}", e))?;

    Ok(ClearHistoryResponse { deleted })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn schema_creates_consultation_table() {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();

        conn.execute(
            "INSERT INTO consultation_records (
                id, created_at, source_lang, target_lang, direction,
                source_text, translated_text, confidence
            ) VALUES ('1', 100, 'es', 'wix', 'es-wix', 'hola', 'hola', 'complete')",
            [],
        )
        .unwrap();

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM consultation_records", [], |r| {
                r.get(0)
            })
            .unwrap();

        assert_eq!(count, 1);
    }
}
