//! Test cruzado de contrato bun↔Rust.
//!
//! El fixture lo genera `scripts/package-corpus.ts --fixture` con la misma
//! implementación del checksum canónico que produce los paquetes
//! distribuibles. Si el contrato cambia en cualquier extremo, este test
//! falla hasta regenerar el fixture (contrato real entre toolchains).

use kuali_care_lib::packages::{parse_and_validate, Package, PackageKind};

fn fixture_bytes() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/sample_lexicon_package.json"
    );
    std::fs::read(path).expect("No se pudo leer el fixture generado por el script bun")
}

#[test]
fn sample_lexicon_package_from_bun_generator_passes_validation() {
    let pkg = parse_and_validate(&fixture_bytes())
        .expect("El paquete generado por el script bun debe pasar la validación Rust");

    let Package::Lexicon(lexicon) = pkg else {
        panic!("Se esperaba un paquete lexicon");
    };

    assert_eq!(lexicon.header.kind, PackageKind::Lexicon);
    assert_eq!(lexicon.header.package_version, "0.0.1");
    assert_eq!(lexicon.header.format_version, 1);
    // El fixture declara `wix`; el importador canonicaliza a `hch` (§8.1).
    assert_eq!(lexicon.header.language_code.as_deref(), Some("hch"));
    assert_eq!(lexicon.header.language_name.as_deref(), Some("Wixárika"));
    assert_eq!(lexicon.concepts.len(), 3);
    assert_eq!(lexicon.translations.len(), 3);
    assert_eq!(lexicon.concepts[0].spanish_text, "dolor de cabeza");
    assert_eq!(lexicon.translations[0].text, "kuali-fix-dolor-cabeza");

    // El checksum declarado ya fue verificado dentro de parse_and_validate;
    // aquí se confirma la forma del contrato (prefijo + hex minúsculas).
    assert!(lexicon.header.checksum.starts_with("sha256:"));
    assert_eq!(lexicon.header.checksum.len(), "sha256:".len() + 64);
}

#[test]
fn tampered_fixture_body_is_rejected() {
    // Alterar el cuerpo sin recalcular el checksum debe rechazarse: el
    // digest canónico calculado por bun debe coincidir con el de Rust.
    let tampered = String::from_utf8(fixture_bytes())
        .expect("El fixture es UTF-8")
        .replace("kuali-fix-fiebre-alta", "variante-adulterada");
    assert_ne!(tampered, "", "El fixture no debe quedar vacío");

    let err = parse_and_validate(tampered.as_bytes()).unwrap_err();
    assert!(err.contains("checksum"), "error inesperado: {}", err);
}
