"""Migración de fuentes legadas al modelo maestro (§7 del plan ODD).

Opera sobre fuentes legadas **futuras** (la migración del diccionario embebido
original ya consumó `data/master/`). Formato de entrada (diccionario legado):

    { "id": 1, "concept": "estoy sentado",
      "translations": { "es": "estoy sentado", "wix": "nepúca" },
      "categoria": "general", "notas": "" }

Mapeo (guía v1.1 §7):

- `id` numérico → `concepts[].id` = `lex-legacy-%06d` (estable, no dependiente
  del orden); la traducción → `tr-legacy-%06d-<lang>`.
- `concept` → `spanishText`; si `translations.es` difiere, se REPORTA el
  conflicto y prevalece `concept` (§7.2.2 — nunca elección silenciosa).
- `translations.wix` → registro de traducción con `languageCode: "hch"`
  (alias legado `wix`, §8.1); si falta, el registro se excluye del paquete
  bilingüe y se reporta (§7.2.3).
- `categoria` → `category`; `notas` → `notes` de la traducción (o null si
  vacía, §7.2.6).
- Estado `DOCUMENTED` (§10): el origen es una fuente bilingüe documentada, no
  una validación (§7.2.9).
- `variant: null` (§7.2.8); NFC en el texto almacenado, original intacto (§8.5).

Reporte (§7.2.10): leído/convertido/excluido, conflictos `concept ≠
translations.es`, textos vacíos, categorías no reconocidas.

Uso:
  uv run kuali-corpus-migrate <legacy.json> --out <master.json>
      [--report <ruta.json>]   # default: imprime el reporte
"""

from __future__ import annotations

import argparse
import json
import sys
import unicodedata
from pathlib import Path
from typing import Any

from corpus_tools.masters import (
    KNOWN_CATEGORIES,
    MIGRATED_TRANSLATION_META,
    read_json,
)

# Alias legado → canónico (§8.1). Solo lectura: `wix` entra, `hch` sale.
LEGACY_LANGUAGE_ALIASES = {"wix": "hch"}
SPANISH_CODE = "es"


def nfc(value: str) -> str:
    """NFC para almacenamiento (§8.5): equivalencias canónicas, nada más."""
    return unicodedata.normalize("NFC", value)


def migrate_legacy(legacy: list[dict]) -> tuple[dict, dict]:
    """Convierte registros legados a {concepts, translations}; devuelve cuerpo + reporte."""
    concepts: list[dict] = []
    translations: list[dict] = []
    conflicts: list[dict] = []
    missing_translation: list[dict] = []
    empty_texts: list[dict] = []
    unknown_categories: set[str] = set()
    converted = 0

    for index, entry in enumerate(legacy):
        legacy_id = entry.get("id", index + 1)
        concept_text = entry.get("concept", "")
        translations_map = entry.get("translations", {}) or {}
        spanish = translations_map.get(SPANISH_CODE, "")
        category = entry.get("categoria", "general")
        notes = entry.get("notas") or None

        if not isinstance(category, str) or not category.strip():
            category = "general"
        elif category.lower() not in KNOWN_CATEGORIES:
            unknown_categories.add(category)

        if not concept_text.strip() and not spanish.strip():
            empty_texts.append({"legacyId": legacy_id})
            continue

        if spanish.strip() and nfc(spanish) != nfc(concept_text):
            # §7.2.2: no elegir en silencio; prevalece `concept` y se reporta.
            conflicts.append(
                {
                    "legacyId": legacy_id,
                    "concept": concept_text,
                    "translationsEs": spanish,
                    "resolution": "spanishText = concept (reportado, §7.2.2)",
                }
            )

        concept_id = f"lex-legacy-{index + 1:06d}"
        concepts.append(
            {
                "id": concept_id,
                "spanishText": nfc(concept_text),
                "category": category.lower(),
                "subcategory": None,
                "description": None,
                "criticality": 0,
            }
        )

        # Traducciones por lengua legada (excluye `es`, que vive en spanishText).
        target_codes = [code for code in translations_map if code != SPANISH_CODE]
        if not target_codes:
            missing_translation.append({"legacyId": legacy_id, "concept": concept_text})
            continue

        for code in target_codes:
            text = translations_map[code]
            if not isinstance(text, str) or not text.strip():
                missing_translation.append(
                    {"legacyId": legacy_id, "concept": concept_text, "languageCode": code}
                )
                continue
            canonical_code = LEGACY_LANGUAGE_ALIASES.get(code, code)
            translations.append(
                {
                    "id": f"tr-legacy-{index + 1:06d}-{canonical_code}",
                    "conceptId": concept_id,
                    "languageCode": canonical_code,
                    "text": nfc(text),
                    "variant": None,
                    "notes": nfc(notes) if notes else None,
                    "source": MIGRATED_TRANSLATION_META["source"],
                    "status": "DOCUMENTED",
                    "createdAt": MIGRATED_TRANSLATION_META["createdAt"],
                }
            )
        converted += 1

    report = {
        "leido": len(legacy),
        "convertido": converted,
        "excluidoSinTraduccion": len(missing_translation),
        "textosVacios": len(empty_texts),
        "conflictosConceptVsEs": conflicts,
        "sinTraduccionObjetivo": missing_translation,
        "categoriasNoReconocidas": sorted(unknown_categories),
        "languageAliases": dict(LEGACY_LANGUAGE_ALIASES),
        "status": "DOCUMENTED (§10; no VERIFIED sin validación real)",
    }
    return {"concepts": concepts, "translations": translations}, report


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="kuali-corpus-migrate",
        description="Migra una fuente legada al formato maestro (§7; reporte de conflictos).",
    )
    parser.add_argument("legacy", help="JSON legado (array de registros DictionaryEntry)")
    parser.add_argument("--out", required=True, help="ruta .json del cuerpo maestro resultante")
    parser.add_argument("--report", help="ruta .json del reporte (default: imprimir)")
    args = parser.parse_args(argv)

    legacy = read_json(args.legacy)
    if not isinstance(legacy, list):
        print("ERROR: la fuente legada debe ser un array de registros.")
        return 1

    body, report = migrate_legacy(legacy)
    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(
        json.dumps(body, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Master escrito: {out_path} (concepts: {len(body['concepts'])}).")

    output = json.dumps(report, ensure_ascii=False, indent=2)
    if args.report:
        report_path = Path(args.report)
        report_path.parent.mkdir(parents=True, exist_ok=True)
        report_path.write_text(output + "\n", encoding="utf-8")
        print(f"Reporte escrito: {report_path}")
    else:
        print(output)
    return 0


if __name__ == "__main__":
    sys.exit(main())
