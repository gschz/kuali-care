use super::{LanguageAdapter, LanguageDirection};
use crate::packages::CorpusSnapshot;

pub struct NayeeriAdapter;

impl NayeeriAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl LanguageAdapter for NayeeriAdapter {
    fn code(&self) -> &str {
        "nay"
    }

    fn name(&self) -> &str {
        "Nayeeri"
    }

    fn directions(&self) -> Vec<LanguageDirection> {
        vec![
            LanguageDirection {
                from: "es".into(),
                to: "nay".into(),
            },
            LanguageDirection {
                from: "nay".into(),
                to: "es".into(),
            },
        ]
    }

    fn translate_from_spanish(
        &self,
        text: &str,
        _snapshot: &CorpusSnapshot,
    ) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        Ok(format!("[Nayeeri] {}", text))
    }

    fn translate_to_spanish(
        &self,
        text: &str,
        _snapshot: &CorpusSnapshot,
    ) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }
        Ok(format!("[demo] {}", text))
    }

    fn normalize_token(&self, token: &str) -> String {
        token.to_string()
    }

    fn demo_language(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nayeeri_adapter_code_and_name() {
        let adapter = NayeeriAdapter::new();
        assert_eq!(adapter.code(), "nay");
        assert_eq!(adapter.name(), "Nayeeri");
    }

    #[test]
    fn nayeeri_adapter_directions_bidirectional() {
        let adapter = NayeeriAdapter::new();
        let dirs = adapter.directions();
        assert_eq!(dirs.len(), 2);
        assert!(dirs.iter().any(|d| d.from == "es" && d.to == "nay"));
        assert!(dirs.iter().any(|d| d.from == "nay" && d.to == "es"));
    }

    #[test]
    fn nayeeri_empty_input_returns_empty() {
        let adapter = NayeeriAdapter::new();
        let snapshot = CorpusSnapshot::empty();
        let result = adapter.translate_from_spanish("", &snapshot).unwrap();
        assert_eq!(result, "");
        let back = adapter.translate_to_spanish("", &snapshot).unwrap();
        assert_eq!(back, "");
    }

    #[test]
    fn nayeeri_passthrough_normal_input() {
        let adapter = NayeeriAdapter::new();
        let snapshot = CorpusSnapshot::empty();
        let result = adapter
            .translate_from_spanish("tengo dolor de cabeza", &snapshot)
            .unwrap();
        assert_eq!(result, "[Nayeeri] tengo dolor de cabeza");
    }

    #[test]
    fn nayeeri_to_spanish_is_demo_passthrough() {
        let adapter = NayeeriAdapter::new();
        let snapshot = CorpusSnapshot::empty();
        let result = adapter.translate_to_spanish("hello", &snapshot).unwrap();
        assert_eq!(result, "[demo] hello");
    }

    #[test]
    fn nayeeri_is_demo_language() {
        assert!(NayeeriAdapter::new().demo_language());
    }
}
