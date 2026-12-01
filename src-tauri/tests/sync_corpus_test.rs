use kuali_care_lib::corpus::{
    set_corpus_cache_dir, CorpusConcept, CorpusLanguage, CorpusLanguageDirection, CorpusResponse,
    CorpusTranslation,
};
use kuali_care_lib::translation::TranslationEngine;
use std::path::PathBuf;

fn sample_corpus() -> CorpusResponse {
    CorpusResponse {
        since: "2026-01-01T00:00:00.000Z".to_string(),
        languages: vec![CorpusLanguage {
            code: "wix".to_string(),
            name: "Wixárika".to_string(),
            directions: vec![CorpusLanguageDirection {
                from: "es".to_string(),
                to: "wix".to_string(),
            }],
        }],
        concepts: vec![CorpusConcept {
            id: "c_test_1".to_string(),
            spanish_text: "kuali-corptest-fiebre".to_string(),
            category: "sintomas".to_string(),
            subcategory: None,
            description: Some("Concepto de prueba desde corpus".to_string()),
            criticality: 1,
        }],
        translations: vec![CorpusTranslation {
            id: "t_test_1".to_string(),
            concept_id: "c_test_1".to_string(),
            language_code: "wix".to_string(),
            text: "corpus-wix-fiebre".to_string(),
            variant: None,
            notes: None,
            source: Some("test".to_string()),
            status: "APPROVED".to_string(),
            created_at: "2026-01-01T00:00:00.000Z".to_string(),
        }],
    }
}

fn write_corpus(dir: &PathBuf, corpus: &CorpusResponse) {
    let path = dir.join("corpus_cache.json");
    std::fs::write(&path, serde_json::to_string_pretty(corpus).unwrap()).unwrap();
}

#[test]
fn corpus_serializes_and_deserializes() {
    let corpus = sample_corpus();
    let json = serde_json::to_string(&corpus).unwrap();
    let parsed: CorpusResponse = serde_json::from_str(&json).unwrap();

    assert_eq!(parsed.concepts.len(), 1);
    assert_eq!(parsed.translations.len(), 1);
    assert_eq!(parsed.concepts[0].spanish_text, "kuali-corptest-fiebre");
}

#[test]
fn translate_text_uses_corpus_translation() {
    let tmp = std::env::temp_dir().join("kuali-care-sync-test");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    set_corpus_cache_dir(tmp.clone());

    write_corpus(&tmp, &sample_corpus());

    let engine = TranslationEngine::new();
    let result = engine
        .translate_text("es", "wix", "kuali-corptest-fiebre")
        .unwrap();

    assert_eq!(result, "corpus-wix-fiebre");

    let _ = std::fs::remove_dir_all(&tmp);
}
