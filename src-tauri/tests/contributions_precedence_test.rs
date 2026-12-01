//! Precedencia de contribuciones locales.
//!
//! Una contribución ACTIVE debe vencer al paquete léxico activo y al embebido
//! en el snapshot canónico (reflejado en la traducción real del motor), y debe
//! pasar a SUPERSEDED cuando un paquete importado trae exactamente su
//! contenido. Test único (sin paralelismo interno) porque muta el directorio
//! de datos global del binario — OnceCell primer-set-gana — como el test
//! equivalente de `clinical_precedence_test.rs`.

use kuali_care_lib::contributions::{
    delete_contribution, insert_contribution, list_contributions, open_connection,
    supersede_on_lexicon_import, NewLocalContribution, STATUS_SUPERSEDED,
};
use kuali_care_lib::corpus::{CorpusConcept, CorpusTranslation};
use kuali_care_lib::packages::{
    remove_active_package, save_active_package, LexiconPackage, PackageHeader, PackageKind,
};
use kuali_care_lib::translation::TranslationEngine;

fn lexicon_package(spanish: &str, translation: &str, version: &str) -> LexiconPackage {
    LexiconPackage {
        header: PackageHeader {
            kind: PackageKind::Lexicon,
            package_version: version.to_string(),
            format_version: 1,
            language_code: Some("wix".to_string()),
            language_name: Some("Wixárika".to_string()),
            created_at: "2026-10-11T00:00:00Z".to_string(),
            generated_by: "contributions-test".to_string(),
            counts: Default::default(),
            checksum: String::new(),
            sources: vec![],
        },
        concepts: vec![CorpusConcept {
            id: "c1".to_string(),
            spanish_text: spanish.to_string(),
            category: "sintomas".to_string(),
            subcategory: None,
            description: None,
            criticality: 2,
        }],
        translations: vec![CorpusTranslation {
            id: "t1".to_string(),
            concept_id: "c1".to_string(),
            language_code: "wix".to_string(),
            text: translation.to_string(),
            variant: None,
            notes: None,
            source: Some("curated".to_string()),
            status: "APPROVED".to_string(),
            created_at: "2026-10-11T00:00:00Z".to_string(),
        }],
    }
}

#[test]
fn local_contribution_precedence_and_supersede() {
    let tmp = std::env::temp_dir().join(format!(
        "kuali-care-contributions-test-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    kuali_care_lib::corpus::set_corpus_cache_dir(tmp.clone());

    let engine = TranslationEngine::new();

    // -- Sin contribuciones: la frase cae al léxico embebido ------------------
    let before = engine
        .translate_text("es", "wix", "kuali-contrib-fiebre")
        .unwrap();

    // -- Alta de la contribución: efecto inmediato (DL-1) ----------------------
    let conn = open_connection().unwrap();
    insert_contribution(
        &conn,
        &NewLocalContribution {
            language_code: "wix".to_string(),
            spanish_text: "kuali-contrib-fiebre".to_string(),
            translated_text: "kuali-contrib-wix-fiebre".to_string(),
            category: "sintomas".to_string(),
            notes: "contribución de prueba".to_string(),
            corrects_entry: None,
        },
    )
    .unwrap();
    drop(conn);

    // La traducción real del motor usa la contribución (criterio de cierre F-5).
    assert_eq!(
        engine
            .translate_text("es", "wix", "kuali-contrib-fiebre")
            .unwrap(),
        "kuali-contrib-wix-fiebre"
    );
    assert_ne!(before, "kuali-contrib-wix-fiebre");

    // -- Contribución > paquete léxico activo (DL-1) ---------------------------
    save_active_package(&kuali_care_lib::packages::Package::Lexicon(
        lexicon_package("kuali-contrib-fiebre", "kuali-pkg-wix-fiebre", "1.0.0"),
    ))
    .unwrap();

    assert_eq!(
        engine
            .translate_text("es", "wix", "kuali-contrib-fiebre")
            .unwrap(),
        "kuali-contrib-wix-fiebre",
        "la contribución ACTIVE vence al paquete"
    );

    // -- Auto-superseión (DL-11): el paquete trae el mismo contenido ----------
    supersede_on_lexicon_import(&lexicon_package(
        "kuali-contrib-fiebre",
        "kuali-contrib-wix-fiebre",
        "2.0.0",
    ));

    let conn = open_connection().unwrap();
    let rows = list_contributions(&conn, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, STATUS_SUPERSEDED);
    drop(conn);

    // Superada la contribución, el paquete oficial manda.
    assert_eq!(
        engine
            .translate_text("es", "wix", "kuali-contrib-fiebre")
            .unwrap(),
        "kuali-pkg-wix-fiebre"
    );

    // -- Export de la solicitud (§4.5): JSON válido en disco ------------------
    let conn = open_connection().unwrap();
    insert_contribution(
        &conn,
        &NewLocalContribution {
            language_code: "wix".to_string(),
            spanish_text: "kuali-contrib-tos".to_string(),
            translated_text: "kuali-contrib-wix-tos".to_string(),
            category: "sintomas".to_string(),
            notes: String::new(),
            corrects_entry: None,
        },
    )
    .unwrap();

    let out = tmp.join("solicitud-contribuciones.json");
    let count = kuali_care_lib::contributions::export_contributions(
        &conn,
        out.to_str().unwrap(),
        None,
        None,
    )
    .unwrap();
    drop(conn);

    assert_eq!(count, 1);
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(value["header"]["kind"], "local-contributions");
    assert_eq!(value["header"]["counts"]["contributions"], 1);
    assert_eq!(
        value["contributions"][0]["spanishText"],
        "kuali-contrib-tos"
    );
    assert!(value["contributions"][0]["fingerprint"].is_null());

    // -- Limpieza: sin contribución ni paquete, vuelve la base embebida -------
    let conn = open_connection().unwrap();
    assert!(delete_contribution(&conn, rows[0].id).unwrap());
    drop(conn);
    assert!(remove_active_package(PackageKind::Lexicon, Some("wix")).unwrap());
    assert_ne!(
        engine
            .translate_text("es", "wix", "kuali-contrib-fiebre")
            .unwrap(),
        "kuali-contrib-wix-fiebre"
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
