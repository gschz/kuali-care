use crate::adapters::{AdapterRegistry, LanguageMeta};
use crate::packages::load_translation_snapshot;

pub struct TranslationEngine {
    registry: AdapterRegistry,
}

impl TranslationEngine {
    pub fn new() -> Self {
        let mut registry = AdapterRegistry::new();
        registry.register(Box::new(crate::adapters::wixarika::WixarikaAdapter::new()));
        registry.register(Box::new(crate::adapters::nayeeri::NayeeriAdapter::new()));
        Self { registry }
    }

    pub fn translate_text(&self, source: &str, target: &str, text: &str) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }

        let src = normalize_lang_key(source);
        let tgt = normalize_lang_key(target);

        if src == tgt {
            return Ok(text.to_string());
        }

        let is_src_spanish = is_spanish(&src);
        let is_tgt_spanish = is_spanish(&tgt);

        if is_src_spanish && !is_tgt_spanish {
            let (adapter, _from, _to) = self
                .registry
                .resolve("es", &tgt)
                .ok_or_else(|| format!("Unsupported target language: {}", target))?;
            let snapshot = load_translation_snapshot(&tgt)?;
            adapter.translate_from_spanish(text, &snapshot)
        } else if !is_src_spanish && is_tgt_spanish {
            let (adapter, _from, _to) = self
                .registry
                .resolve(&src, "es")
                .ok_or_else(|| format!("Unsupported source language: {}", source))?;
            let snapshot = load_translation_snapshot(&src)?;
            adapter.translate_to_spanish(text, &snapshot)
        } else if !is_src_spanish && !is_tgt_spanish {
            Err(format!(
                "Translation {} → {} not supported in this version",
                source, target
            ))
        } else {
            Ok(text.to_string())
        }
    }

    pub fn list_languages(&self) -> Vec<LanguageMeta> {
        self.registry.list_languages()
    }
}

fn normalize_lang_key(lang: &str) -> String {
    let lower = lang.to_lowercase().replace('ñ', "n");
    match lower.as_str() {
        "wixarika" | "huichol" | "wix" => "hch".to_string(),
        "espanol" | "español" => "es".to_string(),
        other => other.to_string(),
    }
}

fn is_spanish(lang: &str) -> bool {
    matches!(lang, "es")
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLDEN_JSON: &str = include_str!("../tests/golden/wixarika_regression.json");

    #[derive(serde::Deserialize)]
    struct GoldenEntry {
        input: String,
        source_lang: String,
        target_lang: String,
        expected_output: String,
    }

    #[test]
    fn engine_empty_input_returns_empty() {
        let engine = TranslationEngine::new();
        let result = engine.translate_text("es", "wix", "").unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn engine_same_language_passthrough() {
        let engine = TranslationEngine::new();
        let result = engine.translate_text("es", "es", "hola").unwrap();
        assert_eq!(result, "hola");
    }

    #[test]
    fn engine_unsupported_target_returns_error() {
        let engine = TranslationEngine::new();
        let result = engine.translate_text("es", "fr", "hola");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unsupported target language"));
    }

    #[test]
    fn engine_unsupported_source_returns_error() {
        let engine = TranslationEngine::new();
        let result = engine.translate_text("fr", "wix", "hola");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.contains("not supported") || err.contains("Unsupported"));
    }

    #[test]
    fn engine_non_pivot_to_non_pivot_returns_error() {
        let engine = TranslationEngine::new();
        let result = engine.translate_text("wix", "nay", "hola");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not supported"));
    }

    #[test]
    fn engine_list_languages_includes_hch() {
        let engine = TranslationEngine::new();
        let languages = engine.list_languages();
        assert!(!languages.is_empty());
        assert!(languages.iter().any(|l| l.code == "hch"));
        let hch = languages.iter().find(|l| l.code == "hch").unwrap();
        assert!(!hch.demo);
        let nay = languages.iter().find(|l| l.code == "nay").unwrap();
        assert!(nay.demo);
        let json = serde_json::to_value(&languages).unwrap();
        assert!(
            json.as_array()
                .unwrap()
                .iter()
                .all(|meta| meta.get("demo").is_some()),
            "LanguageMeta debe serializar el campo demo"
        );
    }

    #[test]
    fn engine_es_to_wix_medical_phrase() {
        let engine = TranslationEngine::new();
        let result = engine
            .translate_text("es", "wix", "¿Qué le duele?")
            .unwrap();
        assert!(result.contains("piicucuíne"));
    }

    #[test]
    fn golden_regression_all_pairs_pass() {
        let engine = TranslationEngine::new();
        let entries: Vec<GoldenEntry> =
            serde_json::from_str(GOLDEN_JSON).expect("Failed to parse golden file");

        let mut failures = Vec::new();

        for entry in &entries {
            let result =
                engine.translate_text(&entry.source_lang, &entry.target_lang, &entry.input);

            match result {
                Ok(output) => {
                    if output != entry.expected_output {
                        failures.push(format!(
                            "DRIFT: {}→{} '{}' expected '{}', got '{}'",
                            entry.source_lang,
                            entry.target_lang,
                            entry.input,
                            entry.expected_output,
                            output
                        ));
                    }
                }
                Err(e) => {
                    failures.push(format!(
                        "ERROR: {}→{} '{}' failed: {}",
                        entry.source_lang, entry.target_lang, entry.input, e
                    ));
                }
            }
        }

        if !failures.is_empty() {
            panic!(
                "Golden regression failed ({} drifts/errors):\n{}",
                failures.len(),
                failures.join("\n")
            );
        }
    }
}
