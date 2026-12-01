mod adapters;
pub mod contributions;
pub mod corpus;
pub mod dictionary;
pub mod history;
pub mod identity;
pub mod packages;
pub mod translation;

use once_cell::sync::OnceCell;
use tauri::Manager;
use translation::TranslationEngine;

static ENGINE: OnceCell<TranslationEngine> = OnceCell::new();

fn get_engine() -> &'static TranslationEngine {
    ENGINE.get_or_init(TranslationEngine::new)
}

pub struct AppState {
    pub api_url: String,
}

#[tauri::command(rename_all = "snake_case")]
async fn translate_text(
    text: String,
    target_lang: String,
    source_lang: Option<String>,
) -> Result<String, String> {
    let source = source_lang.unwrap_or_else(|| "es".to_string());
    get_engine().translate_text(&source, &target_lang, &text)
}

#[tauri::command(rename_all = "snake_case")]
async fn list_languages() -> Result<Vec<adapters::LanguageMeta>, String> {
    Ok(get_engine().list_languages())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let api_url =
        std::env::var("KUALI_API_URL").unwrap_or_else(|_| "http://localhost:3001".to_string());

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .manage(AppState { api_url })
        .setup(|app| {
            if let Ok(dir) = app.path().app_data_dir() {
                corpus::set_corpus_cache_dir(dir);
                packages::migrate_legacy_corpus_cache();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            translate_text,
            list_languages,
            corpus::sync_corpus,
            dictionary::search_dictionary,
            packages::import_corpus_package,
            packages::peek_corpus_package,
            packages::get_corpus_status,
            packages::get_clinical_phrases,
            packages::remove_corpus_package,
            history::save_consultation_record,
            history::list_consultation_records,
            history::delete_consultation_record,
            history::clear_consultation_history,
            contributions::add_local_contribution,
            contributions::list_local_contributions,
            contributions::update_local_contribution,
            contributions::remove_local_contribution,
            contributions::export_local_contributions,
            identity::get_or_create_fingerprint_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
