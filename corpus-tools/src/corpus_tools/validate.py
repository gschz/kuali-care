"""Validador de paquetes de corpus (§18.1 del plan ODD).

Espejo de `parse_and_validate` en `src-tauri/src/packages.rs`: una falla aquí
es una falla ahí. Verifica por paquete:

- header completo y `formatVersion` compatible (1);
- `kind` válido (`lexicon`/`clinical`/`es-rules`);
- consistencia del código de lengua (obligatorio en lexicon/clinical, prohibido
  en es-rules; las traducciones del léxico deben usarlo);
- ids únicos por colección y referencias `conceptId` existentes (léxico);
- `counts` de la cabecera iguales a los registros reales del cuerpo;
- checksum canónico del cuerpo = `header.checksum`.

Uso: `uv run kuali-corpus-validate <ruta.json>...` (sin rutas: valida todo
`data/packages/*.json`). Devuelve 0 si todos los paquetes pasan, 1 si no.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import Any

from corpus_tools.canonical import (
    SUPPORTED_FORMAT_VERSION,
    checksum_of_records,
    clinical_records,
    es_rules_records,
    lexicon_records,
)
from corpus_tools.masters import read_json

VALID_KINDS = ("lexicon", "clinical", "es-rules")
KINDS_WITH_LANGUAGE = ("lexicon", "clinical")

EXPECTED_BODY_KEYS = {
    "lexicon": ("concepts", "translations"),
    "clinical": ("phrases",),
    "es-rules": ("rules",),
}


def validate_package(package: dict[str, Any], path: str = "<memoria>") -> list[str]:
    """Valida un paquete en memoria; devuelve la lista de problemas (vacía=OK)."""
    errors: list[str] = []
    header = package.get("header")

    if not isinstance(header, dict):
        return [f"{path}: falta el objeto 'header'."]

    kind = header.get("kind")
    if kind not in VALID_KINDS:
        errors.append(f"{path}: 'header.kind' inválido ({kind!r}).")

    format_version = header.get("formatVersion")
    if format_version != SUPPORTED_FORMAT_VERSION:
        errors.append(
            f"{path}: 'header.formatVersion' incompatible ({format_version!r}, "
            f"se requiere {SUPPORTED_FORMAT_VERSION})."
        )
        # Sin formato compatible, el resto del contrato puede no aplicarse.
        return errors

    # Consistencia del código de lengua (§18.1.2).
    lang = header.get("languageCode")
    if kind in KINDS_WITH_LANGUAGE:
        if not isinstance(lang, str) or not lang:
            errors.append(f"{path}: 'header.languageCode' obligatorio en paquetes {kind}.")
        if not isinstance(header.get("languageName"), str) or not header.get("languageName"):
            errors.append(f"{path}: 'header.languageName' obligatorio en paquetes {kind}.")
    elif lang is not None or header.get("languageName") is not None:
        errors.append(
            f"{path}: 'es-rules' es global y no debe declarar languageCode/languageName."
        )

    # Cuerpo por kind.
    if kind == "lexicon":
        errors.extend(_validate_lexicon_body(package, lang, path))
        records = lexicon_records(
            package.get("concepts", []),
            package.get("translations", []),
        )
    elif kind == "clinical":
        errors.extend(_validate_clinical_body(package, path))
        records = clinical_records(package.get("phrases", []))
    elif kind == "es-rules":
        errors.extend(_validate_es_rules_body(package, path))
        records = es_rules_records(package.get("rules", {}))
    else:
        return errors  # kind inválido ya reportado; no hay registros definidos

    # Checksum del cuerpo (§18.1.5).
    checksum = checksum_of_records(records)
    if header.get("checksum") != checksum:
        errors.append(
            f"{path}: checksum del cuerpo no coincide con header.checksum "
            f"(calculado {checksum}, declarado {header.get('checksum')!r})."
        )

    # Counts de cabecera (§18.1.4) — por kind, en el orden del contrato.
    errors.extend(_validate_counts(package, kind, path))
    return errors


def _validate_lexicon_body(package: dict[str, Any], lang: Any, path: str) -> list[str]:
    errors: list[str] = []
    concepts = package.get("concepts")
    translations = package.get("translations")
    if not isinstance(concepts, list) or not isinstance(translations, list):
        return [f"{path}: el cuerpo léxico debe tener 'concepts' y 'translations'."]

    concept_ids: set[str] = set()
    for concept in concepts:
        concept_id = concept.get("id")
        if concept_id in concept_ids:
            errors.append(f"{path}: id de concepto duplicado '{concept_id}'.")
        concept_ids.add(concept_id)
        if not isinstance(concept.get("spanishText"), str) or not concept["spanishText"]:
            errors.append(f"{path}: concepto '{concept_id}' sin spanishText.")

    for translation in translations:
        if translation.get("conceptId") not in concept_ids:
            errors.append(
                f"{path}: traducción '{translation.get('id')}' referencia un "
                f"conceptId inexistente ({translation.get('conceptId')!r})."
            )
        if lang is not None and translation.get("languageCode") != lang:
            errors.append(
                f"{path}: traducción '{translation.get('id')}' con languageCode "
                f"'{translation.get('languageCode')}' ≠ '{lang}'."
            )
    return errors


def _validate_clinical_body(package: dict[str, Any], path: str) -> list[str]:
    phrases = package.get("phrases")
    if not isinstance(phrases, list):
        return [f"{path}: el cuerpo clínico debe tener 'phrases'."]
    errors: list[str] = []
    seen: set[str] = set()
    for index, phrase in enumerate(phrases):
        variants = phrase.get("variants")
        if not isinstance(variants, list) or not variants:
            errors.append(f"{path}: frase {index} sin 'variants'.")
            continue
        for variant in variants:
            if not isinstance(variant, str) or not variant:
                errors.append(f"{path}: frase {index} con variante inválida.")
            elif variant in seen:
                errors.append(f"{path}: frase {index} con variante duplicada '{variant}'.")
            else:
                seen.add(variant)
        if not isinstance(phrase.get("target"), str) or not phrase["target"]:
            errors.append(f"{path}: frase {index} sin 'target'.")
    return errors


def _validate_es_rules_body(package: dict[str, Any], path: str) -> list[str]:
    rules = package.get("rules")
    if not isinstance(rules, dict):
        return [f"{path}: el cuerpo de reglas debe ser el objeto 'rules'."]
    return []


def _validate_counts(package: dict[str, Any], kind: str, path: str) -> list[str]:
    header = package["header"]
    counts = header.get("counts")
    if not isinstance(counts, dict):
        return [f"{path}: falta 'header.counts'."]

    errors: list[str] = []
    if kind == "lexicon":
        expected = {
            "concepts": len(package.get("concepts", [])),
            "translations": len(package.get("translations", [])),
        }
    elif kind == "clinical":
        expected = {"phrases": len(package.get("phrases", []))}
    else:
        rules = package.get("rules", {})
        expected = {
            key: len(rules.get(key, []))
            for key in (
                "stopWords",
                "synonyms",
                "verbMap",
                "painTokens",
                "symptomVerbs",
                "emotionVerbs",
                "durationIgnores",
                "frequencyTokens",
            )
        }
    for key, value in expected.items():
        if counts.get(key) != value:
            errors.append(
                f"{path}: header.counts.{key} = {counts.get(key)!r}, "
                f"pero el cuerpo tiene {value}."
            )
    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="kuali-corpus-validate",
        description="Valida paquetes de corpus de Kuali-Care (§18.1, espejo de packages.rs).",
    )
    parser.add_argument("paths", nargs="*", help="paquetes .json a validar (vacío: data/packages/)")
    args = parser.parse_args(argv)

    root = Path(__file__).resolve().parents[3]
    paths = [Path(p) for p in args.paths]
    if not paths:
        packages_dir = root / "data" / "packages"
        paths = sorted(packages_dir.glob("*.json"))
        if not paths:
            print("No se encontraron paquetes en data/packages/.")
            return 1

    failures = 0
    for path in paths:
        try:
            package = read_json(path)
        except Exception as error:  # JSON inválido: falla de validación
            print(f"FALLA {path}: no es JSON válido ({error}).")
            failures += 1
            continue
        errors = validate_package(package, str(path))
        if errors:
            failures += 1
            for error in errors:
                print(f"FALLA {error}")
        else:
            print(f"OK    {path}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
