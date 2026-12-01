//! Caracterización del snapshot canónico (Fase 1 pendiente del plan ODD).
//!
//! La misma entrada produce el MISMO resultado cuando los datos efectivos son
//! iguales, vengan del recurso embebido o de un Cartucho importado (espec
//! §14.2, "base embebida + extensión importada"). El paquete se construye con
//! el cuerpo EXACTO del recurso embebido `resources/lexicon-wix.json`, así que
//! el merge por ID estable (§14.2) reproduce la misma base: las salidas del
//! golden (`tests/golden/wixarika_regression.json`) no deben cambiar.
//!
//! Test único (sin paralelismo interno) porque fija el directorio de datos
//! global del binario — OnceCell primer-set-gana — como
//! `dynamic_search_test.rs`.

use kuali_care_lib::corpus::{set_corpus_cache_dir, LexiconCorpus};
use kuali_care_lib::packages::{
    remove_active_package, save_active_package, LexiconPackage, Package, PackageHeader, PackageKind,
};
use kuali_care_lib::translation::TranslationEngine;
use serde::Deserialize;

/// Cuerpo del recurso embebido canónico (generado por `scripts/package-corpus.ts`
/// desde la fuente maestra `data/master/lexicon-wix.json`).
const EMBEDDED_BODY_JSON: &str = include_str!("../resources/lexicon-hch.json");

/// Golden compartido con `translation.rs` (NO se modifica: contrato congelado).
const GOLDEN_JSON: &str = include_str!("../tests/golden/wixarika_regression.json");

#[derive(Deserialize)]
struct GoldenEntry {
    input: String,
    source_lang: String,
    target_lang: String,
    expected_output: String,
}

#[test]
fn imported_package_with_embedded_body_matches_embedded_outputs() {
    let tmp = std::env::temp_dir().join(format!(
        "kuali-care-snapshot-equivalence-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    set_corpus_cache_dir(tmp.clone());

    let engine = TranslationEngine::new();
    let golden: Vec<GoldenEntry> =
        serde_json::from_str(GOLDEN_JSON).expect("golden wixarika_regression.json inválido");

    let run_golden = || -> Vec<(GoldenEntry, String)> {
        golden
            .iter()
            .map(|entry| {
                let output = engine
                    .translate_text(&entry.source_lang, &entry.target_lang, &entry.input)
                    .expect("translate_text falla para el golden");
                (
                    GoldenEntry {
                        input: entry.input.clone(),
                        source_lang: entry.source_lang.clone(),
                        target_lang: entry.target_lang.clone(),
                        expected_output: entry.expected_output.clone(),
                    },
                    output,
                )
            })
            .collect()
    };

    // -- Línea base: solo el recurso embebido (sin paquetes ni cache) --------
    let baseline = run_golden();

    // Los casos del golden pasan contra el embebido (regresión congelada).
    for (entry, output) in &baseline {
        assert_eq!(
            output, &entry.expected_output,
            "drift del golden con datos embebidos: {} ({})",
            entry.input, entry.source_lang
        );
    }

    // -- Mismo cuerpo como Cartucho importado activo --------------------------
    let body: LexiconCorpus =
        serde_json::from_str(EMBEDDED_BODY_JSON).expect("recurso embebido inválido");
    let package = Package::Lexicon(LexiconPackage {
        header: PackageHeader {
            kind: PackageKind::Lexicon,
            // El activo lo escribió la propia app tras validar; el checksum
            // no se re-verifica en carga (contrato de `load_active_package`).
            package_version: "1.0.0".to_string(),
            format_version: 1,
            language_code: Some("wix".to_string()),
            language_name: Some("Wixárika".to_string()),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            generated_by: "snapshot-equivalence-test".to_string(),
            counts: Default::default(),
            checksum: String::new(),
            sources: vec!["Caracterización Fase 4 (cuerpo del embebido)".to_string()],
        },
        concepts: body.concepts,
        translations: body.translations,
    });
    save_active_package(&package).unwrap();

    // -- Equivalencia: mismas entradas, mismas salidas ------------------------
    let imported = run_golden();

    assert_eq!(
        baseline.len(),
        imported.len(),
        "el golden debe correr completo en ambos escenarios"
    );
    for (base, imp) in baseline.iter().zip(imported.iter()) {
        assert_eq!(
            base.1, imp.1,
            "drift embebido vs Cartucho importado con el MISMO cuerpo: '{}'",
            base.0.input
        );
        // Y contra el archivo golden (salida visible invariante, §7.4).
        assert_eq!(&imp.1, &imp.0.expected_output);
    }

    // Limpieza: el paquete activo se retira y el embebido vuelve a mandar.
    remove_active_package(PackageKind::Lexicon, Some("wix")).unwrap();
    let reverted = run_golden();
    for (base, output) in baseline.iter().zip(reverted.iter()) {
        assert_eq!(
            base.1, output.1,
            "el embebido debe volver tras retirar el paquete"
        );
    }

    let _ = std::fs::remove_dir_all(&tmp);
}
