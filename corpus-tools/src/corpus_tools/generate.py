"""Generador de corpus — port 1:1 de `scripts/package-corpus.ts` (Fase A).

Fuente maestra (D-7):
  `data/master/lexicon-{lang}.json` (léxico),
  `data/master/clinical-{lang}.json` (frases clínicas),
  `data/master/es-rules.json` (reglas del análisis del español, global D-11),
  con el cuerpo canónico de cada tipo de paquete en camelCase, sin cabecera.

Desde ellas genera:
  (a) `data/packages/kuali-{kind}-…-v{version}.json`: paquetes versionados con
      cabecera completa y checksum del cuerpo (por kind, D-10).
  (b) `src-tauri/resources/lexicon-{lang}.json`: recurso léxico embebido
      canónico (`include_str!` en `dictionary.rs`), mismo cuerpo del paquete.
  (c) `src-tauri/resources/clinical-{lang}.json` + `es-rules.json`: recursos
      embebidos por defecto del motor (`include_str!` en `packages.rs`).

El checksum canónico sigue el contrato de `corpus_tools.canonical`
(CHECKSUM_PREFIX en `packages.rs`): registros `\n` sin newline final,
separador `|`, nulos como cadena vacía, SHA-256 hex minúsculas con prefijo.

`header.createdAt` lo sella cada corrida con el instante actual (igual que hacía
el generador TS). La paridad byte a byte contra la salida TS se verifica en
`tests/test_generate_parity.py` normalizando ese único campo.

Uso:
  uv run kuali-corpus-generate --lang wix [--version X.Y.Z]
      [--clinical-version X.Y.Z] [--es-rules-version X.Y.Z]
      [--sources "a,b"] [--report <ruta.json>]
  uv run kuali-corpus-generate --fixture <ruta.json>
  uv run kuali-corpus-generate --self-test
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from datetime import UTC, datetime
from pathlib import Path

from corpus_tools.canonical import (
    SUPPORTED_FORMAT_VERSION,
    checksum_of_records,
    clinical_records,
    es_rules_records,
    lexicon_records,
)
from corpus_tools.masters import (
    FIXTURE_CREATED_AT,
    FIXTURE_SOURCE,
    SAMPLE_CHECKSUM,
    SAMPLE_CLINICAL_CHECKSUM,
    SAMPLE_ES_RULES_CHECKSUM,
    master_report,
    read_json,
    sample_clinical,
    sample_es_rules,
    sample_master,
    validate_clinical_master,
    validate_es_rules_master,
    validate_master,
    write_json,
)

ROOT = Path(__file__).resolve().parents[3]
MASTER_DIR = ROOT / "data" / "master"
PACKAGES_DIR = ROOT / "data" / "packages"
RESOURCES_DIR = ROOT / "src-tauri" / "resources"

GENERATED_BY = "kuali-corpus-tools"

# Nombre visible por código de lengua; el paquete y la cabecera lo requieren.
# `hch` es el código canónico de Wixárika (ISO 639-3 / IANA, guía §8.1).
# `wix` NO está aquí como destino: es solo un alias legado de lectura que el
# generador canonicaliza a `hch` (los paquetes nuevos nunca se emiten con wix).
LANGUAGE_NAMES: dict[str, str] = {
    "hch": "Wixárika",
    "nay": "Nayeeri",
    "qaa": "Lengua de prueba",
}

# Alias legado → canónico (§8.1). Solo lectura.
LEGACY_LANGUAGE_ALIASES: dict[str, str] = {"wix": "hch"}

# Lengua del recurso léxico embebido canónico (D-3): solo esa base regenera
# `src-tauri/resources/lexicon-<lang>.json`; otras lenguas solo producen su
# paquete.
EMBEDDED_BASE_LANG = "hch"

# Fuente por defecto del corpus migrado.
SOURCE = "Diccionario wixárika–español"

# Fuentes por defecto del contenido migrado del motor (F-6): texto pensado para
# mostrarse en la vista Corpus, sin referencias internas del repo.
CLINICAL_SOURCE = "Frases clínicas wixárika–español"
ES_RULES_SOURCE = "Reglas del análisis del español"

SEMVER_RE = re.compile(r"^\d+\.\d+\.\d+$")


def iso_now() -> str:
    """Instante actual en formato JS `Date.toISOString()` (ms, Z)."""
    now = datetime.now(UTC)
    return now.strftime("%Y-%m-%dT%H:%M:%S.") + f"{now.microsecond // 1000:03d}Z"


def parse_sources(sources_flag: str | None, fallback: str | list[str] | None) -> list[str]:
    if sources_flag is not None:
        return [source.strip() for source in sources_flag.split(",") if source.strip()]
    if isinstance(fallback, list):
        return [source for source in fallback if isinstance(source, str) and source.strip()]
    return [fallback] if fallback else []


# ---------------------------------------------------------------------------
# Constructores por kind (cuerpo + cabecera en el MISMO orden de claves que
# el generador TS: JSON.stringify conserva el orden de inserción).
# ---------------------------------------------------------------------------


def build_lexicon(
    master: dict,
    lang: str,
    lang_name: str,
    version: str,
    sources: list[str],
    created_at: str,
) -> dict:
    validate_master(master, lang)
    checksum = checksum_of_records(lexicon_records(master["concepts"], master["translations"]))
    return {
        "header": {
            "kind": "lexicon",
            "packageVersion": version,
            "formatVersion": SUPPORTED_FORMAT_VERSION,
            "languageCode": lang,
            "languageName": lang_name,
            "createdAt": created_at,
            "generatedBy": GENERATED_BY,
            "counts": {
                "concepts": len(master["concepts"]),
                "translations": len(master["translations"]),
            },
            "checksum": checksum,
            "sources": sources,
        },
        "concepts": master["concepts"],
        "translations": master["translations"],
    }


def build_clinical(
    master: dict,
    lang: str,
    lang_name: str,
    version: str,
    sources: list[str],
    created_at: str,
) -> dict:
    validate_clinical_master(master, lang)
    checksum = checksum_of_records(clinical_records(master["phrases"]))
    return {
        "header": {
            "kind": "clinical",
            "packageVersion": version,
            "formatVersion": SUPPORTED_FORMAT_VERSION,
            "languageCode": lang,
            "languageName": lang_name,
            "createdAt": created_at,
            "generatedBy": GENERATED_BY,
            "counts": {"phrases": len(master["phrases"])},
            "checksum": checksum,
            "sources": sources,
        },
        "phrases": master["phrases"],
    }


def build_es_rules(
    master: dict,
    version: str,
    sources: list[str],
    created_at: str,
) -> dict:
    validate_es_rules_master(master)
    rules = master["rules"]
    checksum = checksum_of_records(es_rules_records(rules))
    return {
        "header": {
            "kind": "es-rules",
            "packageVersion": version,
            "formatVersion": SUPPORTED_FORMAT_VERSION,
            "createdAt": created_at,
            "generatedBy": GENERATED_BY,
            "counts": {
                "stopWords": len(rules["stopWords"]),
                "synonyms": len(rules["synonyms"]),
                "verbMap": len(rules["verbMap"]),
                "painTokens": len(rules["painTokens"]),
                "symptomVerbs": len(rules["symptomVerbs"]),
                "emotionVerbs": len(rules["emotionVerbs"]),
                "durationIgnores": len(rules["durationIgnores"]),
                "frequencyTokens": len(rules["frequencyTokens"]),
            },
            "checksum": checksum,
            "sources": sources,
        },
        "rules": rules,
    }


# ---------------------------------------------------------------------------
# Escritura por kind: paquete versionado + recurso embebido por defecto
# ---------------------------------------------------------------------------


def write_kind(
    kind: str,
    package: dict,
    master_body: dict,
    lang: str,
    packages_dir: Path,
    resources_dir: Path,
) -> tuple[Path, Path]:
    """Escribe el paquete versionado y el recurso embebido del kind dado."""
    if kind == "lexicon":
        package_path = (
            packages_dir / f"kuali-lexicon-{lang}-v{package['header']['packageVersion']}.json"
        )
        resource_path = resources_dir / f"lexicon-{lang}.json"
        embedded = {
            "concepts": master_body["concepts"],
            "translations": master_body["translations"],
        }
    elif kind == "clinical":
        package_path = (
            packages_dir / f"kuali-clinical-{lang}-v{package['header']['packageVersion']}.json"
        )
        resource_path = resources_dir / f"clinical-{lang}.json"
        embedded = {"phrases": master_body["phrases"]}
    else:  # es-rules (global)
        package_path = packages_dir / f"kuali-es-rules-v{package['header']['packageVersion']}.json"
        resource_path = resources_dir / "es-rules.json"
        embedded = {"rules": master_body["rules"]}

    write_json(package_path, package)
    write_json(resource_path, embedded)
    return package_path, resource_path


# ---------------------------------------------------------------------------
# generate(): flujo completo de una lengua (port de `generate()` en TS)
# ---------------------------------------------------------------------------


def generate(
    lang: str,
    versions: dict[str, str],
    sources_flag: str | None = None,
    report_path: str | None = None,
    master_dir: Path = MASTER_DIR,
    packages_dir: Path = PACKAGES_DIR,
    resources_dir: Path = RESOURCES_DIR,
    quiet: bool = False,
) -> list[Path]:
    """Genera paquetes + recursos de una lengua; devuelve las rutas escritas."""

    def log(message: str) -> None:
        if not quiet:
            print(message)

    # §8.1: canonicalizar el alias legado (`wix` → `hch`) antes de generar.
    # El generador nunca emite un paquete nuevo con `wix`.
    requested_lang = lang
    lang = LEGACY_LANGUAGE_ALIASES.get(lang, lang)
    if lang != requested_lang:
        log(f"Lengua '{requested_lang}' es alias legado: se genera como '{lang}' (§8.1).")

    lang_name = LANGUAGE_NAMES.get(lang)
    if not lang_name:
        raise ValueError(f"Lengua desconocida '{lang}'. Conocidas: {', '.join(LANGUAGE_NAMES)}.")
    for kind, version in versions.items():
        if not SEMVER_RE.match(version):
            raise ValueError(f"La versión '{kind}'='{version}' no es semver X.Y.Z.")

    created_at = iso_now()

    written: list[Path] = []

    # -- Léxico (obligatorio) -------------------------------------------------
    master_path = master_dir / f"lexicon-{lang}.json"
    master = read_json(master_path)
    validate_master(master, lang)
    lexicon = build_lexicon(
        master,
        lang,
        lang_name,
        versions["lexicon"],
        parse_sources(sources_flag, SOURCE),
        created_at,
    )
    package_path, resource_path = write_kind(
        "lexicon", lexicon, master, lang, packages_dir, resources_dir
    )
    written.extend([package_path, resource_path])
    if lang == EMBEDDED_BASE_LANG:
        log(f"Recurso léxico embebido regenerado: {resource_path}.")
    log(f"checksum: {lexicon['header']['checksum']}")
    log(
        f"Paquete escrito: {package_path} (concepts: {len(master['concepts'])}, "
        f"translations: {len(master['translations'])})."
    )

    # -- Reporte de la fuente maestra (Fase 1, espec §7.4) --------------------
    report = master_report(master, lang)
    report["master"] = (
        str(master_path.relative_to(master_dir.parents[1]))
        if master_dir.parents
        else str(master_path)
    )
    if report_path:
        report_target = Path(report_path)
        report_target.parent.mkdir(parents=True, exist_ok=True)
        write_json(report_target, report)
        log(f"Reporte escrito: {report_target}.")
    else:
        log(f"Reporte: {json.dumps(report, ensure_ascii=False)}")

    # -- Clínico por lengua (F-6): paquete versionado + recurso embebido ------
    clinical_master_path = master_dir / f"clinical-{lang}.json"
    if clinical_master_path.exists():
        clinical_master = read_json(clinical_master_path)
        validate_clinical_master(clinical_master, lang)
        # Procedencia: --sources manda; si no, la registrada en el master; si
        # tampoco, la constante histórica del kind.
        master_sources = clinical_master.get("sources")
        clinical_fallback = (
            master_sources
            if isinstance(master_sources, list) and master_sources
            else CLINICAL_SOURCE
        )
        clinical = build_clinical(
            clinical_master,
            lang,
            lang_name,
            versions["clinical"],
            parse_sources(sources_flag, clinical_fallback),
            created_at,
        )
        package_path, resource_path = write_kind(
            "clinical", clinical, clinical_master, lang, packages_dir, resources_dir
        )
        written.extend([package_path, resource_path])
        log(f"Paquete escrito: {package_path} (phrases: {len(clinical_master['phrases'])}).")
        log(f"Recurso embebido regenerado: {resource_path}.")
    else:
        log(
            f"Sin fuente maestra clínica ({clinical_master_path}): no se genera paquete "
            f"'clinical' para '{lang}'."
        )

    # -- es-rules global (F-6, D-11): sin código de lengua --------------------
    es_rules_master_path = master_dir / "es-rules.json"
    if es_rules_master_path.exists():
        es_rules_master = read_json(es_rules_master_path)
        validate_es_rules_master(es_rules_master)
        es_rules = build_es_rules(
            es_rules_master,
            versions["es-rules"],
            parse_sources(sources_flag, ES_RULES_SOURCE),
            created_at,
        )
        package_path, resource_path = write_kind(
            "es-rules", es_rules, es_rules_master, lang, packages_dir, resources_dir
        )
        written.extend([package_path, resource_path])
        log(f"Paquete escrito: {package_path}.")
        log(f"Recurso embebido regenerado: {resource_path}.")
    else:
        log(
            f"Sin fuente maestra de reglas ({es_rules_master_path}): no se genera paquete 'es-rules'."
        )

    return written


# ---------------------------------------------------------------------------
# Self-test (digests conocidos, calculados con shasum -a 256 independiente)
# ---------------------------------------------------------------------------


def self_test() -> None:
    samples = [
        ("lexicon", sample_master(), SAMPLE_CHECKSUM),
        ("clinical", sample_clinical(), SAMPLE_CLINICAL_CHECKSUM),
        ("es-rules", sample_es_rules(), SAMPLE_ES_RULES_CHECKSUM),
    ]
    for kind, master, expected in samples:
        if kind == "lexicon":
            records = lexicon_records(master["concepts"], master["translations"])
        elif kind == "clinical":
            records = clinical_records(master["phrases"])
        else:
            records = es_rules_records(master["rules"])
        checksum = checksum_of_records(records)
        if checksum != expected:
            raise ValueError(
                f"El self-test del checksum canónico ({kind}) falló: "
                f"calculado {checksum}, esperado {expected}."
            )
        print(f"self-test checksum ({kind}): {checksum} (OK)")


# ---------------------------------------------------------------------------
# Fixture (reproducible byte a byte: createdAt fijo)
# ---------------------------------------------------------------------------


def write_fixture(fixture_path: str | Path) -> Path:
    lang = "hch"
    version = "0.0.1"
    master = sample_master()
    checksum = checksum_of_records(lexicon_records(master["concepts"], master["translations"]))
    fixture = {
        "header": {
            "kind": "lexicon",
            "packageVersion": version,
            "formatVersion": SUPPORTED_FORMAT_VERSION,
            "languageCode": lang,
            "languageName": LANGUAGE_NAMES[lang],
            "createdAt": FIXTURE_CREATED_AT,
            "generatedBy": GENERATED_BY,
            "counts": {
                "concepts": len(master["concepts"]),
                "translations": len(master["translations"]),
            },
            "checksum": checksum,
            "sources": [FIXTURE_SOURCE],
        },
        "concepts": master["concepts"],
        "translations": master["translations"],
    }
    path = Path(fixture_path)
    write_json(path, fixture)
    print(f"Fixture escrito: {path} (checksum {checksum}).")
    return path


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="kuali-corpus-generate",
        description="Generador de corpus de Kuali-Care (port Python del generador TS).",
    )
    parser.add_argument("--lang", help="código de lengua (por ejemplo: wix)")
    parser.add_argument("--version", dest="version", help="semver X.Y.Z del paquete léxico")
    parser.add_argument("--clinical-version", dest="clinical_version")
    parser.add_argument("--es-rules-version", dest="es_rules_version")
    parser.add_argument("--sources", help="fuentes separadas por comas")
    parser.add_argument("--report", help="ruta .json del reporte (o nada para imprimirlo)")
    parser.add_argument("--fixture", help="ruta .json del fixture de prueba")
    parser.add_argument("--self-test", action="store_true", help="verifica los digests conocidos")
    args = parser.parse_args(argv)

    if args.self_test:
        self_test()
        return 0

    if args.fixture:
        write_fixture(Path(args.fixture).resolve())
        return 0

    if not args.lang:
        parser.print_help()
        return 1

    def kind_version(flag: str) -> str:
        value = getattr(args, flag)
        return value if value else "1.0.0"

    versions = {
        "lexicon": kind_version("version"),
        "clinical": kind_version("clinical_version"),
        "es-rules": kind_version("es_rules_version"),
    }
    generate(
        args.lang,
        versions,
        sources_flag=args.sources,
        report_path=args.report,
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
