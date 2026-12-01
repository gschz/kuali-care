//! Backend dinámico (R-1 del plan `docs/refactor-dinamico.md`).
//!
//! `search_dictionary` parametrizado por lengua (D-R4) y el comando
//! `get_clinical_phrases` (D-R5). Test único (sin paralelismo interno)
//! porque fija el directorio de datos global del binario — OnceCell
//! primer-set-gana — e instala paquetes activos, como
//! `clinical_precedence_test.rs`.

use kuali_care_lib::dictionary::{search_dictionary, DictionarySearchResponse};
use kuali_care_lib::packages::{get_clinical_phrases, remove_active_package, PackageKind};

/// Fixture léxico nayeeri (sintético, D-R8: nunca inventar contenido real).
/// Checksum verificado con `sha256sum` de forma independiente según el
/// contrato canónico (`C|…` y `T|…` unidos por `\n`).
///
/// Los ids son namespaced (`kuali-nay-demo-*`, espec §7.3: los registros
/// nuevos/demo no reutilizan el espacio `c1..c2448` del embebido): la demo
/// debe COEXISTIR con la base embebida, no reemplazar sus registros.
const LEXICON_NAY_JSON: &str = r#"{
  "header": {
    "kind": "lexicon",
    "packageVersion": "1.0.0",
    "formatVersion": 1,
    "languageCode": "nay",
    "languageName": "Nayeeri",
    "createdAt": "2026-01-01T00:00:00Z",
    "generatedBy": "kuali-corpus-tools",
    "counts": { "concepts": 1, "translations": 1 },
    "checksum": "sha256:65c1a0fac17944f5c7a5884bbb8aeab57ae09bf6b57c9b120db1ca442b521d0e",
    "sources": ["Fixture demo R-1 (contenido sintético)"]
  },
  "concepts": [
    { "id": "kuali-nay-demo-c1", "spanishText": "kuali-nay-demo-concept", "category": "sintomas", "subcategory": null, "description": null, "criticality": 1 }
  ],
  "translations": [
    { "id": "kuali-nay-demo-t1", "conceptId": "kuali-nay-demo-c1", "languageCode": "nay", "text": "kuali-nay-demo-wixword", "variant": null, "notes": null, "source": "curated", "status": "APPROVED", "createdAt": "2026-01-01T00:00:00Z" }
  ]
}"#;

/// Fixture clínico nayeeri (sintético, D-R8). Checksum verificado con
/// `sha256sum` (`P|…|target|label`, batch B: sin label el campo cierra vacío).
const CLINICAL_NAY_JSON: &str = r#"{
  "header": {
    "kind": "clinical",
    "packageVersion": "1.0.0",
    "formatVersion": 1,
    "languageCode": "nay",
    "languageName": "Nayeeri",
    "createdAt": "2026-01-01T00:00:00Z",
    "generatedBy": "kuali-corpus-tools",
    "counts": { "phrases": 1 },
    "checksum": "sha256:e9f81e233c73fd81c419e8730c80bf3623b7512dd65baa84233db3f0d93435a6",
    "sources": ["Fixture demo R-1 (contenido sintético)"]
  },
  "phrases": [
    { "variants": ["kuali-nay-frase"], "target": "kuali-nay-target" }
  ]
}"#;

fn install_active(contents: &str, file_name: &str, tmp: &std::path::Path) {
    let packages_dir = tmp.join("packages");
    std::fs::create_dir_all(&packages_dir).unwrap();
    std::fs::write(packages_dir.join(file_name), contents).unwrap();
}

fn search(
    query: &str,
    category: &str,
    language: Option<&str>,
) -> Result<DictionarySearchResponse, String> {
    tauri::async_runtime::block_on(search_dictionary(
        query.to_string(),
        category.to_string(),
        language.map(str::to_string),
        None,
        None,
    ))
}

fn phrases(lang: &str) -> Result<Vec<kuali_care_lib::packages::ClinicalPhrase>, String> {
    tauri::async_runtime::block_on(get_clinical_phrases(lang.to_string()))
}

#[test]
fn dynamic_search_and_clinical_phrases() {
    let tmp = std::env::temp_dir().join(format!(
        "kuali-care-dynamic-search-test-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    kuali_care_lib::corpus::set_corpus_cache_dir(tmp.clone());

    // -- Fase 1: base embebida (sin paquetes activos) -------------------------

    // Paridad D-R4: sin `language` y con Some("wix") devuelven exactamente lo
    // mismo (el default de rankeo es la wixárika histórica).
    for query in ["nepúca", "dolor", "estomago", "kuali-no-existe-xyz"] {
        let none = search(query, "todos", None).unwrap();
        let wix = search(query, "todos", Some("wix")).unwrap();
        assert_eq!(none.total, wix.total, "total distinto para '{}'", query);
        let none_ids: Vec<i32> = none.items.iter().map(|e| e.id).collect();
        let wix_ids: Vec<i32> = wix.items.iter().map(|e| e.id).collect();
        assert_eq!(none_ids, wix_ids, "orden distinto para '{}'", query);
    }

    // Compat exacta: un término wixárika del embebido encuentra su concepto.
    let found = search("nepúca", "todos", None).unwrap();
    assert!(found.total >= 1);
    assert!(found.items.iter().any(|e| e.concept == "estoy sentado"
        && e.translations.get("hch").map(String::as_str) == Some("nepúca")));

    // Las formas del cartucho clínico también deben ser encontrables aunque
    // no existan como entradas léxicas individuales.
    let clinical = search("Peh+iyaka", "todos", Some("hch")).unwrap();
    assert!(clinical.items.iter().any(|e| {
        e.categoria == "salud" && e.translations.get("hch").map(String::as_str) == Some("Peh+iyaka")
    }));

    // Consulta que solo existiría como traducción nay: sin `language` no hay
    // resultados (el rankeo histórico solo mira wix).
    assert_eq!(
        search("kuali-nay-demo-wixword", "todos", None)
            .unwrap()
            .total,
        0
    );

    // A2 (pulido): filtro por lengua tras el rankeo. "sentado" matchea
    // entradas wix por concepto es, pero ninguna tiene clave nay → el
    // resultado queda vacío en vez de mostrar entradas wix disfrazadas de
    // español (riesgo de confusión de lengua clínica).
    let es_match = search("sentado", "todos", Some("nay")).unwrap();
    assert_eq!(
        es_match.total, 0,
        "entradas sin clave nay no deben aparecer con nay activa"
    );

    // -- Fase 2: paquete léxico nay activo ------------------------------------

    install_active(LEXICON_NAY_JSON, "lexicon-nay.json", &tmp);

    // Con `language: "nay"` la entrada demo se encuentra por su traducción.
    let nay = search("kuali-nay-demo-wixword", "todos", Some("nay")).unwrap();
    assert!(nay.total >= 1);
    assert_eq!(nay.items[0].concept, "kuali-nay-demo-concept");
    assert_eq!(
        nay.items[0].translations.get("nay").map(String::as_str),
        Some("kuali-nay-demo-wixword")
    );

    // A2: query que matchea por concepto es Y por traducción nay ("kuali-nay-demo"
    // está en el concepto y en la traducción demo) — la entrada con clave nay
    // sobrevive al filtro.
    let both = search("kuali-nay-demo", "todos", Some("nay")).unwrap();
    assert_eq!(both.total, 1);
    assert_eq!(both.items[0].concept, "kuali-nay-demo-concept");

    // A2: query es genérica que matchea entradas wix por concepto — con nay
    // activa se filtran (ninguna entrada wix tiene clave nay).
    assert_eq!(
        search("sentado", "todos", Some("nay")).unwrap().total,
        0,
        "entradas wix sin clave nay no deben aparecer con nay activa"
    );

    // A2: la navegación sin query (Glossary al abrir) también filtra por
    // lengua — solo la entrada demo (clave nay) aparece con nay activa.
    let browse_nay = search("", "todos", Some("nay")).unwrap();
    assert_eq!(browse_nay.total, 1);
    assert_eq!(browse_nay.items[0].concept, "kuali-nay-demo-concept");

    // A2: sin `language` (wix default) el navegador excluye la entrada demo
    // (sin clave wix) y coincide con la navegación explícita en wix.
    let browse_none = search("", "todos", None).unwrap();
    let browse_wix = search("", "todos", Some("wix")).unwrap();
    assert_eq!(browse_none.total, browse_wix.total);
    assert!(!browse_none
        .items
        .iter()
        .any(|e| e.concept == "kuali-nay-demo-concept"));

    // Misma base de datos, misma consulta, sin `language`: sigue sin haber
    // resultados (prueba de que el rankeo realmente usa la lengua pedida).
    assert_eq!(
        search("kuali-nay-demo-wixword", "todos", None)
            .unwrap()
            .total,
        0
    );

    remove_active_package(PackageKind::Lexicon, Some("nay")).unwrap();

    // -- Fase 3: frases clínicas (D-R5) ---------------------------------------

    let wix_phrases = phrases("wix").unwrap();
    // El embebido wix crece con cada curación; el invariante es que las frases
    // documentadas siguen presentes en su orden original. Desde v1.10.0 las 4
    // frases rápidas + 37 composiciones experimentales del demo van al frente,
    // así que el bloque documentado empieza en el índice 41.
    assert!(
        wix_phrases.len() >= 12,
        "el embebido wix conserva sus frases"
    );
    assert_eq!(wix_phrases[41].target, "piicucuíne");

    // Batch B: orden curado (emergencia-primero) y labels display expuestos
    // por get_clinical_phrases; los variants (matching) no se tocan.
    let expected_order: &[(&str, &str)] = &[
        ("piicucuíne", "¿Qué te duele?"),
        ("p+ticúuye", "¿Estás enfermo/a?"),
        ("haacuísi", "Tengo diarrea"),
        ("cuquíya", "¿Tienes tos?"),
        ("nepeucum+c+", "Tengo sueño"),
        ("haacam++ya", "Tengo hambre"),
        ("cueriét+", "Por favor"),
        ("quenácue'í", "Tráigalo"),
    ];
    for (phrase, (target, label)) in wix_phrases.iter().skip(41).zip(expected_order) {
        assert_eq!(phrase.target, *target, "orden del paquete clínico");
        assert_eq!(
            phrase.label,
            Some((*label).to_string()),
            "label display de {}",
            target
        );
    }

    // Serialización camelCase del contrato del front (variants/target/label).
    let json = serde_json::to_value(&wix_phrases[41]).unwrap();
    assert!(json.get("variants").is_some());
    assert!(json.get("target").is_some());
    assert_eq!(json.get("label").unwrap(), "¿Qué te duele?");

    // Lengua sin paquete ni embebido: vacío con Ok (no error).
    assert!(phrases("nay").unwrap().is_empty());
    assert!(kuali_care_lib::packages::load_clinical("nay")
        .unwrap()
        .is_empty());

    // Paquete clínico nay activo > vacío (D-13/D-R5).
    install_active(CLINICAL_NAY_JSON, "clinical-nay.json", &tmp);
    let nay_phrases = phrases("nay").unwrap();
    assert_eq!(nay_phrases.len(), 1);
    assert_eq!(nay_phrases[0].target, "kuali-nay-target");
    assert_eq!(nay_phrases[0].variants, vec!["kuali-nay-frase"]);
    // Batch B: sin label el campo serializa null (y el registro canónico
    // cierra vacío — checksum del fixture calculado así).
    assert_eq!(nay_phrases[0].label, None);
    // El embebido wix no se ve afectado.
    // El embebido wix crece con cada curación; el invariante es que sigue cargando.
    assert!(phrases("wix").unwrap().len() >= 8);

    // Revertir: sin paquete, nay vuelve a vacío (Ok).
    remove_active_package(PackageKind::Clinical, Some("nay")).unwrap();
    assert!(phrases("nay").unwrap().is_empty());

    let _ = std::fs::remove_dir_all(&tmp);
}
