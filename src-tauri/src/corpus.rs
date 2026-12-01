use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};
use tauri::Manager;

use crate::dictionary::DictionaryEntry;

static CORPUS_CACHE_DIR: OnceCell<PathBuf> = OnceCell::new();

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorpusLanguageDirection {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorpusLanguage {
    pub code: String,
    pub name: String,
    pub directions: Vec<CorpusLanguageDirection>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CorpusTranslation {
    pub id: String,
    pub concept_id: String,
    pub language_code: String,
    pub text: String,
    pub variant: Option<String>,
    pub notes: Option<String>,
    pub source: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CorpusConcept {
    pub id: String,
    pub spanish_text: String,
    pub category: String,
    pub subcategory: Option<String>,
    pub description: Option<String>,
    pub criticality: i32,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LexiconCorpus {
    pub concepts: Vec<CorpusConcept>,
    pub translations: Vec<CorpusTranslation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexiconEntry {
    pub concept: String,
    pub translation: String,
    pub category: String,
}

impl LexiconCorpus {
    pub fn from_dictionary_entries(entries: &[DictionaryEntry]) -> Self {
        let mut concepts = Vec::with_capacity(entries.len());
        let mut translations = Vec::new();

        for entry in entries {
            let concept_id = format!("legacy-{}", entry.id);
            concepts.push(CorpusConcept {
                id: concept_id.clone(),
                spanish_text: entry.concept.clone(),
                category: entry.categoria.clone(),
                subcategory: None,
                description: (!entry.notas.is_empty()).then(|| entry.notas.clone()),
                criticality: 0,
            });
            for (language_code, text) in &entry.translations {
                if language_code == "es" || text.trim().is_empty() {
                    continue;
                }
                translations.push(CorpusTranslation {
                    id: format!("{}-{}", concept_id, language_code),
                    concept_id: concept_id.clone(),
                    language_code: language_code.clone(),
                    text: text.clone(),
                    variant: None,
                    notes: None,
                    source: Some("legacy".to_string()),
                    status: "APPROVED".to_string(),
                    created_at: "1970-01-01T00:00:00Z".to_string(),
                });
            }
        }

        Self {
            concepts,
            translations,
        }
    }

    pub fn entries_for_language(&self, language_code: &str) -> Vec<LexiconEntry> {
        let mut seen = HashSet::new();
        self.concepts
            .iter()
            .filter_map(|concept| {
                if !seen.insert(concept.id.as_str()) {
                    return None;
                }
                let translation = self.translations.iter().find(|translation| {
                    translation.concept_id == concept.id
                        && translation.language_code == language_code
                        && matches!(
                            translation.status.as_str(),
                            "documented" | "extracted" | "tentative" | "APPROVED"
                        )
                })?;
                if translation.text.trim().is_empty() {
                    return None;
                }
                Some(LexiconEntry {
                    concept: concept.spanish_text.clone(),
                    translation: translation.text.clone(),
                    category: concept.category.clone(),
                })
            })
            .collect()
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorpusResponse {
    pub since: String,
    pub languages: Vec<CorpusLanguage>,
    pub translations: Vec<CorpusTranslation>,
    pub concepts: Vec<CorpusConcept>,
}

impl From<&CorpusResponse> for LexiconCorpus {
    fn from(corpus: &CorpusResponse) -> Self {
        Self {
            concepts: corpus.concepts.clone(),
            translations: corpus.translations.clone(),
        }
    }
}

pub fn set_corpus_cache_dir(path: PathBuf) {
    let _ = CORPUS_CACHE_DIR.set(path);
}

pub(crate) fn corpus_cache_path() -> Option<PathBuf> {
    CORPUS_CACHE_DIR
        .get()
        .map(|dir| dir.join("corpus_cache.json"))
}

pub(crate) fn load_legacy_cache_lexicon() -> LexiconCorpus {
    fn empty() -> LexiconCorpus {
        LexiconCorpus {
            concepts: Vec::new(),
            translations: Vec::new(),
        }
    }

    let Some(path) = corpus_cache_path() else {
        return empty();
    };

    let contents = match std::fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return empty(),
        Err(e) => {
            eprintln!("Error leyendo corpus local: {}", e);
            return empty();
        }
    };

    let corpus: CorpusResponse = match serde_json::from_str(&contents) {
        Ok(corpus) => corpus,
        Err(e) => {
            eprintln!("Error decodificando corpus local: {}", e);
            return empty();
        }
    };

    let mut lexicon = LexiconCorpus::from(&corpus);
    for translation in &mut lexicon.translations {
        translation.language_code =
            crate::packages::canonical_language_code(&translation.language_code);
    }
    lexicon
}

pub(crate) fn data_dir() -> Option<&'static PathBuf> {
    CORPUS_CACHE_DIR.get()
}

pub fn corpus_to_dictionary(corpus: &LexiconCorpus) -> Vec<DictionaryEntry> {
    let mut by_concept: HashMap<String, HashMap<String, String>> = HashMap::new();

    for translation in &corpus.translations {
        if !matches!(
            translation.status.as_str(),
            "documented" | "extracted" | "tentative" | "APPROVED"
        ) {
            continue;
        }

        by_concept
            .entry(translation.concept_id.clone())
            .or_default()
            .insert(translation.language_code.clone(), translation.text.clone());
    }

    corpus
        .concepts
        .iter()
        .enumerate()
        .map(|(index, concept)| {
            let mut translations = by_concept.get(&concept.id).cloned().unwrap_or_default();
            translations.insert("es".to_string(), concept.spanish_text.clone());

            DictionaryEntry {
                id: i32::try_from(index).unwrap_or(0) + 1_000_000,
                concept: concept.spanish_text.clone(),
                translations,
                categoria: concept.category.clone(),
                notas: concept.description.clone().unwrap_or_default(),
            }
        })
        .collect()
}

#[tauri::command(rename_all = "snake_case")]
pub async fn sync_corpus(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, crate::AppState>,
) -> Result<String, String> {
    let client = reqwest::Client::new();
    let base_url = state.api_url.trim_end_matches('/');
    let url = format!("{}/api/v1/corpus", base_url);

    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("No se pudo contactar a la API central: {}", e))?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(format!(
            "La API central respondió con error {}: {}",
            status, body
        ));
    }

    let corpus: CorpusResponse = response
        .json()
        .await
        .map_err(|e| format!("Error decodificando respuesta del corpus: {}", e))?;

    let data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo obtener el directorio de datos: {}", e))?;
    std::fs::create_dir_all(&data_dir)
        .map_err(|e| format!("No se pudo crear el directorio de datos: {}", e))?;

    let cache_path = data_dir.join("corpus_cache.json");
    let contents = serde_json::to_string_pretty(&corpus)
        .map_err(|e| format!("Error serializando el corpus: {}", e))?;
    std::fs::write(&cache_path, contents)
        .map_err(|e| format!("Error guardando el corpus local: {}", e))?;

    Ok(format!(
        "Corpus sincronizado: {} conceptos, {} traducciones",
        corpus.concepts.len(),
        corpus.translations.len()
    ))
}
