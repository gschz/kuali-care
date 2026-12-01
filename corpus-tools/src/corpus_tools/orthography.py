"""Capa ortográfica canónica para datos Wixárika.

La forma original nunca se reemplaza. La representación canónica sigue el
alfabeto operativo de Mager et al. (2018) para búsqueda e interoperabilidad:
``a e h i + k m n p r t s u w x y '``. Las conversiones ambiguas se auditan.
"""

from __future__ import annotations

import re
import unicodedata

CANONICAL_ALPHABET = frozenset("aehikmnprstuwxy+'")
LEGACY_VOWELS = {
    "ɨ": "+",
    "ï": "+",
    "ü": "+",
    "Ï": "+",
    "Ü": "+",
    "Ɨ": "+",
    "Ʉ": "+",
}
APOSTROPHES = {"‘": "'", "’": "'", "ʻ": "'", "ʼ": "'", "＇": "'"}
HYPHENS = {"‐", "‑", "‒", "–", "—", "﹘", "﹣", "－"}


def _normalize_chars(text: str) -> tuple[str, list[str]]:
    value = unicodedata.normalize("NFC", text)
    changes: list[str] = []
    output: list[str] = []
    for char in value:
        if char in LEGACY_VOWELS:
            output.append(LEGACY_VOWELS[char])
            changes.append(f"{char}->+")
        elif char in APOSTROPHES:
            output.append("'")
            changes.append(f"{ord(char):04X}->0027")
        elif char in HYPHENS:
            output.append("-")
            changes.append(f"{ord(char):04X}->002D")
        else:
            output.append(char.casefold())
    return "".join(output), changes


def canonical_orthographic(text: str) -> dict:
    """Return canonical orthography, morpheme view, and audit warnings."""
    normalized, changes = _normalize_chars(text)
    morpheme = re.sub(r"\s+", " ", normalized).strip()
    orthographic = re.sub(r"[-]+", " ", morpheme)
    orthographic = re.sub(r"\s+", " ", orthographic).strip()
    warnings = sorted(
        {
            f"unsupported:{char}"
            for char in orthographic
            if char != " " and char not in CANONICAL_ALPHABET
        }
    )
    if "-" in morpheme:
        changes.append("hyphen-preserved-in-morpheme-view")
    if "-" in normalized:
        changes.append("hyphen->space-in-orthographic-view")
    return {
        "original": text,
        "orthographic": orthographic,
        "morpheme": morpheme,
        "changes": changes,
        "warnings": warnings,
        "alphabet": "Mager2018-operational",
    }


def canonical_search(text: str) -> str:
    """Canonical orthographic form used by secondary indexes."""
    return canonical_orthographic(text)["orthographic"]
