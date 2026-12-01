"""Contrato canónico de checksum del corpus.

Espejo exacto del doc-comment de `CHECKSUM_PREFIX` en
`src-tauri/src/packages.rs` y de `lexicon_records()` / `clinical_records()` /
`es_rules_records()` / `canonical_checksum()`:

- Registros unidos por ``"\\n"`` sin newline final; separador ``|``.
- Campos nulos como cadena vacía (``unwrap_or("")``).
- SHA-256 hexadecimal minúsculas con prefijo ``sha256:``.
- La cabecera NUNCA se hashea: solo el cuerpo.

Orden de registros:

- lexicon (primero todos los concepts, luego todas las translations, en el
  orden de sus arreglos):
    ``C|id|spanishText|category|subcategory|description|criticality``
    ``T|id|conceptId|languageCode|text|variant|notes|source|status|createdAt``
- clinical:
    ``P|variant1|…|variantN|target|label``
- es-rules (grupos en orden fijo):
    ``R|S|token``, ``R|SY|from|to``, ``R|V|from|to``, ``R|PT|token``,
    ``R|SV|token``, ``R|EV|token``, ``R|DI|token``, ``R|FT|token``
"""

from __future__ import annotations

import hashlib
from typing import Any

CHECKSUM_PREFIX = "sha256:"

SUPPORTED_FORMAT_VERSION = 1

# Grupos de es-rules en orden fijo: (prefijo de registro, campo del cuerpo).
_ES_RULES_GROUPS: list[tuple[str, str, bool]] = [
    # (prefijo, clave, el grupo usa pares from|to)
    ("S", "stopWords", False),
    ("SY", "synonyms", True),
    ("V", "verbMap", True),
    ("PT", "painTokens", False),
    ("SV", "symptomVerbs", False),
    ("EV", "emotionVerbs", False),
    ("DI", "durationIgnores", False),
    ("FT", "frequencyTokens", False),
]


def _field(value: Any) -> str:
    """Campo canónico: null -> cadena vacía (espejo de ``unwrap_or("")``)."""
    return "" if value is None else str(value)


def _record(*parts: str) -> str:
    return "|".join(parts)


def lexicon_records(concepts: list[dict], translations: list[dict]) -> list[str]:
    records: list[str] = []
    for concept in concepts:
        records.append(
            _record(
                "C",
                _field(concept.get("id")),
                _field(concept.get("spanishText")),
                _field(concept.get("category")),
                _field(concept.get("subcategory")),
                _field(concept.get("description")),
                _field(concept.get("criticality")),
            )
        )
    for translation in translations:
        records.append(
            _record(
                "T",
                _field(translation.get("id")),
                _field(translation.get("conceptId")),
                _field(translation.get("languageCode")),
                _field(translation.get("text")),
                _field(translation.get("variant")),
                _field(translation.get("notes")),
                _field(translation.get("source")),
                _field(translation.get("status")),
                _field(translation.get("createdAt")),
            )
        )
    return records


def clinical_records(phrases: list[dict]) -> list[str]:
    records: list[str] = []
    for phrase in phrases:
        parts = ["P"]
        parts.extend(_field(variant) for variant in phrase.get("variants", []))
        parts.append(_field(phrase.get("target")))
        parts.append(_field(phrase.get("label")))
        records.append(_record(*parts))
    return records


def es_rules_records(rules: dict) -> list[str]:
    records: list[str] = []
    for prefix, key, uses_pairs in _ES_RULES_GROUPS:
        for entry in rules.get(key, []):
            if uses_pairs:
                records.append(_record("R", prefix, _field(entry[0]), _field(entry[1])))
            else:
                records.append(_record("R", prefix, _field(entry)))
    return records


def body_records(package: dict) -> list[str]:
    """Registros canónicos del cuerpo de un paquete parseado (dict JSON)."""
    kind = package["header"]["kind"]
    if kind == "lexicon":
        return lexicon_records(package["concepts"], package["translations"])
    if kind == "clinical":
        return clinical_records(package["phrases"])
    if kind == "es-rules":
        return es_rules_records(package["rules"])
    raise ValueError(f"kind desconocido: {kind!r}")


def checksum_of_records(records: list[str]) -> str:
    digest = hashlib.sha256("\n".join(records).encode("utf-8")).hexdigest()
    return f"{CHECKSUM_PREFIX}{digest}"


def package_checksum(package: dict) -> str:
    return checksum_of_records(body_records(package))


def checksum_matches(declared: str, computed: str) -> bool:
    """Comparación insensible a mayúsculas y tolerante al prefijo (D-8)."""
    declared_hex = declared.strip().removeprefix(CHECKSUM_PREFIX).lower()
    computed_hex = computed.strip().removeprefix(CHECKSUM_PREFIX).lower()
    return declared_hex == computed_hex


def verify_format_version(header: dict) -> None:
    """Rechaza formatVersion mayor a la soportada (§12.1)."""
    if header.get("formatVersion", 0) > SUPPORTED_FORMAT_VERSION:
        raise ValueError(
            f"Versión de formato {header['formatVersion']} no soportada: "
            f"este lector soporta hasta la versión {SUPPORTED_FORMAT_VERSION}."
        )
