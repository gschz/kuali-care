pub mod nayeeri;
pub mod wixarika;

use std::collections::HashMap;

use crate::packages::CorpusSnapshot;

#[derive(Clone, Debug, serde::Serialize)]
pub struct LanguageDirection {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct LanguageMeta {
    pub code: String,
    pub name: String,
    pub directions: Vec<LanguageDirection>,
    pub demo: bool,
}

#[allow(dead_code)]
pub trait LanguageAdapter: Send + Sync {
    fn code(&self) -> &str;
    fn name(&self) -> &str;
    fn directions(&self) -> Vec<LanguageDirection>;

    fn translate_from_spanish(
        &self,
        text: &str,
        snapshot: &CorpusSnapshot,
    ) -> Result<String, String>;

    fn translate_to_spanish(&self, text: &str, snapshot: &CorpusSnapshot)
        -> Result<String, String>;

    fn normalize_token(&self, token: &str) -> String;

    fn demo_language(&self) -> bool {
        false
    }
}

struct RegisteredAdapter {
    adapter: Box<dyn LanguageAdapter>,
    normalized_directions: Vec<(String, String)>,
}

pub struct AdapterRegistry {
    adapters: HashMap<String, RegisteredAdapter>,
}

impl AdapterRegistry {
    pub fn new() -> Self {
        Self {
            adapters: HashMap::new(),
        }
    }

    pub fn register(&mut self, adapter: Box<dyn LanguageAdapter>) {
        let code = adapter.code().to_string();
        let normalized_directions: Vec<(String, String)> = adapter
            .directions()
            .iter()
            .map(|d| (normalize_lang(&d.from), normalize_lang(&d.to)))
            .collect();
        self.adapters.insert(
            code,
            RegisteredAdapter {
                adapter,
                normalized_directions,
            },
        );
    }

    pub fn resolve(
        &self,
        source: &str,
        target: &str,
    ) -> Option<(&dyn LanguageAdapter, String, String)> {
        let src = normalize_lang(source);
        let tgt = normalize_lang(target);

        for registered in self.adapters.values() {
            for (i, (dir_from, dir_to)) in registered.normalized_directions.iter().enumerate() {
                if *dir_from == src && *dir_to == tgt {
                    let original = &registered.adapter.directions()[i];
                    return Some((
                        registered.adapter.as_ref(),
                        original.from.clone(),
                        original.to.clone(),
                    ));
                }
            }
        }

        None
    }

    pub fn list_languages(&self) -> Vec<LanguageMeta> {
        self.adapters
            .values()
            .map(|registered| LanguageMeta {
                code: registered.adapter.code().to_string(),
                name: registered.adapter.name().to_string(),
                directions: registered.adapter.directions(),
                demo: registered.adapter.demo_language(),
            })
            .collect()
    }
}

fn normalize_lang(lang: &str) -> String {
    let lower = lang.to_lowercase().replace('ñ', "n");
    match lower.as_str() {
        "wixarika" | "huichol" | "wix" => "hch".to_string(),
        "espanol" | "español" => "es".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockAdapter;
    impl LanguageAdapter for MockAdapter {
        fn code(&self) -> &str {
            "mock"
        }
        fn name(&self) -> &str {
            "Mock"
        }
        fn directions(&self) -> Vec<LanguageDirection> {
            vec![
                LanguageDirection {
                    from: "es".into(),
                    to: "mock".into(),
                },
                LanguageDirection {
                    from: "mock".into(),
                    to: "es".into(),
                },
            ]
        }
        fn translate_from_spanish(
            &self,
            _text: &str,
            _snapshot: &CorpusSnapshot,
        ) -> Result<String, String> {
            Ok(format!("[Mock] {}", _text))
        }
        fn translate_to_spanish(
            &self,
            text: &str,
            _snapshot: &CorpusSnapshot,
        ) -> Result<String, String> {
            Ok(text.strip_prefix("[Mock] ").unwrap_or(text).to_string())
        }
        fn normalize_token(&self, token: &str) -> String {
            token.to_string()
        }
    }

    #[test]
    fn language_direction_creation() {
        let dir = LanguageDirection {
            from: "es".into(),
            to: "wix".into(),
        };
        assert_eq!(dir.from, "es");
        assert_eq!(dir.to, "wix");
    }

    #[test]
    fn language_meta_creation() {
        let meta = LanguageMeta {
            code: "wix".into(),
            name: "Wixárika".into(),
            directions: vec![
                LanguageDirection {
                    from: "es".into(),
                    to: "wix".into(),
                },
                LanguageDirection {
                    from: "wix".into(),
                    to: "es".into(),
                },
            ],
            demo: false,
        };
        assert_eq!(meta.code, "wix");
        assert_eq!(meta.name, "Wixárika");
        assert_eq!(meta.directions.len(), 2);
        assert!(!meta.demo);
    }

    #[test]
    fn mock_adapter_demo_language_defaults_false() {
        assert!(!MockAdapter.demo_language());
    }

    #[test]
    fn registry_resolve_valid_pair() {
        let mut registry = AdapterRegistry::new();
        registry.register(Box::new(MockAdapter));

        let result = registry.resolve("es", "mock");
        assert!(result.is_some());
        let (adapter, from, to) = result.unwrap();
        assert_eq!(adapter.code(), "mock");
        assert_eq!(from, "es");
        assert_eq!(to, "mock");
    }

    #[test]
    fn registry_resolve_invalid_pair() {
        let registry = AdapterRegistry::new();
        let result = registry.resolve("fr", "wix");
        assert!(result.is_none());
    }

    #[test]
    fn registry_resolve_bidirectional() {
        let mut registry = AdapterRegistry::new();
        registry.register(Box::new(MockAdapter));

        let es_to_mock = registry.resolve("es", "mock");
        assert!(es_to_mock.is_some());

        let mock_to_es = registry.resolve("mock", "es");
        assert!(mock_to_es.is_some());
    }

    #[test]
    fn registry_resolve_no_self_direction() {
        let mut registry = AdapterRegistry::new();
        registry.register(Box::new(MockAdapter));

        let result = registry.resolve("mock", "mock");
        assert!(result.is_none());
    }

    #[test]
    fn registry_list_adapters() {
        let mut registry = AdapterRegistry::new();
        registry.register(Box::new(MockAdapter));

        let metas = registry.list_languages();
        assert_eq!(metas.len(), 1);
        assert_eq!(metas[0].code, "mock");
        assert_eq!(metas[0].name, "Mock");
        assert_eq!(metas[0].directions.len(), 2);
        assert!(!metas[0].demo);
    }

    #[test]
    fn registry_normalize_wixarika_alias() {
        struct WixMockAdapter;
        impl LanguageAdapter for WixMockAdapter {
            fn code(&self) -> &str {
                "wix"
            }
            fn name(&self) -> &str {
                "WixMock"
            }
            fn directions(&self) -> Vec<LanguageDirection> {
                vec![LanguageDirection {
                    from: "es".into(),
                    to: "wix".into(),
                }]
            }
            fn translate_from_spanish(
                &self,
                _text: &str,
                _snapshot: &CorpusSnapshot,
            ) -> Result<String, String> {
                Ok(_text.to_string())
            }
            fn translate_to_spanish(
                &self,
                text: &str,
                _snapshot: &CorpusSnapshot,
            ) -> Result<String, String> {
                Ok(text.to_string())
            }
            fn normalize_token(&self, token: &str) -> String {
                token.to_string()
            }
        }

        let mut registry = AdapterRegistry::new();
        registry.register(Box::new(WixMockAdapter));

        let result = registry.resolve("es", "wixarika");
        assert!(result.is_some());
        assert_eq!(result.unwrap().0.code(), "wix");
    }

    #[test]
    fn registry_normalize_huichol_alias() {
        struct WixMockAdapter;
        impl LanguageAdapter for WixMockAdapter {
            fn code(&self) -> &str {
                "wix"
            }
            fn name(&self) -> &str {
                "WixMock"
            }
            fn directions(&self) -> Vec<LanguageDirection> {
                vec![LanguageDirection {
                    from: "es".into(),
                    to: "wix".into(),
                }]
            }
            fn translate_from_spanish(
                &self,
                _text: &str,
                _snapshot: &CorpusSnapshot,
            ) -> Result<String, String> {
                Ok(_text.to_string())
            }
            fn translate_to_spanish(
                &self,
                text: &str,
                _snapshot: &CorpusSnapshot,
            ) -> Result<String, String> {
                Ok(text.to_string())
            }
            fn normalize_token(&self, token: &str) -> String {
                token.to_string()
            }
        }

        let mut registry = AdapterRegistry::new();
        registry.register(Box::new(WixMockAdapter));

        let result = registry.resolve("es", "huichol");
        assert!(result.is_some());
    }
}
