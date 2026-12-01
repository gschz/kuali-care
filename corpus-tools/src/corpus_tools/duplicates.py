"""Detector de duplicados candidatos (§13 del plan ODD, guía v1.1 §13).

Reglas (§13.2/§13.3):

- Solo los **duplicados exactos** (mismo español, misma traducción en la misma
  lengua, misma categoría) se proponen para dedup automática.
- Variante ortográfica, sinónimo y homónimo NO se fusionan: se reportan como
  `requiresReview` (una similitud calculada no demuestra equivalencia
  lingüística).
- Comparaciones con NFC (§8.5); los textos originales nunca se alteran.

Uso:
  uv run kuali-corpus-duplicates data/master/lexicon-wix.json [--out <ruta.json>]

Sin `--out` imprime el reporte; con `--out` lo escribe (ruta sugerida por la
guía §16: `corpus-data/reports/duplicates-candidates.json`).
"""

from __future__ import annotations

import argparse
import json
import sys
import unicodedata
from pathlib import Path
from typing import Any

from corpus_tools.masters import read_json


def nfc(value: str) -> str:
    """Clave de comparación NFC (§8.5); los originales quedan intactos."""
    return unicodedata.normalize("NFC", value)


def detect_duplicate_candidates(master: dict) -> dict:
    """Detecta candidatos en un cuerpo maestro léxico; nunca modifica registros."""
    concepts = master["concepts"]
    translations = master["translations"]
    lang_by_concept: dict[str, list[dict]] = {}

    for translation in translations:
        lang_by_concept.setdefault(translation["conceptId"], []).append(translation)

    # Agrupa conceptos por clave (spanishText NFC, category).
    groups: dict[tuple[str, str], list[dict]] = {}
    for concept in concepts:
        key = (nfc(concept["spanishText"]), concept["category"])
        groups.setdefault(key, []).append(concept)

    exact_duplicates: list[dict[str, Any]] = []
    requires_review: list[dict[str, Any]] = []

    for (spanish_key, category), group in sorted(groups.items()):
        if len(group) < 2:
            continue
        concept_ids = [concept["id"] for concept in group]
        spanish = group[0]["spanishText"]

        # Traducciones por (lengua, texto NFC) dentro del grupo.
        by_translation: dict[tuple[str, str], list[dict]] = {}
        for concept_id in concept_ids:
            for translation in lang_by_concept.get(concept_id, []):
                key = (translation["languageCode"], nfc(translation["text"]))
                by_translation.setdefault(key, []).append(
                    {"conceptId": concept_id, "translationId": translation["id"]}
                )

        exact_in_group = []
        for (language, text), refs in sorted(by_translation.items()):
            if len(refs) > 1:
                exact_in_group.append(
                    {
                        "languageCode": language,
                        "translatedText": text,
                        "conceptIds": [ref["conceptId"] for ref in refs],
                        "translationIds": [ref["translationId"] for ref in refs],
                    }
                )

        if exact_in_group:
            for candidate in exact_in_group:
                exact_duplicates.append(
                    {
                        "spanishText": spanish,
                        "category": category,
                        "languageCode": candidate["languageCode"],
                        "translatedText": candidate["translatedText"],
                        "conceptIds": candidate["conceptIds"],
                        "translationIds": candidate["translationIds"],
                    }
                )
        else:
            requires_review.append(
                {
                    "spanishText": spanish,
                    "category": category,
                    "conceptIds": concept_ids,
                    "translations": [
                        {"conceptId": concept_id, "translations": lang_by_concept.get(concept_id, [])}
                        for concept_id in concept_ids
                    ],
                }
            )

    return {
        "rule": "solo duplicados exactos se proponen para dedup (§13.2/§13.3)",
        "exactDuplicates": exact_duplicates,
        "requiresReview": requires_review,
        "totals": {
            "concepts": len(concepts),
            "translations": len(translations),
            "exactDuplicateGroups": len(exact_duplicates),
            "requiresReviewGroups": len(requires_review),
        },
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="kuali-corpus-duplicates",
        description="Detecta candidatos de duplicados exactos en una fuente maestra (§13).",
    )
    parser.add_argument("master", help="ruta de la fuente maestra léxica (lexicon-<lang>.json)")
    parser.add_argument("--out", help="ruta .json del reporte (default: imprimir)")
    args = parser.parse_args(argv)

    master = read_json(args.master)
    report = detect_duplicate_candidates(master)
    output = json.dumps(report, ensure_ascii=False, indent=2)

    if args.out:
        path = Path(args.out)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(output + "\n", encoding="utf-8")
        print(f"Reporte escrito: {path}")
    else:
        print(output)
    return 0


if __name__ == "__main__":
    sys.exit(main())
