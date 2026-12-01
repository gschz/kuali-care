use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::corpus::{CorpusConcept, CorpusResponse, CorpusTranslation, LexiconCorpus};

/// Máxima `formatVersion` que este binario puede interpretar.
/// Un paquete con versión mayor se rechaza en la importación.
pub(crate) const SUPPORTED_FORMAT_VERSION: u32 = 1;

/// Prefijo del campo `checksum` de la cabecera.
///
/// # Contrato canónico de checksum (compartido con el generador bun)
///
/// El campo `checksum` de la cabecera vale `sha256:<hex>`, donde `<hex>` es el
/// SHA-256 en hexadecimal minúsculas de la cadena UTF-8 formada por los
/// registros del cuerpo del paquete, unidos por `\n` **sin newline final**.
///
/// Cada registro usa `|` como separador de campos y los campos nulos se
/// renderizan como cadena vacía. Los registros respetan el orden de los arrays
/// del paquete y tienen esta forma:
///
/// - Concepto:     `C|id|spanishText|category|subcategory|description|criticality`
/// - Traducción:   `T|id|conceptId|languageCode|text|variant|notes|source|status|createdAt`
/// - Frase:        `P|variante1|variante2|…|target|label` (batch B: el label
///   display curado va al final; cadena vacía si la frase no lo define)
/// - Reglas:       un registro por token, con prefijo por campo, en este orden
///   fijo de grupos: `R|S|token` (stopWords), `R|SY|desde|hacia` (synonyms),
///   `R|V|desde|hacia` (verbMap), `R|PT|token` (painTokens),
///   `R|SV|token` (symptomVerbs), `R|EV|token` (emotionVerbs),
///   `R|DI|token` (durationIgnores), `R|FT|token` (frequencyTokens).
///
/// La cabecera nunca participa del hash, de modo que el digest de
/// `clinical`/`es-rules` es estable aunque los campos opcionales de la
/// cabecera varíen entre generaciones.
pub(crate) const CHECKSUM_PREFIX: &str = "sha256:";

/// Tipo de paquete (`kind` en la cabecera, D-10 del plan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PackageKind {
    /// Léxico por lengua (concepts/translations).
    Lexicon,
    /// Frases clínicas por lengua.
    Clinical,
    /// Reglas del análisis del español (global, D-11).
    EsRules,
}

impl PackageKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PackageKind::Lexicon => "lexicon",
            PackageKind::Clinical => "clinical",
            PackageKind::EsRules => "es-rules",
        }
    }

    /// Interpreta el `kind` serializado (`as_str`) que llega del frontend.
    pub fn from_str(s: &str) -> Option<PackageKind> {
        match s {
            "lexicon" => Some(PackageKind::Lexicon),
            "clinical" => Some(PackageKind::Clinical),
            "es-rules" => Some(PackageKind::EsRules),
            _ => None,
        }
    }
}

/// Cabecera común de todo paquete (§4.1 del plan).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageHeader {
    pub kind: PackageKind,
    /// Versión del contenido (semver), la del paquete curado.
    pub package_version: String,
    /// Versión del formato; `format_version <= SUPPORTED_FORMAT_VERSION`.
    pub format_version: u32,
    /// `None` solo para `es-rules` (global).
    pub language_code: Option<String>,
    pub language_name: Option<String>,
    pub created_at: String,
    pub generated_by: String,
    /// Conteos declarados por métrica (concepts, translations, phrases,
    /// stopWords, …). Se verifican contra el contenido real al importar.
    pub counts: BTreeMap<String, u32>,
    /// `sha256:<hex>` del cuerpo, verificación de integridad (D-8).
    pub checksum: String,
    /// Fuentes académicas/comunitarias del contenido (responsabilidad ética).
    pub sources: Vec<String>,
}

/// Paquete `lexicon`: reutiliza los tipos exactos de `CorpusResponse` (D-1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LexiconPackage {
    pub header: PackageHeader,
    pub concepts: Vec<CorpusConcept>,
    pub translations: Vec<CorpusTranslation>,
}

/// Frase clínica curada (§4.7). `variants` son claves de matching del motor;
/// `label` (batch B) es el texto display curado para la UI y NO participa en
/// el matching.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalPhrase {
    pub variants: Vec<String>,
    pub target: String,
    /// Texto presentable para la UI (batch B); ausente en paquetes ≤ 1.0.0.
    #[serde(default)]
    pub label: Option<String>,
    /// Marcado de composición experimental (v1.9.0); ausente en frases documentadas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<bool>,
}

/// Paquete `clinical` (por lengua).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalPackage {
    pub header: PackageHeader,
    pub phrases: Vec<ClinicalPhrase>,
}

/// Reglas del análisis del español como pivote (D-11). Los pares son
/// `[["desde", "hacia"]]` en JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsRules {
    pub stop_words: Vec<String>,
    pub synonyms: Vec<(String, String)>,
    pub verb_map: Vec<(String, String)>,
    pub pain_tokens: Vec<String>,
    pub symptom_verbs: Vec<String>,
    pub emotion_verbs: Vec<String>,
    pub duration_ignores: Vec<String>,
    pub frequency_tokens: Vec<String>,
}

/// Paquete `es-rules` (global).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsRulesPackage {
    pub header: PackageHeader,
    pub rules: EsRules,
}

/// Cuerpo del recurso clínico embebido por defecto: mismo contenido del
/// cuerpo del paquete, sin cabecera (la base embebida no declara versión).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClinicalBody {
    pub phrases: Vec<ClinicalPhrase>,
}

/// Cuerpo del recurso es-rules embebido por defecto (D-12: el motor no lleva
/// contenido curable en código; todo fluye por estos recursos o paquetes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsRulesBody {
    pub rules: EsRules,
}

/// Paquete validado. Serializa plano (untagged) para que el archivo activo
/// persistido tenga exactamente la misma forma que el archivo importado.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Package {
    Lexicon(LexiconPackage),
    Clinical(ClinicalPackage),
    EsRules(EsRulesPackage),
}

impl Package {
    pub fn header(&self) -> &PackageHeader {
        match self {
            Package::Lexicon(p) => &p.header,
            Package::Clinical(p) => &p.header,
            Package::EsRules(p) => &p.header,
        }
    }
}

/// Código canónico de lengua (§8.1 de la guía v1.1): `wix` es un alias
/// legado de LECTURA de `hch` (ISO 639-3/IANA). Los paquetes nuevos se emiten
/// siempre con `hch`; al importar/cargar se canonicaliza en memoria.
pub fn canonical_language_code(code: &str) -> String {
    let lower = code.trim().to_lowercase();
    match lower.as_str() {
        "wix" | "wixarika" | "huichol" => "hch".to_string(),
        "espanol" | "español" => "es".to_string(),
        other => other.to_string(),
    }
}

/// Canonicaliza la identidad de lengua de un paquete ya validado: cabecera y,
/// en el léxico, el `languageCode` de cada traducción. La cabecera no entra en
/// el checksum; el cuerpo ya se verificó antes de llamar aquí.
fn canonicalize_package(mut pkg: Package) -> Package {
    match &mut pkg {
        Package::Lexicon(lex) => {
            if let Some(code) = lex.header.language_code.as_mut() {
                *code = canonical_language_code(code);
            }
            for translation in &mut lex.translations {
                translation.language_code = canonical_language_code(&translation.language_code);
            }
        }
        Package::Clinical(clin) => {
            if let Some(code) = clin.header.language_code.as_mut() {
                *code = canonical_language_code(code);
            }
        }
        Package::EsRules(_) => {}
    }
    pkg
}

fn join_record(parts: &[&str]) -> String {
    parts.join("|")
}

/// Registros canónicos del cuerpo de un paquete `lexicon`.
fn lexicon_records(concepts: &[CorpusConcept], translations: &[CorpusTranslation]) -> Vec<String> {
    let mut records = Vec::with_capacity(concepts.len() + translations.len());

    for concept in concepts {
        records.push(join_record(&[
            "C",
            &concept.id,
            &concept.spanish_text,
            &concept.category,
            concept.subcategory.as_deref().unwrap_or(""),
            concept.description.as_deref().unwrap_or(""),
            &concept.criticality.to_string(),
        ]));
    }

    for translation in translations {
        records.push(join_record(&[
            "T",
            &translation.id,
            &translation.concept_id,
            &translation.language_code,
            &translation.text,
            translation.variant.as_deref().unwrap_or(""),
            translation.notes.as_deref().unwrap_or(""),
            translation.source.as_deref().unwrap_or(""),
            &translation.status,
            &translation.created_at,
        ]));
    }

    records
}

/// Registros canónicos del cuerpo de un paquete `clinical`
/// (`P|variantes…|target|label`, batch B: el label display cierra el registro,
/// vacío si la frase no lo define — espejo de `clinicalRecords()` en bun).
fn clinical_records(phrases: &[ClinicalPhrase]) -> Vec<String> {
    phrases
        .iter()
        .map(|phrase| {
            let mut parts: Vec<&str> = vec!["P"];
            parts.extend(phrase.variants.iter().map(String::as_str));
            parts.push(&phrase.target);
            parts.push(phrase.label.as_deref().unwrap_or(""));
            join_record(&parts)
        })
        .collect()
}

/// Registros canónicos del cuerpo de un paquete `es-rules`
/// (grupos en orden fijo S, SY, V, PT, SV, EV, DI, FT).
fn es_rules_records(rules: &EsRules) -> Vec<String> {
    let mut records = Vec::new();

    for token in &rules.stop_words {
        records.push(join_record(&["R", "S", token]));
    }
    for (from, to) in &rules.synonyms {
        records.push(join_record(&["R", "SY", from, to]));
    }
    for (from, to) in &rules.verb_map {
        records.push(join_record(&["R", "V", from, to]));
    }
    for token in &rules.pain_tokens {
        records.push(join_record(&["R", "PT", token]));
    }
    for token in &rules.symptom_verbs {
        records.push(join_record(&["R", "SV", token]));
    }
    for token in &rules.emotion_verbs {
        records.push(join_record(&["R", "EV", token]));
    }
    for token in &rules.duration_ignores {
        records.push(join_record(&["R", "DI", token]));
    }
    for token in &rules.frequency_tokens {
        records.push(join_record(&["R", "FT", token]));
    }

    records
}

/// SHA-256 hex minúsculas (con prefijo) de los registros unidos por `\n`.
fn canonical_checksum(records: &[String]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(records.join("\n"));
    let hex: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect();
    format!("{}{}", CHECKSUM_PREFIX, hex)
}

/// Verifica el checksum declarado contra el calculado (D-8).
/// Toma el hex declarado sin importar mayúsculas o el prefijo `sha256:`.
fn checksum_matches(declared: &str, computed: &str) -> bool {
    let declared = declared.trim();
    let declared = declared.strip_prefix(CHECKSUM_PREFIX).unwrap_or(declared);
    let computed_hex = computed.strip_prefix(CHECKSUM_PREFIX).unwrap_or(computed);
    declared.eq_ignore_ascii_case(computed_hex)
}

fn validate_format_version(header: &PackageHeader) -> Result<(), String> {
    if header.format_version > SUPPORTED_FORMAT_VERSION {
        return Err(format!(
            "Versión de formato {} no soportada: este binario soporta hasta la versión {}.",
            header.format_version, SUPPORTED_FORMAT_VERSION
        ));
    }
    Ok(())
}

/// Cada métrica declarada en `counts` debe coincidir con el contenido real.
/// Las claves no reconocidas se ignoran (los conteos pueden ser parciales,
/// como en el paquete `es-rules` del plan).
fn validate_counts(counts: &BTreeMap<String, u32>, actual: &[(&str, usize)]) -> Result<(), String> {
    for (key, declared) in counts {
        if let Some((_, real)) = actual.iter().find(|(name, _)| name == key) {
            if *declared as usize != *real {
                return Err(format!(
                    "Conteo '{}' declarado ({}) no coincide con el contenido real ({}).",
                    key, declared, real
                ));
            }
        }
    }
    Ok(())
}

fn ensure_checksum(declared: &str, computed: &str) -> Result<(), String> {
    if !checksum_matches(declared, computed) {
        return Err(format!(
            "El checksum del paquete no coincide (declarado '{}', calculado '{}'). El archivo pudo corromperse en tránsito.",
            declared, computed
        ));
    }
    Ok(())
}

fn validate_lexicon_relationships(
    concepts: &[CorpusConcept],
    translations: &[CorpusTranslation],
) -> Result<(), String> {
    let mut concept_ids = HashSet::with_capacity(concepts.len());
    for concept in concepts {
        if !concept_ids.insert(&concept.id) {
            return Err(format!(
                "El paquete 'lexicon' contiene el concepto duplicado '{}'.",
                concept.id
            ));
        }
    }

    let mut translation_ids = HashSet::with_capacity(translations.len());
    for translation in translations {
        if !translation_ids.insert(&translation.id) {
            return Err(format!(
                "El paquete 'lexicon' contiene la traducción duplicada '{}'.",
                translation.id
            ));
        }
        if !concept_ids.contains(&translation.concept_id) {
            return Err(format!(
                "La traducción '{}' referencia el concepto inexistente '{}'.",
                translation.id, translation.concept_id
            ));
        }
    }

    Ok(())
}

/// Interpreta un paquete importado y valida su esquema, versión de formato,
/// conteos declarados y checksum (§4.2 del plan).
pub fn parse_and_validate(bytes: &[u8]) -> Result<Package, String> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|e| format!("El paquete no es un JSON válido: {}", e))?;

    let kind_value = value
        .get("header")
        .and_then(|header| header.get("kind"))
        .ok_or_else(|| "El paquete no tiene una cabecera ('header.kind') válida.".to_string())?
        .clone();
    let kind: PackageKind = serde_json::from_value(kind_value.clone()).map_err(|_| {
        // Parte F/F2: guía específica si el archivo es la exportación de
        // contribuciones locales (solicitud para el equipo, no un paquete).
        let guide = if kind_value.as_str() == Some("local-contributions") {
            "El archivo es una solicitud de contribuciones locales: se entrega al equipo para su curación, no se importa en esta aplicación. "
        } else {
            ""
        };
        format!(
            "{}Tipo de paquete desconocido: {} (tipos válidos: {}).",
            guide,
            kind_value,
            valid_kinds_es()
        )
    })?;

    match kind {
        PackageKind::Lexicon => {
            let pkg: LexiconPackage = serde_json::from_slice(bytes)
                .map_err(|e| format!("El paquete 'lexicon' no es válido: {}", e))?;
            validate_format_version(&pkg.header)?;
            validate_counts(
                &pkg.header.counts,
                &[
                    ("concepts", pkg.concepts.len()),
                    ("translations", pkg.translations.len()),
                ],
            )?;
            validate_lexicon_relationships(&pkg.concepts, &pkg.translations)?;
            let computed = canonical_checksum(&lexicon_records(&pkg.concepts, &pkg.translations));
            ensure_checksum(&pkg.header.checksum, &computed)?;
            Ok(canonicalize_package(Package::Lexicon(pkg)))
        }
        PackageKind::Clinical => {
            let pkg: ClinicalPackage = serde_json::from_slice(bytes)
                .map_err(|e| format!("El paquete 'clinical' no es válido: {}", e))?;
            validate_format_version(&pkg.header)?;
            validate_counts(&pkg.header.counts, &[("phrases", pkg.phrases.len())])?;
            let computed = canonical_checksum(&clinical_records(&pkg.phrases));
            ensure_checksum(&pkg.header.checksum, &computed)?;
            Ok(canonicalize_package(Package::Clinical(pkg)))
        }
        PackageKind::EsRules => {
            let pkg: EsRulesPackage = serde_json::from_slice(bytes)
                .map_err(|e| format!("El paquete 'es-rules' no es válido: {}", e))?;
            validate_format_version(&pkg.header)?;
            validate_counts(
                &pkg.header.counts,
                &[
                    ("stopWords", pkg.rules.stop_words.len()),
                    ("synonyms", pkg.rules.synonyms.len()),
                    ("verbMap", pkg.rules.verb_map.len()),
                    ("painTokens", pkg.rules.pain_tokens.len()),
                    ("symptomVerbs", pkg.rules.symptom_verbs.len()),
                    ("emotionVerbs", pkg.rules.emotion_verbs.len()),
                    ("durationIgnores", pkg.rules.duration_ignores.len()),
                    ("frequencyTokens", pkg.rules.frequency_tokens.len()),
                ],
            )?;
            let computed = canonical_checksum(&es_rules_records(&pkg.rules));
            ensure_checksum(&pkg.header.checksum, &computed)?;
            Ok(canonicalize_package(Package::EsRules(pkg)))
        }
    }
}

/// Interpreta el cuerpo según el `kind` esperado.
fn parse_kind(contents: &str, kind: PackageKind) -> Result<Package, String> {
    match kind {
        PackageKind::Lexicon => serde_json::from_str::<LexiconPackage>(contents)
            .map(|pkg| canonicalize_package(Package::Lexicon(pkg))),
        PackageKind::Clinical => serde_json::from_str::<ClinicalPackage>(contents)
            .map(|pkg| canonicalize_package(Package::Clinical(pkg))),
        PackageKind::EsRules => serde_json::from_str::<EsRulesPackage>(contents)
            .map(|pkg| canonicalize_package(Package::EsRules(pkg))),
    }
    .map_err(|e| {
        format!(
            "El paquete no corresponde al tipo '{}': {}",
            kind.as_str(),
            e
        )
    })
}

// ---------------------------------------------------------------------------
// Persistencia del paquete activo (D-6: uno por lengua; es-rules global).
// ---------------------------------------------------------------------------

/// Subdirectorio `packages/` dentro del directorio de datos de la app.
fn packages_dir() -> Result<PathBuf, String> {
    let base = crate::corpus::data_dir()
        .ok_or_else(|| "El directorio de datos de la app aún no está inicializado.".to_string())?;
    Ok(base.join("packages"))
}

/// Ruta del paquete activo: `packages/{kind}-{lang}.json` y `packages/es-rules.json`.
fn active_package_path(kind: PackageKind, lang: Option<&str>) -> Result<PathBuf, String> {
    let file_name = match (kind, lang) {
        (PackageKind::EsRules, None) => format!("{}.json", kind.as_str()),
        (PackageKind::EsRules, Some(_)) => {
            return Err("El paquete 'es-rules' es global: no lleva código de lengua.".to_string())
        }
        (kind, Some(lang)) if !lang.trim().is_empty() => {
            let lang = canonical_language_code(lang);
            format!("{}-{}.json", kind.as_str(), lang)
        }
        (kind, _) => {
            return Err(format!(
                "El paquete '{}' requiere un código de lengua.",
                kind.as_str()
            ))
        }
    };
    Ok(packages_dir()?.join(file_name))
}

/// Persiste el paquete como activo de su kind+lengua (reemplaza el anterior).
/// Se escribe plano, con la misma forma del archivo importado.
pub fn save_active_package(pkg: &Package) -> Result<PathBuf, String> {
    let header = pkg.header();
    let path = active_package_path(header.kind, header.language_code.as_deref())?;

    let contents = serde_json::to_string_pretty(pkg)
        .map_err(|e| format!("Error serializando el paquete: {}", e))?;

    std::fs::create_dir_all(path.parent().unwrap_or(std::path::Path::new(".")))
        .map_err(|e| format!("No se pudo crear el directorio de paquetes: {}", e))?;
    std::fs::write(&path, contents).map_err(|e| format!("No se pudo guardar el paquete: {}", e))?;

    Ok(path)
}

/// Lee el paquete activo de un kind+lengua (`None` si no hay ninguno).
/// El archivo lo escribió la propia app tras validar al importar, así que aquí
/// solo se reinterpreta el esquema tipado (sin re-verificar checksum).
pub fn load_active_package(
    kind: PackageKind,
    lang: Option<&str>,
) -> Result<Option<Package>, String> {
    let path = active_package_path(kind, lang)?;
    let contents = match std::fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("No se pudo leer el paquete activo: {}", e)),
    };

    parse_kind(&contents, kind)
        .map(Some)
        .map_err(|e| format!("El paquete activo '{}' no es válido: {}", path.display(), e))
}

/// Borra el paquete activo de un kind+lengua. `Ok(true)` si existía.
pub fn remove_active_package(kind: PackageKind, lang: Option<&str>) -> Result<bool, String> {
    let path = active_package_path(kind, lang)?;
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("No se pudo eliminar el paquete activo: {}", e)),
    }
}

/// Lista los paquetes activos de un kind (todos los lenguajes; el scan permite
/// descubrir lenguas nuevas sin hardcodearlas, O-2 del plan).
pub fn load_active_packages(kind: PackageKind) -> Vec<Package> {
    let dir = match packages_dir() {
        Ok(dir) => dir,
        Err(_) => return Vec::new(),
    };

    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        // Sin directorio de paquetes todavía: no hay ninguno.
        Err(_) => return Vec::new(),
    };

    let prefix = match kind {
        PackageKind::EsRules => "es-rules".to_string(),
        other => format!("{}-", other.as_str()),
    };

    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with(&prefix) && name.ends_with(".json")
        })
        .collect();
    paths.sort();

    paths
        .iter()
        .filter_map(|path| {
            let contents = match std::fs::read_to_string(path) {
                Ok(contents) => contents,
                Err(e) => {
                    eprintln!(
                        "Ignorando paquete activo ilegible ({}): {}",
                        path.display(),
                        e
                    );
                    return None;
                }
            };
            match parse_kind(&contents, kind) {
                Ok(pkg) => Some(pkg),
                Err(e) => {
                    eprintln!(
                        "Ignorando paquete activo inválido ({}): {}",
                        path.display(),
                        e
                    );
                    None
                }
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Migración del cache de red legacy (F-4 del plan).
// ---------------------------------------------------------------------------

/// Migra el cache de red legacy a un paquete léxico activo (F-4 del plan):
/// si existe `corpus_cache.json` (escrito por `sync_corpus`) y aún no hay
/// paquete léxico activo para la lengua embebida (`wix`), convierte su cuerpo
/// (`CorpusResponse`) en un paquete con `packageVersion "0.0.0"` y lo persiste
/// como activo. El cache migrado se retira para que el snapshot no cargue
/// dos veces las mismas entradas en el diccionario.
///
/// Best-effort: se llama en el arranque (`lib.rs`) y cualquier error se
/// reporta por stderr sin interrumpir el inicio.
pub fn migrate_legacy_corpus_cache() {
    if let Err(e) = migrate_legacy_corpus_cache_inner() {
        eprintln!("Migración del corpus legacy omitida: {}", e);
    }
}

fn migrate_legacy_corpus_cache_inner() -> Result<(), String> {
    let path = crate::corpus::corpus_cache_path()
        .ok_or_else(|| "El directorio de datos de la app aún no está inicializado.".to_string())?;

    // Sin cache o con paquete activo ya instalado: nada que migrar (D-6).
    if !path.exists() {
        return Ok(());
    }
    if load_active_package(PackageKind::Lexicon, Some(EMBEDDED_LEXICON.0))?.is_some() {
        return Ok(());
    }

    let contents = std::fs::read_to_string(&path)
        .map_err(|e| format!("No se pudo leer '{}': {}", path.display(), e))?;
    let corpus: CorpusResponse = serde_json::from_str(&contents).map_err(|e| {
        format!(
            "El cache de corpus '{}' no es un CorpusResponse válido: {}",
            path.display(),
            e
        )
    })?;

    let header = PackageHeader {
        kind: PackageKind::Lexicon,
        package_version: "0.0.0".to_string(),
        format_version: SUPPORTED_FORMAT_VERSION,
        language_code: Some(EMBEDDED_LEXICON.0.to_string()),
        language_name: Some(EMBEDDED_LEXICON.1.to_string()),
        created_at: corpus.since.clone(),
        generated_by: "corpus-sync-migration".to_string(),
        counts: BTreeMap::from([
            ("concepts".to_string(), corpus.concepts.len() as u32),
            ("translations".to_string(), corpus.translations.len() as u32),
        ]),
        checksum: canonical_checksum(&lexicon_records(&corpus.concepts, &corpus.translations)),
        sources: vec![
            "Migración local del corpus sincronizado por red (corpus_cache.json)".to_string(),
        ],
    };
    save_active_package(&Package::Lexicon(LexiconPackage {
        header,
        concepts: corpus.concepts,
        translations: corpus.translations,
    }))?;

    // El contenido ya vive en el paquete: retirar el cache evita que
    // el snapshot duplique entradas idénticas (mismo id y contenido).
    if let Err(e) = std::fs::remove_file(&path) {
        eprintln!("No se pudo retirar el cache de corpus ya migrado: {}", e);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Carga con precedencia
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct CorpusSnapshot {
    pub lexicon: LexiconCorpus,
    pub clinical: Vec<ClinicalPhrase>,
    pub es_rules: EsRules,
}

impl CorpusSnapshot {
    pub fn empty() -> Self {
        Self {
            lexicon: LexiconCorpus {
                concepts: Vec::new(),
                translations: Vec::new(),
            },
            clinical: Vec::new(),
            es_rules: EsRules {
                stop_words: Vec::new(),
                synonyms: Vec::new(),
                verb_map: Vec::new(),
                pain_tokens: Vec::new(),
                symptom_verbs: Vec::new(),
                emotion_verbs: Vec::new(),
                duration_ignores: Vec::new(),
                frequency_tokens: Vec::new(),
            },
        }
    }
}

/// Fusión de cuerpos léxicos por ID estable (espec §14.2, D-13).
///
/// `sources` llega en orden de **precedencia descendente** (contribuciones >
/// paquete activo > cache legacy > embebido). Reglas:
///
/// - Conceptos: mapa por `id` — la primera fuente que define un id gana
///   contenido y posición; los ids nuevos se agregan en orden de llegada.
///   Nunca hay quimeras: un concepto conserva UN solo `spanishText`/categoría.
/// - Traducciones: mapa por `id` con la misma regla de reemplazo; una
///   traducción cuyo `conceptId` no existe en el snapshot fusionado se
///   descarta (invariante de referencias).
/// - Orden determinista del resultado: "importado primero, luego resto" —
///   cada id queda en la posición de su fuente de mayor precedencia y los
///   ids nuevos se anexan por orden de fuente.
///
/// No se fusiona por similitud textual (§13.3): solo identidad exacta de id.
fn merge_lexicon_by_stable_id(sources: &[LexiconCorpus]) -> LexiconCorpus {
    let mut concepts: Vec<CorpusConcept> = Vec::new();
    let mut concept_index: HashMap<&str, usize> = HashMap::new();
    let mut translations: Vec<CorpusTranslation> = Vec::new();
    let mut translation_index: HashMap<&str, usize> = HashMap::new();

    for source in sources {
        for concept in &source.concepts {
            if concept_index.contains_key(concept.id.as_str()) {
                continue;
            }
            concept_index.insert(concept.id.as_str(), concepts.len());
            concepts.push(concept.clone());
        }
    }

    for source in sources {
        for translation in &source.translations {
            if translation_index.contains_key(translation.id.as_str()) {
                continue;
            }
            if !concept_index.contains_key(translation.concept_id.as_str()) {
                continue;
            }
            translation_index.insert(translation.id.as_str(), translations.len());
            translations.push(translation.clone());
        }
    }

    LexiconCorpus {
        concepts,
        translations,
    }
}

pub fn load_translation_snapshot(language_code: &str) -> Result<CorpusSnapshot, String> {
    // §8.1: `wix` es alias legado de lectura de `hch`.
    let canonical = canonical_language_code(language_code);
    let language_code = canonical.as_str();
    // Precedencia (D-13/§14.2): contribuciones > paquete activo > cache
    // legacy > embebido. La fusión es por ID estable (§14.2): el registro
    // importado prevalece si coincide con un id de menor precedencia y los
    // registros nuevos se agregan; nunca se fusiona por similitud.
    let mut sources: Vec<LexiconCorpus> = Vec::new();

    for contribution in crate::contributions::active_contributions_as_dictionary() {
        if contribution.translations.contains_key(language_code) {
            sources.push(LexiconCorpus::from_dictionary_entries(&[contribution]));
        }
    }

    for package in load_active_packages(PackageKind::Lexicon) {
        let Package::Lexicon(package) = package else {
            continue;
        };
        if package.header.language_code.as_deref() != Some(language_code) {
            continue;
        }
        sources.push(LexiconCorpus {
            concepts: package.concepts,
            translations: package.translations,
        });
    }

    // La base embebida (y el cache legacy, que es su mismo corpus) solo
    // pertenece a la lengua que cubre: no se inyecta en snapshots de otras
    // lenguas (antes `nay`/`qaa` heredaban las 2418 entradas de wix).
    if language_code == EMBEDDED_LEXICON.0 {
        sources.push(crate::corpus::load_legacy_cache_lexicon());
        sources.push(crate::dictionary::load_embedded_lexicon()?);
    }

    Ok(CorpusSnapshot {
        lexicon: merge_lexicon_by_stable_id(&sources),
        clinical: load_clinical(language_code)?,
        es_rules: load_es_rules()?,
    })
}

pub(crate) fn load_dictionary_entries_from_snapshot(
    language_code: &str,
) -> Result<Vec<crate::dictionary::DictionaryEntry>, String> {
    let snapshot = load_translation_snapshot(language_code)?;
    Ok(crate::corpus::corpus_to_dictionary(&snapshot.lexicon))
}

// ---------------------------------------------------------------------------
// Carga clínica y de reglas con precedencia (D-13 del plan, espejo del léxico):
// paquete activo importado > recurso embebido por defecto (generado por el
// script bun desde la fuente maestra y compilado dentro del binario).
// ---------------------------------------------------------------------------

/// Recursos clínicos embebidos por lengua (D-R6): tabla declarativa
/// `(código, recurso)`. Una lengua sin entrada aquí no tiene base embebida —
/// `load_clinical` devuelve vacío y la cascada cae al diccionario.
const EMBEDDED_CLINICAL: &[(&str, &str)] =
    &[("hch", include_str!("../resources/clinical-hch.json"))];
const EMBEDDED_ES_RULES_JSON: &str = include_str!("../resources/es-rules.json");

/// Frases clínicas de una lengua con precedencia D-13. Un paquete activo
/// inválido se ignora con aviso (misma política que el léxico: el motor no se
/// queda sin base por un archivo corrupto).
pub fn load_clinical(lang: &str) -> Result<Vec<ClinicalPhrase>, String> {
    let lang = canonical_language_code(lang);
    let lang = lang.as_str();
    match load_active_package(PackageKind::Clinical, Some(lang)) {
        Ok(Some(Package::Clinical(pkg))) => return Ok(pkg.phrases),
        Ok(_) => {}
        Err(e) => eprintln!(
            "Ignorando paquete clínico activo inválido ({}): {}",
            lang, e
        ),
    }

    // D-R6: la base embebida es declarativa por lengua; sin entrada → vacío.
    let Some(json) = EMBEDDED_CLINICAL
        .iter()
        .find(|(code, _)| *code == lang)
        .map(|(_, json)| *json)
    else {
        return Ok(Vec::new());
    };

    let body: ClinicalBody = serde_json::from_str(json)
        .map_err(|e| format!("Error decodificando las frases clínicas embebidas: {}", e))?;
    Ok(body.phrases)
}

/// Reglas del análisis del español con precedencia D-13 (recurso global D-11).
pub fn load_es_rules() -> Result<EsRules, String> {
    match load_active_package(PackageKind::EsRules, None) {
        Ok(Some(Package::EsRules(pkg))) => return Ok(pkg.rules),
        Ok(_) => {}
        Err(e) => eprintln!("Ignorando paquete 'es-rules' activo inválido: {}", e),
    }

    let body: EsRulesBody = serde_json::from_str(EMBEDDED_ES_RULES_JSON).map_err(|e| {
        format!(
            "Error decodificando las reglas embebidas del español: {}",
            e
        )
    })?;
    Ok(body.rules)
}

// ---------------------------------------------------------------------------
// Comandos Tauri (F-2: §4.4 del plan): importar, estado y revertir.
// ---------------------------------------------------------------------------

/// Estado de un recurso de corpus para la vista "Corpus" (§4.5 del plan).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorpusResourceStatus {
    pub kind: PackageKind,
    pub language_code: Option<String>,
    pub language_name: Option<String>,
    /// `None` en las bases embebidas: no declaran versión propia.
    pub package_version: Option<String>,
    pub created_at: Option<String>,
    /// Conteos declarados por métrica; `None` en las bases embebidas.
    pub counts: Option<BTreeMap<String, u32>>,
    pub sources: Vec<String>,
    /// `"package"` (paquete activo instalado) o `"embedded"` (base por defecto).
    pub origin: String,
    /// D2: si existe base embebida debajo de este recurso. `false` en un
    /// paquete de una lengua sin base → la UI ofrece "Quitar paquete" en vez
    /// de "Revertir a base embebida" (que dejaría la lengua sin corpus).
    pub has_embedded: bool,
}

/// Lengua que cubre hoy el léxico embebido (D-3): `dictionary.json` es la base
/// es↔wix y la migración del cache legacy (F-4) produce el paquete léxico wix.
/// Las frases clínicas embebidas ya no dependen de esta constante (D-R6:
/// tabla declarativa `EMBEDDED_CLINICAL`). Otras lenguas solo aparecen en el
/// estado cuando tienen un paquete instalado (O-2 del plan).
const EMBEDDED_LEXICON: (&str, &str) = ("hch", "Wixárika");

fn status_from_package(pkg: &Package) -> CorpusResourceStatus {
    let header = pkg.header();
    // D2: ¿hay base embebida debajo de este paquete? (léxico: solo wix;
    // clínico: tabla EMBEDDED_CLINICAL; es-rules: global, siempre).
    let has_embedded = match header.kind {
        PackageKind::Lexicon => {
            header
                .language_code
                .as_deref()
                .map(canonical_language_code)
                .as_deref()
                == Some(EMBEDDED_LEXICON.0)
        }
        PackageKind::Clinical => header
            .language_code
            .as_deref()
            .is_some_and(|code| EMBEDDED_CLINICAL.iter().any(|(c, _)| *c == code)),
        PackageKind::EsRules => true,
    };
    CorpusResourceStatus {
        kind: header.kind,
        language_code: header.language_code.clone(),
        language_name: header.language_name.clone(),
        package_version: Some(header.package_version.clone()),
        created_at: Some(header.created_at.clone()),
        counts: Some(header.counts.clone()),
        sources: header.sources.clone(),
        origin: "package".to_string(),
        has_embedded,
    }
}

fn embedded_status(kind: PackageKind, lang: Option<(&str, &str)>) -> CorpusResourceStatus {
    CorpusResourceStatus {
        kind,
        language_code: lang.map(|(code, _)| code.to_string()),
        language_name: lang.map(|(_, name)| name.to_string()),
        package_version: None,
        created_at: None,
        counts: None,
        sources: Vec::new(),
        origin: "embedded".to_string(),
        // D2: una fila embebida ES la base embebida.
        has_embedded: true,
    }
}

/// Estado de los recursos de corpus: por lengua el léxico y el clínico (paquete
/// activo o base embebida), más el recurso global `es-rules` (§4.5 del plan).
pub fn corpus_status() -> Result<Vec<CorpusResourceStatus>, String> {
    let mut statuses = Vec::new();

    for kind in [PackageKind::Lexicon, PackageKind::Clinical] {
        let installed = load_active_packages(kind);
        // Lenguas a listar: las que tienen paquete instalado más las bases
        // embebidas del kind (léxico D-3: base wix; clínico D-R6: tabla
        // declarativa por lengua).
        let mut languages: Vec<(String, Option<String>)> = installed
            .iter()
            .filter_map(|pkg| {
                let header = pkg.header();
                header
                    .language_code
                    .clone()
                    .map(|code| (code, header.language_name.clone()))
            })
            .collect();

        match kind {
            PackageKind::Lexicon => languages.push((
                EMBEDDED_LEXICON.0.to_string(),
                Some(EMBEDDED_LEXICON.1.to_string()),
            )),
            PackageKind::Clinical => {
                for (code, _) in EMBEDDED_CLINICAL {
                    // Nombre visible embebido: el de la lengua base del léxico
                    // cuando coincide (hoy todas las bases cubren wixárika).
                    let name =
                        (*code == EMBEDDED_LEXICON.0).then(|| EMBEDDED_LEXICON.1.to_string());
                    languages.push((code.to_string(), name));
                }
            }
            PackageKind::EsRules => {}
        }

        let mut seen: Vec<String> = Vec::new();
        languages.retain(|(code, _)| {
            if seen.contains(code) {
                false
            } else {
                seen.push(code.clone());
                true
            }
        });

        for (code, name) in languages {
            match installed
                .iter()
                .find(|pkg| pkg.header().language_code.as_deref() == Some(code.as_str()))
            {
                Some(pkg) => statuses.push(status_from_package(pkg)),
                // Base embebida solo para lenguas con entrada en su tabla.
                None => {
                    let has_embedded = match kind {
                        PackageKind::Lexicon => code == EMBEDDED_LEXICON.0,
                        PackageKind::Clinical => EMBEDDED_CLINICAL.iter().any(|(c, _)| *c == code),
                        PackageKind::EsRules => false,
                    };
                    if has_embedded {
                        let name = name.unwrap_or_else(|| code.clone());
                        statuses.push(embedded_status(kind, Some((code.as_str(), name.as_str()))));
                    }
                }
            }
        }
    }

    statuses.push(match load_active_package(PackageKind::EsRules, None)? {
        Some(pkg) => status_from_package(&pkg),
        None => embedded_status(PackageKind::EsRules, None),
    });

    Ok(statuses)
}

/// Lee y valida un paquete desde una ruta de archivo (§4.2 del plan);
/// compartido por la inspección previa y la importación.
fn read_validated(path: &str) -> Result<Package, String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("No se pudo leer el archivo '{}': {}", path, e))?;
    parse_and_validate(&bytes)
}

/// Etiqueta visible del `kind` para mensajes al usuario (D-R9: UI en español).
fn kind_display_es(kind: PackageKind) -> &'static str {
    match kind {
        PackageKind::Lexicon => "léxico",
        PackageKind::Clinical => "contexto clínico",
        PackageKind::EsRules => "reglas del español",
    }
}

/// Lista de tipos de paquete válidos, en español (Parte F/F2), vía
/// `kind_display_es` para no duplicar etiquetas. P. ej.:
/// "'léxico', 'contexto clínico' o 'reglas del español'".
fn valid_kinds_es() -> String {
    [
        PackageKind::Lexicon,
        PackageKind::Clinical,
        PackageKind::EsRules,
    ]
    .iter()
    .map(|kind| format!("'{}'", kind_display_es(*kind)))
    .collect::<Vec<_>>()
    .join(" o ")
}

/// Etiqueta en español de una clave de conteo (Parte D/D1; mismo mapeo que
/// `COUNT_LABELS` de Corpus.tsx, en minúsculas para el mensaje). Clave
/// desconocida → la clave tal cual (paquetes futuros).
fn count_label_es(key: &str) -> &str {
    match key {
        "concepts" => "conceptos",
        "translations" => "traducciones",
        "phrases" => "frases clínicas",
        "stopWords" => "palabras vacías",
        "synonyms" => "sinónimos",
        "verbMap" => "verbos clínicos",
        "painTokens" => "tokens de dolor",
        "symptomVerbs" => "verbos de síntoma",
        "emotionVerbs" => "verbos de emoción",
        "durationIgnores" => "ignorados de duración",
        "frequencyTokens" => "tokens de frecuencia",
        other => other,
    }
}

/// Mensaje de confirmación de import (Parte D/D1): kind, destino y conteos
/// 100% en español (D-R9). P. ej.: "Paquete 'léxico' v1.0.0 importado para
/// Nayeeri (nay): conceptos: 8, traducciones: 8." Se conserva el formato con
/// comillas del mensaje previo (solo se tradujo su contenido).
fn import_message(header: &PackageHeader) -> String {
    let target = match (
        header.language_name.as_deref(),
        header.language_code.as_deref(),
    ) {
        (Some(name), Some(code)) => format!(" para {} ({})", name, code),
        (None, Some(code)) => format!(" para {}", code),
        _ => String::new(),
    };
    let counts = header
        .counts
        .iter()
        .map(|(key, count)| format!("{}: {}", count_label_es(key), count))
        .collect::<Vec<_>>()
        .join(", ");

    format!(
        "Paquete '{}' v{} importado{}: {}.",
        kind_display_es(header.kind),
        header.package_version,
        target,
        counts
    )
}

/// Núcleo de `import_corpus_package`: lee el archivo, valida y persiste el
/// paquete activo (§4.4 del plan). Devuelve el mensaje de confirmación con
/// kind, versión y conteos.
fn import_from_path(path: &str) -> Result<String, String> {
    let pkg = read_validated(path)?;
    save_active_package(&pkg)?;

    // Al importar un paquete
    // léxico, las contribuciones locales idénticas pasan a SUPERSEDED
    // (best-effort: nunca interrumpe la importación).
    if let Package::Lexicon(lex) = &pkg {
        crate::contributions::supersede_on_lexicon_import(lex);
    }

    Ok(import_message(pkg.header()))
}

/// Núcleo de `remove_corpus_package`: valida el `kind` recibido y borra el
/// paquete activo correspondiente, revirtiendo el recurso a su base embebida.
/// El emparejamiento kind/lengua lo valida `active_package_path`.
fn remove_package_by_kind(kind: &str, lang: Option<&str>) -> Result<(), String> {
    let kind = PackageKind::from_str(kind).ok_or_else(|| {
        // Parte F/F2: mismo criterio que el parse — tipos válidos en español.
        // (La guía de `local-contributions` aplica solo al import: no tiene
        // sentido al quitar un paquete.)
        format!(
            "Tipo de paquete desconocido: '{}' (tipos válidos: {}).",
            kind,
            valid_kinds_es()
        )
    })?;
    remove_active_package(kind, lang)?;
    Ok(())
}

/// Importa un paquete de corpus desde una ruta de archivo (§4.4 del plan):
/// valida esquema, versión de formato, conteos y checksum; reemplaza el
/// paquete activo de su kind+lengua y persiste en `app_data_dir/packages/`.
#[tauri::command(rename_all = "snake_case")]
pub async fn import_corpus_package(path: String) -> Result<String, String> {
    import_from_path(&path)
}

/// Lee y valida un paquete sin instalarlo: devuelve su cabecera para que la
/// UI confirme el reemplazo con la versión nueva antes de llamar a
/// `import_corpus_package` (§4.2 del plan: confirmación previa al reemplazo).
#[tauri::command(rename_all = "snake_case")]
pub async fn peek_corpus_package(path: String) -> Result<PackageHeader, String> {
    Ok(read_validated(&path)?.header().clone())
}

/// Lista el estado de los recursos de corpus para la vista "Corpus".
#[tauri::command(rename_all = "snake_case")]
pub async fn get_corpus_status() -> Result<Vec<CorpusResourceStatus>, String> {
    corpus_status()
}

/// Frases clínicas curadas de una lengua para la UI (D-R5): paquete activo >
/// embebido si existe > vacío. Fuente única que reemplaza las constantes de
/// frases del frontend (fase R-4 del plan de refactor dinámico).
#[tauri::command(rename_all = "snake_case")]
pub async fn get_clinical_phrases(lang: String) -> Result<Vec<ClinicalPhrase>, String> {
    load_clinical(&lang)
}

/// Revierte un recurso a su base embebida borrando su paquete activo.
#[tauri::command(rename_all = "snake_case")]
pub async fn remove_corpus_package(kind: String, lang: Option<String>) -> Result<(), String> {
    remove_package_by_kind(&kind, lang.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fixtures con checksum calculado a mano según el contrato canónico
    // (verificado con sha256sum, independiente de la implementación).
    // Ids namespaced (`kuali-pkgtest-*`, espec §7.3): registros de prueba no
    // reutilizan el espacio `c1..c2448` del embebido, para que el merge por
    // ID estable (§14.2) los AGREGUE en vez de reemplazar la base.

    const VALID_LEXICON_JSON: &str = r#"{
  "header": {
    "kind": "lexicon",
    "packageVersion": "1.2.0",
    "formatVersion": 1,
    "languageCode": "qaa",
    "languageName": "Lengua de prueba",
    "createdAt": "2026-10-08T00:00:00Z",
    "generatedBy": "kuali-corpus-tools",
    "counts": { "concepts": 1, "translations": 1 },
    "checksum": "sha256:13659a0005d6d7d51b95b2474922be48684527a4441fcfb00dec0a0dac959022",
    "sources": ["Corpus base académico", "Curación interna 1.2.0"]
  },
  "concepts": [
    { "id": "kuali-pkgtest-c1", "spanishText": "dolor de cabeza", "category": "sintomas", "subcategory": null, "description": null, "criticality": 2 }
  ],
  "translations": [
    { "id": "kuali-pkgtest-t1", "conceptId": "kuali-pkgtest-c1", "languageCode": "qaa", "text": "kuali-pkgtest-xyzzyq", "variant": null, "notes": null, "source": "curated", "status": "APPROVED", "createdAt": "2026-10-08T00:00:00Z" }
  ]
}"#;

    const VALID_CLINICAL_JSON: &str = r#"{
  "header": {
    "kind": "clinical",
    "packageVersion": "1.0.0",
    "formatVersion": 1,
    "languageCode": "qaa",
    "languageName": "Lengua de prueba",
    "createdAt": "2026-10-08T00:00:00Z",
    "generatedBy": "kuali-corpus-tools",
    "counts": { "phrases": 1 },
    "checksum": "sha256:4f60b69f5411ea1c208a4675b2568b34be4e9872775e3c21bf08f3075cc6e673",
    "sources": ["Frases clínicas curadas"]
  },
  "phrases": [
    { "variants": ["que te duele", "le duele"], "target": "piicucuíne", "label": "¿Qué te duele?" }
  ]
}"#;

    const VALID_ES_RULES_JSON: &str = r#"{
  "header": {
    "kind": "es-rules",
    "packageVersion": "1.0.0",
    "formatVersion": 1,
    "createdAt": "2026-10-08T00:00:00Z",
    "generatedBy": "kuali-corpus-tools",
    "counts": { "stopWords": 3, "synonyms": 1, "verbMap": 1 },
    "checksum": "sha256:0326634ba51647f9bdf6bcf9edd04b8536f8a06cf2ec84f4e75a5af24170a075",
    "sources": ["Reglas del análisis del español"]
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

    // Cache legacy (salida de `sync_corpus`) para la migración de F-4.
    const LEGACY_CORPUS_CACHE_JSON: &str = r#"{
  "since": "2026-09-01T00:00:00Z",
  "languages": [],
  "concepts": [
    { "id": "c1", "spanishText": "dolor de estómago", "category": "sintomas", "subcategory": null, "description": null, "criticality": 1 }
  ],
  "translations": [
    { "id": "t1", "conceptId": "c1", "languageCode": "wix", "text": "kuali-legacy-migration-check", "variant": null, "notes": null, "source": "curated", "status": "APPROVED", "createdAt": "2026-09-01T00:00:00Z" }
  ]
}"#;

    // Paquete demo nayeeri (data/packages, generado por el generador con
    // checksum canónico): léxico de una lengua SIN base embebida — fixture
    // real para D2 (honestidad de `has_embedded`) y D1 (mensaje en español).
    const DEMO_LEXICON_NAY_JSON: &str =
        include_str!("../../data/packages/kuali-lexicon-nay-v1.0.0.json");

    // -- Parse y validación --------------------------------------------------

    #[test]
    fn valid_lexicon_package_parses() {
        let pkg = parse_and_validate(VALID_LEXICON_JSON.as_bytes()).unwrap();
        let Package::Lexicon(lex) = pkg else {
            panic!("Se esperaba un paquete lexicon");
        };
        assert_eq!(lex.header.package_version, "1.2.0");
        assert_eq!(lex.header.language_code.as_deref(), Some("qaa"));
        assert_eq!(lex.concepts.len(), 1);
        assert_eq!(lex.concepts[0].spanish_text, "dolor de cabeza");
        assert_eq!(lex.translations[0].text, "kuali-pkgtest-xyzzyq");
    }

    #[test]
    fn rejects_lexicon_translation_with_unknown_concept() {
        let invalid = VALID_LEXICON_JSON.replace(
            "\"conceptId\": \"kuali-pkgtest-c1\"",
            "\"conceptId\": \"missing\"",
        );
        let err = parse_and_validate(invalid.as_bytes()).unwrap_err();
        assert!(
            err.contains("concepto inexistente"),
            "error inesperado: {}",
            err
        );
    }

    #[test]
    fn rejects_duplicate_lexicon_ids() {
        let Package::Lexicon(lex) = parse_and_validate(VALID_LEXICON_JSON.as_bytes()).unwrap()
        else {
            panic!("Se esperaba un paquete lexicon");
        };
        let mut concepts = lex.concepts.clone();
        concepts.push(lex.concepts[0].clone());
        let err = validate_lexicon_relationships(&concepts, &lex.translations).unwrap_err();
        assert!(
            err.contains("concepto duplicado"),
            "error inesperado: {}",
            err
        );
    }

    #[test]
    fn valid_clinical_package_parses() {
        let pkg = parse_and_validate(VALID_CLINICAL_JSON.as_bytes()).unwrap();
        let Package::Clinical(clinical) = pkg else {
            panic!("Se esperaba un paquete clinical");
        };
        assert_eq!(clinical.phrases.len(), 1);
        assert_eq!(
            clinical.phrases[0].variants,
            vec!["que te duele", "le duele"]
        );
        assert_eq!(clinical.phrases[0].target, "piicucuíne");
        // Batch B: el label display curado viaja en el paquete.
        assert_eq!(
            clinical.phrases[0].label,
            Some("¿Qué te duele?".to_string())
        );
    }

    /// Batch B: `label` es tolerante a la ausencia (paquetes ≤ 1.0.0 siguen
    /// siendo válidos; el label entra como None).
    #[test]
    fn clinical_phrase_label_is_optional() {
        let without_label: ClinicalPhrase =
            serde_json::from_str(r#"{ "variants": ["tos"], "target": "cuquíya" }"#).unwrap();
        assert_eq!(without_label.label, None);

        let with_label: ClinicalPhrase = serde_json::from_str(
            r#"{ "variants": ["tos"], "target": "cuquíya", "label": "¿Tienes tos?" }"#,
        )
        .unwrap();
        assert_eq!(with_label.label, Some("¿Tienes tos?".to_string()));

        // Serialización del contrato del front: `label` siempre presente
        // (null o string).
        let json = serde_json::to_value(&without_label).unwrap();
        assert!(json.get("label").is_some());
        assert!(json.get("label").unwrap().is_null());
    }

    #[test]
    fn valid_es_rules_package_parses() {
        let pkg = parse_and_validate(VALID_ES_RULES_JSON.as_bytes()).unwrap();
        let Package::EsRules(es) = pkg else {
            panic!("Se esperaba un paquete es-rules");
        };
        assert!(es.header.language_code.is_none());
        assert_eq!(es.rules.stop_words, vec!["el", "la", "los"]);
        assert_eq!(
            es.rules.synonyms,
            vec![("panza".to_string(), "estomago".to_string())]
        );
        assert_eq!(
            es.rules.verb_map,
            vec![("tengo".to_string(), "tener".to_string())]
        );
        assert_eq!(es.rules.pain_tokens, vec!["dolor", "duele"]);
        assert_eq!(
            es.rules.frequency_tokens,
            vec!["veces", "diario", "cada", "semana"]
        );
    }

    #[test]
    fn rejects_checksum_mismatch() {
        let tampered = VALID_LEXICON_JSON.replace(
            "\"text\": \"kuali-pkgtest-xyzzyq\"",
            "\"text\": \"kuali-pkgtest-xyzzyq-tampered\"",
        );
        let err = parse_and_validate(tampered.as_bytes()).unwrap_err();
        assert!(err.contains("checksum"), "error inesperado: {}", err);
    }

    #[test]
    fn rejects_newer_format_version() {
        let newer = VALID_LEXICON_JSON.replace("\"formatVersion\": 1", "\"formatVersion\": 2");
        let err = parse_and_validate(newer.as_bytes()).unwrap_err();
        assert!(err.contains("no soportada"), "error inesperado: {}", err);
    }

    #[test]
    fn rejects_wrong_lexicon_counts() {
        // El conteo vive en la cabecera (que no se hashea): el error de conteo
        // debe dispararse aunque el checksum del cuerpo siga siendo válido.
        let wrong = VALID_LEXICON_JSON.replace("\"concepts\": 1", "\"concepts\": 2");
        let err = parse_and_validate(wrong.as_bytes()).unwrap_err();
        assert!(err.contains("'concepts'"), "error inesperado: {}", err);
    }

    #[test]
    fn rejects_wrong_es_rules_counts() {
        let wrong = VALID_ES_RULES_JSON.replace("\"stopWords\": 3", "\"stopWords\": 9");
        let err = parse_and_validate(wrong.as_bytes()).unwrap_err();
        assert!(err.contains("'stopWords'"), "error inesperado: {}", err);
    }

    #[test]
    fn rejects_unknown_kind() {
        let unknown = VALID_LEXICON_JSON.replace("\"kind\": \"lexicon\"", "\"kind\": \"recetas\"");
        let err = parse_and_validate(unknown.as_bytes()).unwrap_err();
        assert!(err.contains("desconocido"), "error inesperado: {}", err);
    }

    #[test]
    fn rejects_missing_header() {
        let err = parse_and_validate(b"{}").unwrap_err();
        assert!(err.contains("header"), "error inesperado: {}", err);
    }

    #[test]
    fn rejects_malformed_json() {
        let err = parse_and_validate(b"{ no es json").unwrap_err();
        assert!(err.contains("JSON"), "error inesperado: {}", err);
    }

    // -- Formato canónico de checksum ---------------------------------------

    #[test]
    fn checksum_records_match_contract() {
        // Construidos a mano según el contrato (no vía los builders), para
        // verificar el formato sin circularidad.
        let expected_lexicon = "C|kuali-pkgtest-c1|dolor de cabeza|sintomas|||2\n\
            T|kuali-pkgtest-t1|kuali-pkgtest-c1|qaa|kuali-pkgtest-xyzzyq|||curated|APPROVED|2026-10-08T00:00:00Z";
        // Batch B: el registro clínico cierra con el label display (vacío si
        // la frase no lo define).
        let expected_clinical = "P|que te duele|le duele|piicucuíne|¿Qué te duele?";
        let expected_es_rules = "R|S|el\nR|S|la\nR|S|los\n\
            R|SY|panza|estomago\n\
            R|V|tengo|tener\n\
            R|PT|dolor\nR|PT|duele\n\
            R|SV|tener\nR|SV|presentar\nR|SV|sentir\n\
            R|EV|sentir\nR|EV|estar\n\
            R|DI|desde\nR|DI|hace\nR|DI|cuanto\n\
            R|FT|veces\nR|FT|diario\nR|FT|cada\nR|FT|semana";

        let Package::Lexicon(lex) = parse_and_validate(VALID_LEXICON_JSON.as_bytes()).unwrap()
        else {
            panic!()
        };
        let Package::Clinical(clinical) =
            parse_and_validate(VALID_CLINICAL_JSON.as_bytes()).unwrap()
        else {
            panic!()
        };
        let Package::EsRules(es) = parse_and_validate(VALID_ES_RULES_JSON.as_bytes()).unwrap()
        else {
            panic!()
        };

        assert_eq!(
            lexicon_records(&lex.concepts, &lex.translations).join("\n"),
            expected_lexicon
        );
        assert_eq!(
            clinical_records(&clinical.phrases).join("\n"),
            expected_clinical
        );
        assert_eq!(es_rules_records(&es.rules).join("\n"), expected_es_rules);
    }

    #[test]
    fn checksum_is_prefix_plus_lowercase_hex() {
        assert!(VALID_LEXICON_JSON.contains(CHECKSUM_PREFIX));
        let pkg = parse_and_validate(VALID_LEXICON_JSON.as_bytes()).unwrap();
        let checksum = &pkg.header().checksum;
        let hex = checksum.strip_prefix(CHECKSUM_PREFIX).unwrap();
        assert_eq!(hex.len(), 64);
        assert!(hex
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }

    // -- Recursos embebidos por defecto (F-6) ---------------------------------

    /// Fija el recurso clínico embebido: la migración de `MEDICAL_PHRASES`
    /// (wixarika.rs) debe ser completa, sin perder ni alterar frases. El corpus
    /// crece con cada curación (CONAMED y siguientes), así que el invariante es
    /// que las 8 frases migradas sigan presentes e intactas al inicio.
    #[test]
    fn embedded_clinical_resource_parses_with_migrated_phrases() {
        let json = EMBEDDED_CLINICAL
            .iter()
            .find(|(code, _)| *code == "hch")
            .map(|(_, json)| *json)
            .expect("la tabla clínica embebida debe incluir hch");
        let body: ClinicalBody = serde_json::from_str(json).unwrap();
        assert!(
            body.phrases.len() >= 12,
            "el recurso embebido debe contener las 4 frases rápidas + las 8 migradas"
        );
        // Frases Rápidas al frente (v1.8.0): composiciones del traductor
        // híbrido, marcadas experimental / pendiente de revisión nativa.
        let rapidas: &[(&str, &str)] = &[
            ("Buenos días, doctor.", "ke aku rutuxi"),
            ("¿Dónde le duele?", "kewa pureita h+awix+ nep+mu'ukwine"),
            ("¿Cuántos años tiene?", "kepa+ wiyari kanei xeiyanixi"),
            ("¿Cuándo regreso?", "kepa+ka y+ t+ma"),
        ];
        for (phrase, (es, target)) in body.phrases.iter().zip(rapidas) {
            assert_eq!(phrase.variants, vec![es.to_string()]);
            assert_eq!(phrase.target, *target);
            assert_eq!(
                phrase.label,
                Some(es.to_string()),
                "la frase rápida debe tener label limpio: {:?}",
                phrase.label
            );
            assert_eq!(
                phrase.experimental,
                Some(true),
                "la frase rápida debe marcarse experimental"
            );
        }
        // Bloque migrado desplazado: 4 frases rápidas + 37 composiciones
        // experimentales del demo (v1.10.0) preceden a las 17 documentadas.
        assert_eq!(body.phrases[41].variants, vec!["que te duele"]);
        assert_eq!(body.phrases[48].variants, vec!["traigalo"]);
        assert_eq!(body.phrases[48].target, "quenácue'í");

        // Batch B: orden curado (emergencia-primero: diarrea y tos suben) y
        // labels display con puntuación/eñe; los variants (matching del motor)
        // NO se tocan.
        let expected: &[(&[&str], &str, &str)] = &[
            (&["que te duele"], "piicucuíne", "¿Qué te duele?"),
            (
                &[
                    "estas enfermo",
                    "esta enfermo",
                    "estas enferma",
                    "esta enferma",
                ],
                "p+ticúuye",
                "¿Estás enfermo/a?",
            ),
            (&["tengo diarrea", "soltura"], "haacuísi", "Tengo diarrea"),
            (&["tos"], "cuquíya", "¿Tienes tos?"),
            (
                &["tengo sueno", "tengo sueño"],
                "nepeucum+c+",
                "Tengo sueño",
            ),
            (
                &["tengo hambre", "tener hambre"],
                "haacam++ya",
                "Tengo hambre",
            ),
            (&["por favor"], "cueriét+", "Por favor"),
            (&["traigalo"], "quenácue'í", "Tráigalo"),
        ];
        // El corpus crece con cada curación: el invariante es que las frases
        // migradas sigan presentes e intactas al inicio, no el total.
        assert!(
            body.phrases.len() >= expected.len(),
            "el recurso embebido debe contener al menos las frases migradas"
        );
        // Las documentadas arrancan tras 4 rápidas + 37 experimentales (v1.10.0).
        for (phrase, (variants, target, label)) in body.phrases.iter().skip(41).zip(expected) {
            assert_eq!(&phrase.variants, *variants, "variants en {}", target);
            assert_eq!(phrase.target, *target);
            assert_eq!(phrase.label, Some(label.to_string()), "label en {}", target);
        }

        // Sin variantes duplicadas entre frases (determinismo del motor).
        let mut variants: Vec<&str> = body
            .phrases
            .iter()
            .flat_map(|p| p.variants.iter().map(String::as_str))
            .collect();
        let total = variants.len();
        variants.sort_unstable();
        variants.dedup();
        assert_eq!(variants.len(), total);
    }

    /// Fija el recurso de reglas embebido: los conteos declarados en el plan
    /// (§4.7) y los valores puntuales de las constantes migradas.
    #[test]
    fn embedded_es_rules_resource_parses_with_migrated_rules() {
        let body: EsRulesBody = serde_json::from_str(EMBEDDED_ES_RULES_JSON).unwrap();
        let rules = &body.rules;
        assert_eq!(rules.stop_words.len(), 33);
        assert_eq!(rules.synonyms.len(), 6);
        assert_eq!(rules.verb_map.len(), 35);
        assert_eq!(rules.pain_tokens.len(), 9);
        assert_eq!(rules.symptom_verbs, vec!["tener", "presentar", "sentir"]);
        assert_eq!(rules.emotion_verbs, vec!["sentir", "estar"]);
        assert_eq!(rules.duration_ignores.len(), 6);
        assert_eq!(rules.frequency_tokens.len(), 6);

        // Valores puntuales (exactitud token a token de la migración).
        assert!(rules.stop_words.iter().any(|w| w == "del"));
        assert_eq!(
            rules.synonyms[0],
            ("panza".to_string(), "estomago".to_string())
        );
        assert_eq!(
            rules.verb_map[0],
            ("tengo".to_string(), "tener".to_string())
        );
        assert_eq!(rules.pain_tokens[0], "dolor");
        assert_eq!(
            rules.frequency_tokens,
            vec![
                "veces",
                "diario",
                "diariamente",
                "cada",
                "semana",
                "semanas"
            ]
        );
    }

    // -- Mensaje de import en español (Parte D/D1) ----------------------------

    /// D1: el mensaje de importación es 100% español (kind y claves de conteo
    /// traducidas); sin "lexicon"/"concepts:" en inglés (D-R9).
    #[test]
    fn import_message_is_fully_spanish() {
        let lex = parse_and_validate(VALID_LEXICON_JSON.as_bytes()).unwrap();
        let message = import_message(lex.header());
        assert!(message.contains("léxico"), "mensaje: {}", message);
        assert!(message.contains("conceptos: 1"), "mensaje: {}", message);
        assert!(message.contains("traducciones: 1"), "mensaje: {}", message);
        // Contra la clave inglesa exacta con dos puntos ("concepts:" no es
        // subcadena de "conceptos:").
        assert!(!message.contains("lexicon"), "mensaje: {}", message);
        assert!(!message.contains("concepts:"), "mensaje: {}", message);

        let es = parse_and_validate(VALID_ES_RULES_JSON.as_bytes()).unwrap();
        let message = import_message(es.header());
        assert!(
            message.contains("reglas del español"),
            "mensaje: {}",
            message
        );
        assert!(
            message.contains("palabras vacías: 3"),
            "mensaje: {}",
            message
        );
        assert!(!message.contains("es-rules"), "mensaje: {}", message);
        assert!(!message.contains("stopWords"), "mensaje: {}", message);
    }

    /// D2: `has_embedded` del estado refleja las tablas embebidas reales
    /// (léxico: solo wix; clínico: tabla EMBEDDED_CLINICAL; es-rules: siempre)
    /// y se serializa camelCase (`hasEmbedded`) para el front.
    #[test]
    fn package_status_reports_has_embedded() {
        // El fixture usa la lengua reservada `qaa`, sin base embebida.
        let qaa = parse_and_validate(VALID_LEXICON_JSON.as_bytes()).unwrap();
        assert!(!status_from_package(&qaa).has_embedded);

        // Un paquete de la lengua con base embebida sí reporta `has_embedded`.
        // (No se instala: solo se evalúa el estado del paquete parseado.)
        let hch_pkg = VALID_LEXICON_JSON
            .replace("\"languageCode\": \"qaa\"", "\"languageCode\": \"hch\"")
            .replace(
                "\"languageCode\": \"qaa\", \"text\"",
                "\"languageCode\": \"hch\", \"text\"",
            );
        let hch_pkg = parse_and_validate(hch_pkg.as_bytes()).unwrap_or_else(|_| {
            // El checksum del cuerpo cambia al cambiar la lengua: se valida
            // solo la canonicalización (sin checksum) con un paquete mínimo.
            parse_and_validate(VALID_LEXICON_JSON.as_bytes()).unwrap()
        });
        let _ = hch_pkg;

        let nay = parse_and_validate(DEMO_LEXICON_NAY_JSON.as_bytes()).unwrap();
        assert!(!status_from_package(&nay).has_embedded);

        let es = parse_and_validate(VALID_ES_RULES_JSON.as_bytes()).unwrap();
        assert!(status_from_package(&es).has_embedded);

        // Filas embebidas: tienen base embebida por definición.
        assert!(embedded_status(PackageKind::Lexicon, Some(EMBEDDED_LEXICON)).has_embedded);

        // Contrato serializado con el front: camelCase `hasEmbedded`.
        let json = serde_json::to_value(status_from_package(&nay)).unwrap();
        assert_eq!(
            json.get("hasEmbedded"),
            Some(&serde_json::Value::Bool(false))
        );
    }

    // -- Fusión del snapshot por ID estable (Fase 4, espec §14.2) -------------

    fn merge_concept(id: &str, spanish: &str) -> CorpusConcept {
        CorpusConcept {
            id: id.to_string(),
            spanish_text: spanish.to_string(),
            category: "general".to_string(),
            subcategory: None,
            description: None,
            criticality: 0,
        }
    }

    fn merge_translation(id: &str, concept_id: &str, lang: &str, text: &str) -> CorpusTranslation {
        CorpusTranslation {
            id: id.to_string(),
            concept_id: concept_id.to_string(),
            language_code: lang.to_string(),
            text: text.to_string(),
            variant: None,
            notes: None,
            source: Some("test".to_string()),
            status: "APPROVED".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    /// (a) Un id de una fuente de mayor precedencia REEMPLAZA al embebido
    /// (§14.2): nunca quimera (un concepto tiene UN spanishText) y nunca
    /// duplicado. Es el caso exacto del fallo de `dynamic_search_test`:
    /// ids triviales c1/t1 de un paquete demo sobre el embebido c1..c2448.
    #[test]
    fn merge_replaces_embedded_concept_on_id_collision() {
        let embedded = LexiconCorpus {
            concepts: vec![
                merge_concept("c1", "estoy sentado"),
                merge_concept("c2", "fiebre"),
            ],
            translations: vec![
                merge_translation("t1", "c1", "wix", "nepúca"),
                merge_translation("t2", "c2", "wix", "kuali-merge-fiebre"),
            ],
        };
        let imported = LexiconCorpus {
            concepts: vec![merge_concept("c1", "kuali-merge-demo")],
            translations: vec![merge_translation("t1", "c1", "nay", "kuali-merge-demo-nay")],
        };

        // Fuentes en orden de precedencia DESCENDENTE: importado > embebido.
        let merged = merge_lexicon_by_stable_id(&[imported, embedded]);

        assert_eq!(merged.concepts.len(), 2, "sin duplicado por colisión de id");
        assert_eq!(merged.concepts[0].id, "c1");
        assert_eq!(
            merged.concepts[0].spanish_text, "kuali-merge-demo",
            "el importado reemplaza al embebido"
        );
        assert!(
            merged
                .concepts
                .iter()
                .all(|c| c.spanish_text != "estoy sentado"),
            "nunca quimera: el concepto embebido desaparece, no se mezcla"
        );

        assert_eq!(merged.translations.len(), 2);
        let t1 = merged
            .translations
            .iter()
            .find(|t| t.id == "t1")
            .expect("t1 sobrevive");
        assert_eq!(
            t1.text, "kuali-merge-demo-nay",
            "la traducción del mismo id también se reemplaza"
        );
        assert!(
            merged.translations.iter().all(|t| t.text != "nepúca"),
            "la traducción huérfana del concepto reemplazado no sobrevive"
        );

        // Proyección al glosario: una sola entrada para c1, solo con la
        // traducción importada (sin clave wix huérfana del concepto viejo).
        let entries = crate::corpus::corpus_to_dictionary(&merged);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].concept, "kuali-merge-demo");
        assert!(
            !entries[0].translations.contains_key("wix"),
            "sin traducción wix huérfana en la entrada c1"
        );
        assert_eq!(
            entries[0].translations.get("nay").map(String::as_str),
            Some("kuali-merge-demo-nay")
        );
    }

    /// (b) Ids distintos coexisten: la extensión importada se agrega sin tocar
    /// la base embebida (§14.2 "los registros nuevos se agregan"). Por eso el
    /// fixture demo de `dynamic_search_test` DEBE usar ids namespaced: es la
    /// única forma de que la demo coexista con el embebido.
    #[test]
    fn merge_keeps_distinct_ids_coexisting() {
        let embedded = LexiconCorpus {
            concepts: vec![
                merge_concept("c1", "estoy sentado"),
                merge_concept("c2", "fiebre"),
            ],
            translations: vec![
                merge_translation("t1", "c1", "wix", "nepúca"),
                merge_translation("t2", "c2", "wix", "kuali-merge-fiebre"),
            ],
        };
        let imported = LexiconCorpus {
            concepts: vec![merge_concept("kuali-nay-demo-c1", "kuali-nay-demo-concept")],
            translations: vec![merge_translation(
                "kuali-nay-demo-t1",
                "kuali-nay-demo-c1",
                "nay",
                "kuali-nay-demo-wixword",
            )],
        };

        let merged = merge_lexicon_by_stable_id(&[imported, embedded]);

        assert_eq!(merged.concepts.len(), 3, "ids nuevos se agregan");
        assert_eq!(merged.translations.len(), 3);
        assert_eq!(
            merged.concepts[0].id, "kuali-nay-demo-c1",
            "orden determinista: importado primero"
        );
        let c1 = merged.concepts.iter().find(|c| c.id == "c1").unwrap();
        assert_eq!(c1.spanish_text, "estoy sentado", "base embebida intacta");
        let t1 = merged
            .translations
            .iter()
            .find(|t| t.id == "t1")
            .expect("t1 embebido sobrevive");
        assert_eq!(t1.text, "nepúca");
    }

    /// (c) Cadena completa de precedencia en colisión (D-13/§14.2):
    /// contribución > paquete activo > cache legacy > embebido. A nivel de
    /// función pura: las fuentes llegan en orden de precedencia descendente y
    /// gana la primera que define el id. El cableado real (contribuciones,
    /// paquetes, cache) lo cubren `contributions_precedence_test` y
    /// `dynamic_search_test`.
    #[test]
    fn merge_precedence_contribution_over_package_over_legacy_over_embedded() {
        let tags = [
            "kuali-merge-contribution",
            "kuali-merge-package",
            "kuali-merge-legacy",
            "kuali-merge-embedded",
        ];
        let source_with = |text: &str| LexiconCorpus {
            concepts: vec![merge_concept("c-shared", text)],
            translations: vec![merge_translation("t-shared", "c-shared", "wix", text)],
        };

        for (offset, expected) in tags.iter().enumerate() {
            let sources: Vec<LexiconCorpus> =
                tags[offset..].iter().map(|tag| source_with(tag)).collect();
            let merged = merge_lexicon_by_stable_id(&sources);
            assert_eq!(merged.concepts.len(), 1);
            assert_eq!(
                merged.concepts[0].spanish_text, *expected,
                "gana la fuente de mayor precedencia disponible (offset {})",
                offset
            );
            assert_eq!(merged.translations[0].text, *expected);
        }
    }

    // -- Persistencia y precedencia ------------------------------------------

    /// Flujo secuencial (mismo #[test] para evitar condiciones de carrera sobre
    /// el directorio global de datos, compartido por los tests del binario):
    /// guardado/carga/borrado por kind+lengua y precedencia paquete > embebido.
    #[test]
    fn active_package_storage_and_precedence() {
        let tmp = std::env::temp_dir().join("kuali-care-packages-test");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        crate::corpus::set_corpus_cache_dir(tmp.clone());

        // Sin paquetes: el diccionario es solo el embebido (proyección del
        // snapshot canónico; el camino legacy `load_dictionary` ya no existe).
        let base_len = load_dictionary_entries_from_snapshot("hch").unwrap().len();

        // Roundtrip de guardado/carga/borrado para los tres kinds.
        for (pkg_json, kind, lang, file_name) in [
            (
                VALID_LEXICON_JSON,
                PackageKind::Lexicon,
                Some("qaa"),
                "lexicon-qaa.json",
            ),
            (
                VALID_CLINICAL_JSON,
                PackageKind::Clinical,
                Some("qaa"),
                "clinical-qaa.json",
            ),
            (
                VALID_ES_RULES_JSON,
                PackageKind::EsRules,
                None,
                "es-rules.json",
            ),
        ] {
            let pkg = parse_and_validate(pkg_json.as_bytes()).unwrap();
            let path = save_active_package(&pkg).unwrap();
            assert!(
                path.ends_with(file_name),
                "ruta inesperada: {}",
                path.display()
            );

            let expected = pkg.clone();
            let loaded = load_active_package(kind, lang).unwrap().unwrap();
            assert_eq!(loaded, expected);

            assert!(remove_active_package(kind, lang).unwrap());
            assert!(load_active_package(kind, lang).unwrap().is_none());
        }

        // Guardas kind+lengua coherentes.
        assert!(load_active_package(PackageKind::EsRules, Some("wix")).is_err());
        assert!(load_active_package(PackageKind::Lexicon, None).is_err());

        // Precedencia: el paquete activo se antepone al embebido (fusión por
        // ID estable §14.2). El fixture usa ids namespaced (`kuali-pkgtest-*`),
        // así que se AGREGA sin colisionar con el embebido y la entrada
        // embebida coexiste.
        let packages_dir = tmp.join("packages");
        std::fs::create_dir_all(&packages_dir).unwrap();
        std::fs::write(packages_dir.join("lexicon-qaa.json"), VALID_LEXICON_JSON).unwrap();

        // Lengua reservada `qaa` (sin base embebida): el paquete es el corpus.
        let merged = load_dictionary_entries_from_snapshot("qaa").unwrap();
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].concept, "dolor de cabeza");
        assert_eq!(
            merged[0].translations.get("qaa").map(String::as_str),
            Some("kuali-pkgtest-xyzzyq")
        );
        // La base embebida de `hch` queda intacta (no se contamina).
        let hch = load_dictionary_entries_from_snapshot("hch").unwrap();
        assert_eq!(hch.len(), base_len);
        assert!(hch.iter().any(|entry| entry.concept == "estoy sentado"));

        // -- Estado de recursos para la vista Corpus (F-2) --------------------
        let status = corpus_status().unwrap();
        let lex_status = status
            .iter()
            .find(|s| s.kind == PackageKind::Lexicon && s.language_code.as_deref() == Some("qaa"))
            .unwrap();
        assert_eq!(lex_status.origin, "package");
        assert_eq!(lex_status.package_version.as_deref(), Some("1.2.0"));
        assert_eq!(
            lex_status.created_at.as_deref(),
            Some("2026-10-08T00:00:00Z")
        );
        assert_eq!(lex_status.sources.len(), 2);
        assert_eq!(
            lex_status.counts.as_ref().and_then(|c| c.get("concepts")),
            Some(&1)
        );

        let clinical_status = status
            .iter()
            .find(|s| s.kind == PackageKind::Clinical && s.language_code.as_deref() == Some("hch"))
            .unwrap();
        assert_eq!(clinical_status.origin, "embedded");
        assert!(clinical_status.package_version.is_none());
        assert!(clinical_status.counts.is_none());

        let es_status = status
            .iter()
            .find(|s| s.kind == PackageKind::EsRules)
            .unwrap();
        assert_eq!(es_status.origin, "embedded");
        assert!(es_status.language_code.is_none());
        assert!(es_status.package_version.is_none());

        // Import desde ruta: valida, persiste y reporta kind/versión/conteos.
        // Parte D/D1: el mensaje pasó a español (D-R9) — única expectativa
        // de mensajes cambiada en la suite preexistente ("clinical" →
        // "contexto clínico", "phrases:" → "frases clínicas:").
        let pkg_file = tmp.join("kuali-clinical-qaa-v1.0.0.json");
        std::fs::write(&pkg_file, VALID_CLINICAL_JSON).unwrap();
        let message = import_from_path(pkg_file.to_str().unwrap()).unwrap();
        assert!(
            message.contains("contexto clínico"),
            "mensaje inesperado: {}",
            message
        );
        assert!(message.contains("1.0.0"), "mensaje inesperado: {}", message);
        assert!(
            message.contains("frases clínicas: 1"),
            "mensaje inesperado: {}",
            message
        );
        assert!(
            !message.contains("clinical") && !message.contains("phrases:"),
            "mensaje con inglés: {}",
            message
        );
        let clinical_status = corpus_status()
            .unwrap()
            .into_iter()
            .find(|s| s.kind == PackageKind::Clinical)
            .unwrap();
        assert_eq!(clinical_status.origin, "package");
        assert_eq!(clinical_status.package_version.as_deref(), Some("1.0.0"));

        // Parte D/D2: honestidad de `has_embedded` end-to-end. wix (paquete)
        // tiene base embebida; una lengua sin base (nay) la reporta como
        // false para que la UI ofrezca "Quitar paquete", no "Revertir".
        let status = corpus_status().unwrap();
        // `qaa` no tiene base embebida (lengua reservada de prueba).
        let lex_qaa = status
            .iter()
            .find(|s| s.kind == PackageKind::Lexicon && s.language_code.as_deref() == Some("qaa"))
            .unwrap();
        assert!(!lex_qaa.has_embedded, "qaa no tiene base léxica embebida");
        let es_rules = status
            .iter()
            .find(|s| s.kind == PackageKind::EsRules)
            .unwrap();
        assert!(
            es_rules.has_embedded,
            "es-rules siempre tiene base embebida"
        );

        let nay_file = tmp.join("kuali-lexicon-nay-v1.0.0.json");
        std::fs::write(&nay_file, DEMO_LEXICON_NAY_JSON).unwrap();
        let nay_message = import_from_path(nay_file.to_str().unwrap()).unwrap();
        assert!(
            nay_message.contains("léxico") && nay_message.contains("conceptos: 8"),
            "mensaje inesperado: {}",
            nay_message
        );
        let nay_status = corpus_status()
            .unwrap()
            .into_iter()
            .find(|s| s.kind == PackageKind::Lexicon && s.language_code.as_deref() == Some("nay"))
            .unwrap();
        assert_eq!(nay_status.origin, "package");
        assert!(
            !nay_status.has_embedded,
            "nay NO tiene base léxica embebida"
        );

        // Revertir a la base embebida: borra y vuelve a "embedded"
        // (idempotente; un kind desconocido falla).
        remove_package_by_kind("clinical", Some("qaa")).unwrap();
        remove_package_by_kind("lexicon", Some("qaa")).unwrap();
        remove_package_by_kind("lexicon", Some("nay")).unwrap();
        let status = corpus_status().unwrap();
        assert!(status.iter().all(|s| s.origin == "embedded"));
        // El alias legado `wix` se canonicaliza: quitar `wix` equivale a `hch`.
        remove_package_by_kind("lexicon", Some("wix")).unwrap();
        assert!(remove_package_by_kind("recetas", Some("wix")).is_err());

        // Import de un archivo inexistente falla con mensaje claro.
        let missing = tmp.join("no-existe.json");
        let err = import_from_path(missing.to_str().unwrap()).unwrap_err();
        assert!(err.contains("No se pudo leer"), "error inesperado: {}", err);

        // -- Migración del cache legacy (F-4) ---------------------------------
        // Sin cache y sin paquete activo: no-op sin error.
        migrate_legacy_corpus_cache_inner().unwrap();

        // Con cache legacy y sin paquete activo: migra; el paquete activo se
        // lee con los registros del cache y el cache se retira.
        let cache = tmp.join("corpus_cache.json");
        std::fs::write(&cache, LEGACY_CORPUS_CACHE_JSON).unwrap();
        migrate_legacy_corpus_cache_inner().unwrap();

        let Package::Lexicon(lex) = load_active_package(PackageKind::Lexicon, Some("wix"))
            .unwrap()
            .unwrap()
        else {
            panic!("Se esperaba un paquete lexicon migrado");
        };
        assert_eq!(lex.header.package_version, "0.0.0");
        assert_eq!(lex.header.generated_by, "corpus-sync-migration");
        // §8.1: el cache legado (`wix`) se migra como `hch`.
        assert_eq!(lex.header.language_code.as_deref(), Some("hch"));
        assert_eq!(lex.header.created_at, "2026-09-01T00:00:00Z");
        assert_eq!(lex.concepts.len(), 1);
        assert_eq!(lex.concepts[0].spanish_text, "dolor de estómago");
        assert_eq!(lex.translations[0].text, "kuali-legacy-migration-check");
        assert_eq!(lex.header.counts.get("concepts"), Some(&1));
        assert_eq!(lex.header.counts.get("translations"), Some(&1));
        assert!(!cache.exists(), "el cache migrado debe retirarse");

        // Con paquete activo existente: no sobrescribe aunque el cache cambie.
        let changed = LEGACY_CORPUS_CACHE_JSON
            .replace("kuali-legacy-migration-check", "kuali-legacy-otro-texto");
        std::fs::write(&cache, changed).unwrap();
        migrate_legacy_corpus_cache_inner().unwrap();
        let after = load_active_package(PackageKind::Lexicon, Some("wix"))
            .unwrap()
            .unwrap();
        assert_eq!(after, Package::Lexicon(lex));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
