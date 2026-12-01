//! Precedencia clínica.
//!
//! Un paquete `clinical`/`es-rules` activo debe anteponerse al recurso
//! embebido por defecto, en la carga estructurada y en la traducción real.
//! Test único (sin paralelismo interno) porque muta el directorio de datos
//! global del binario, como el test equivalente de `packages.rs`.

use kuali_care_lib::packages::{load_clinical, load_es_rules, parse_and_validate};
use kuali_care_lib::translation::TranslationEngine;

/// Fixture clínico con target distinguible del embebido. El checksum sigue el
/// contrato canónico (`P|…|target|label`, batch B) y se verificó con
/// `shasum -a 256` de forma independiente.
const ACTIVE_CLINICAL_JSON: &str = r#"{
  "header": {
    "kind": "clinical",
    "packageVersion": "1.0.0",
    "formatVersion": 1,
    "languageCode": "wix",
    "languageName": "Wixárika",
    "createdAt": "2026-01-01T00:00:00.000Z",
    "generatedBy": "kuali-corpus-tools",
    "counts": { "phrases": 1 },
    "checksum": "sha256:d68919e8640dd93e645fb3409aa859314fb74f2a0a7e7d7f32e3ed4ad909f754",
    "sources": ["Fixture de precedencia clínica"]
  },
  "phrases": [
    { "variants": ["que te duele", "le duele"], "target": "kuali-clinical-pkg-target", "label": "¿Qué te duele?" }
  ]
}"#;

/// Fixture de reglas con cuerpo reducido; checksum verificado con
/// `shasum -a 256` (coincide con el fixture de `packages.rs`).
const ACTIVE_ES_RULES_JSON: &str = r#"{
  "header": {
    "kind": "es-rules",
    "packageVersion": "1.0.0",
    "formatVersion": 1,
    "createdAt": "2026-01-01T00:00:00.000Z",
    "generatedBy": "kuali-corpus-tools",
    "counts": { "stopWords": 3, "synonyms": 1, "verbMap": 1 },
    "checksum": "sha256:0326634ba51647f9bdf6bcf9edd04b8536f8a06cf2ec84f4e75a5af24170a075",
    "sources": ["Fixture de precedencia de reglas"]
  },
  "rules": {
    "stopWords": ["el", "la", "los"],
    "synonyms": [["panza", "estomago"]],
    "verbMap": [["tengo", "tener"]],
    "painTokens": ["dolor", "duele"],
    "symptomVerbs": ["tener", "presentar", "sentir"],
    "emotionVerbs": ["sentir", "estar"],
    "durationIgnores": ["desde", "hace", "cuanto"],
    "frequencyTokens": ["veces", "diario", "cada", "semana"]
  }
}"#;

fn install_active(contents: &str, file_name: &str, tmp: &std::path::Path) {
    let packages_dir = tmp.join("packages");
    std::fs::create_dir_all(&packages_dir).unwrap();
    std::fs::write(packages_dir.join(file_name), contents).unwrap();
}

#[test]
fn clinical_and_es_rules_precedence_over_embedded() {
    let tmp = std::env::temp_dir().join(format!("kuali-care-clinical-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    kuali_care_lib::corpus::set_corpus_cache_dir(tmp.clone());

    // -- Base embebida (sin paquetes activos) --------------------------------
    let embedded_clinical = load_clinical("wix").unwrap();
    // El corpus embebido crece con cada curación; el invariante de esta prueba es
    // la precedencia, no el tamaño del corpus.
    assert!(embedded_clinical.len() >= 8);
    // v1.10.0: 4 frases rápidas + 37 composiciones experimentales del demo
    // van al frente; el bloque documentado empieza en el índice 41.
    assert_eq!(embedded_clinical[41].target, "piicucuíne");

    let embedded_rules = load_es_rules().unwrap();
    assert_eq!(embedded_rules.stop_words.len(), 33);

    // Lengua sin recurso embebido: vacía (sin paquete instalado).
    assert!(load_clinical("nay").unwrap().is_empty());

    let engine = TranslationEngine::new();
    assert_eq!(
        engine
            .translate_text("es", "wix", "¿Qué le duele?")
            .unwrap(),
        "¿piicucuíne?"
    );

    // -- Paquete activo > embebido (D-13) ------------------------------------
    install_active(ACTIVE_CLINICAL_JSON, "clinical-hch.json", &tmp);
    install_active(ACTIVE_ES_RULES_JSON, "es-rules.json", &tmp);

    // Ambos cuerpos se validan con el mismo pipeline de importación.
    assert!(parse_and_validate(ACTIVE_CLINICAL_JSON.as_bytes()).is_ok());
    assert!(parse_and_validate(ACTIVE_ES_RULES_JSON.as_bytes()).is_ok());

    let clinical = load_clinical("wix").unwrap();
    assert_eq!(clinical.len(), 1);
    assert_eq!(clinical[0].target, "kuali-clinical-pkg-target");
    // Batch B: el label del paquete activo se propaga intacto.
    assert_eq!(clinical[0].label, Some("¿Qué te duele?".to_string()));

    let rules = load_es_rules().unwrap();
    assert_eq!(rules.stop_words, vec!["el", "la", "los"]);

    // La traducción real usa el target del paquete activo.
    assert_eq!(
        engine
            .translate_text("es", "wix", "¿Qué le duele?")
            .unwrap(),
        "¿kuali-clinical-pkg-target?"
    );

    // -- Paquete activo inválido: se ignora y se vuelve al embebido ----------
    install_active("{ no es un paquete }", "clinical-hch.json", &tmp);
    let clinical = load_clinical("wix").unwrap();
    // El embebido crece con cada curación; el invariante es la precedencia.
    assert!(
        clinical.len() >= 8,
        "debe caer al recurso embebido (frases migradas intactas)"
    );

    // -- Revertir: borrar el paquete activo restaura la base embebida --------
    kuali_care_lib::packages::remove_active_package(
        kuali_care_lib::packages::PackageKind::Clinical,
        Some("wix"),
    )
    .unwrap();
    kuali_care_lib::packages::remove_active_package(
        kuali_care_lib::packages::PackageKind::EsRules,
        None,
    )
    .unwrap();
    // Tras remover los paquetes activos, la base embebida regresa con las
    // frases rápidas y experimentales al frente y el bloque documentado en [41..].
    assert_eq!(load_clinical("wix").unwrap()[41].target, "piicucuíne");
    assert_eq!(
        engine
            .translate_text("es", "wix", "¿Qué le duele?")
            .unwrap(),
        "¿piicucuíne?"
    );
    assert_eq!(load_es_rules().unwrap().stop_words.len(), 33);

    let _ = std::fs::remove_dir_all(&tmp);
}
