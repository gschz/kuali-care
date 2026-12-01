"""Fuentes maestras: lectura, validación, reporte y cuerpos de prueba.

Port 1:1 de `scripts/package-corpus.ts` (generador de referencia TS).

Contrato de validación (confianza cero en la entrada), fiel a la versión TS:

- `validate_master`: ids `c<entero>`/`t<entero>` únicos, campos obligatorios,
  referencias `conceptId` existentes y a lo sumo una traducción APPROVED por
  concepto en la lengua.
- `validate_clinical_master`: `phrases` no vacío, variantes únicas (ambiguarían
  el motor) y `target` obligatorio; `label` display opcional (batch B).
- `validate_es_rules_master`: arrays de tokens y pares `[desde, hacia]`.

El reporte (`master_report`) es informativo (§7.2/§13.2): nunca filtra ni
corrige registros en silencio.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

# Categorías controladas del runtime (mapa `category_priority` en
# `dictionary.rs`); es el vocabulario que el motor reconoce y rankea.
KNOWN_CATEGORIES = frozenset(
    {
        "salud",
        "dolor",
        "sintomas",
        "anatomia",
        "emociones",
        "tiempo",
        "alimentos",
        "general",
    }
)

# Metadatos fijos de las traducciones migradas del diccionario embebido.
# Viven en la fuente maestra porque el checksum canónico los cubre
# (`T|…|source|status|createdAt`): deben ser estables entre generaciones.
MIGRATED_TRANSLATION_META = {
    "source": "curated",
    "status": "APPROVED",
    "createdAt": "2026-01-01T00:00:00.000Z",
}


class MasterValidationError(ValueError):
    """La fuente maestra viola el contrato de validación."""


def read_json(file_path: str | Path) -> Any:
    with open(file_path, encoding="utf-8") as fh:
        return json.load(fh)


def write_json(file_path: str | Path, value: Any) -> None:
    """Serializa como el generador TS: `JSON.stringify(value, null, 2) + "\\n"`.

    `ensure_ascii=False` conserva el texto no-ASCII tal cual (_JS lo emite sin
    escapar); esto es lo que hace comparables byte a byte las salidas.
    """
    path = Path(file_path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


def is_null_or_string(value: Any) -> bool:
    return value is None or isinstance(value, str)


def is_non_empty_string(value: Any) -> bool:
    return isinstance(value, str) and value.strip() != ""


def validate_master(master: Any, lang: str) -> None:
    """Valida `data/master/lexicon-<lang>.json` (port de `validateMaster`)."""
    errors: list[str] = []

    if (
        not isinstance(master, dict)
        or not isinstance(master.get("concepts"), list)
        or not isinstance(master.get("translations"), list)
    ):
        errors.append(
            "La fuente maestra debe tener los arrays 'concepts' y 'translations'."
        )
    else:
        concept_ids: set[str] = set()

        for concept in master["concepts"]:
            concept_id = concept.get("id", "")
            if not _matches_id(concept_id, "c"):
                errors.append(
                    f"Concepto id '{concept_id}': debe ser 'c<entero>' "
                    "(el diccionario embebido deriva de él su id)."
                )
            if concept_id in concept_ids:
                errors.append(f"Concepto id duplicado: '{concept_id}'.")
            concept_ids.add(concept_id)
            if not is_non_empty_string(concept.get("spanishText")):
                errors.append(
                    f"Concepto '{concept_id}': spanishText debe ser cadena no vacía."
                )
            if not is_non_empty_string(concept.get("category")):
                errors.append(
                    f"Concepto '{concept_id}': category debe ser cadena no vacía."
                )
            if not is_null_or_string(concept.get("subcategory")) or not is_null_or_string(
                concept.get("description")
            ):
                errors.append(
                    f"Concepto '{concept_id}': subcategory/description deben ser cadena o null."
                )
            if not isinstance(concept.get("criticality"), int):
                errors.append(f"Concepto '{concept_id}': criticality debe ser entero.")

        approved_per_concept: dict[str, int] = {}
        translation_ids: set[str] = set()

        for translation in master["translations"]:
            translation_id = translation.get("id", "")
            if not _matches_id(translation_id, "t"):
                errors.append(
                    f"Traducción id '{translation_id}': debe ser 't<entero>'."
                )
            if translation_id in translation_ids:
                errors.append(f"Traducción id duplicado: '{translation_id}'.")
            translation_ids.add(translation_id)
            if translation.get("conceptId") not in concept_ids:
                errors.append(
                    f"Traducción '{translation_id}': conceptId "
                    f"'{translation.get('conceptId')}' no existe en concepts."
                )
            if translation.get("languageCode") != lang:
                errors.append(
                    f"Traducción '{translation_id}': languageCode "
                    f"'{translation.get('languageCode')}' debe ser '{lang}'."
                )
            if not is_non_empty_string(translation.get("text")):
                errors.append(
                    f"Traducción '{translation_id}': text debe ser cadena no vacía."
                )
            if not is_null_or_string(translation.get("variant")) or not is_null_or_string(
                translation.get("notes")
            ):
                errors.append(
                    f"Traducción '{translation_id}': variant/notes deben ser cadena o null."
                )
            if (
                not is_null_or_string(translation.get("source"))
                or not is_non_empty_string(translation.get("status"))
                or not is_non_empty_string(translation.get("createdAt"))
            ):
                errors.append(
                    f"Traducción '{translation_id}': source debe ser cadena o null; "
                    "status/createdAt deben ser cadena no vacía."
                )
            if translation.get("languageCode") == lang and translation.get("status") == "documented":
                concept_id = translation["conceptId"]
                approved_per_concept[concept_id] = (
                    approved_per_concept.get(concept_id, 0) + 1
                )

        for concept_id, count in approved_per_concept.items():
            if count > 1:
                errors.append(
                    f"Concepto '{concept_id}': tiene {count} traducciones APPROVED en "
                    f"'{lang}' (el embebido requiere a lo sumo una)."
                )

    if errors:
        raise MasterValidationError(
            f"La fuente maestra tiene {len(errors)} problema(s):\n  - "
            + "\n  - ".join(errors)
        )


def _matches_id(value: Any, prefix: str) -> bool:
    return (
        isinstance(value, str)
        and len(value) > 1
        and value.startswith(prefix)
        and value[1:].isdigit()
    )


def validate_clinical_master(master: Any, lang: str) -> None:
    """Valida `data/master/clinical-<lang>.json` (port de `validateClinicalMaster`)."""
    errors: list[str] = []

    if not isinstance(master, dict) or not isinstance(master.get("phrases"), list):
        errors.append("La fuente maestra clínica debe tener el array 'phrases'.")
    else:
        seen_variants: set[str] = set()
        for index, phrase in enumerate(master["phrases"]):
            variants = phrase.get("variants")
            if not isinstance(variants, list) or len(variants) == 0:
                errors.append(f"Frase {index}: 'variants' debe ser un array no vacío.")
                continue
            for variant in variants:
                if not is_non_empty_string(variant):
                    errors.append(
                        f"Frase {index}: cada variante debe ser cadena no vacía."
                    )
                    continue
                if variant in seen_variants:
                    errors.append(
                        f"Frase {index}: variante duplicada '{variant}' "
                        "(ambiguaría el motor)."
                    )
                seen_variants.add(variant)
            if not is_non_empty_string(phrase.get("target")):
                errors.append(f"Frase {index}: 'target' debe ser cadena no vacía.")
            # Batch B: label display opcional; si viene, cadena no vacía.
            label = phrase.get("label")
            if label is not None and not is_non_empty_string(label):
                errors.append(
                    f"Frase {index}: 'label' debe ser cadena no vacía (o ausente/null)."
                )

    if errors:
        raise MasterValidationError(
            f"La fuente maestra clínica de '{lang}' tiene {len(errors)} problema(s):\n  - "
            + "\n  - ".join(errors)
        )


# Validación de la fuente maestra de reglas (es-rules, global D-11)
ES_RULES_ARRAY_KEYS = (
    "stopWords",
    "painTokens",
    "symptomVerbs",
    "emotionVerbs",
    "durationIgnores",
    "frequencyTokens",
)
ES_RULES_PAIR_KEYS = ("synonyms", "verbMap")


def validate_es_rules_master(master: Any) -> None:
    """Valida `data/master/es-rules.json` (port de `validateEsRulesMaster`)."""
    if not isinstance(master, dict) or not isinstance(master.get("rules"), dict):
        raise MasterValidationError(
            "La fuente maestra de reglas debe tener el objeto 'rules'."
        )

    errors: list[str] = []
    rules = master["rules"]

    for key in ES_RULES_ARRAY_KEYS:
        value = rules.get(key)
        if not isinstance(value, list):
            errors.append(f"'rules.{key}' debe ser un array de cadenas.")
            continue
        for token in value:
            if not is_non_empty_string(token):
                errors.append(f"'rules.{key}': cada token debe ser cadena no vacía.")

    for key in ES_RULES_PAIR_KEYS:
        value = rules.get(key)
        if not isinstance(value, list):
            errors.append(f"'rules.{key}' debe ser un array de pares [desde, hacia].")
            continue
        for index, pair in enumerate(value):
            if (
                not isinstance(pair, list)
                or len(pair) != 2
                or not all(is_non_empty_string(item) for item in pair)
            ):
                errors.append(f"'rules.{key}[{index}]': debe ser [cadena, cadena].")

    if errors:
        raise MasterValidationError(
            f"La fuente maestra de reglas tiene {len(errors)} problema(s):\n  - "
            + "\n  - ".join(errors)
        )


# ---------------------------------------------------------------------------
# Reporte de la fuente maestra léxica (Fase 1, espec §7.4)
# ---------------------------------------------------------------------------


def master_report(master: dict[str, Any], lang: str) -> dict[str, Any]:
    """Auditoría informativa: nada se fusiona ni se excluye en silencio (§7.2)."""
    concept_ids: set[str] = set()
    duplicate_concept_ids: set[str] = set()
    for concept in master["concepts"]:
        if concept["id"] in concept_ids:
            duplicate_concept_ids.add(concept["id"])
        concept_ids.add(concept["id"])

    translation_ids: set[str] = set()
    duplicate_translation_ids: set[str] = set()
    dangling_refs: set[str] = set()
    for translation in master["translations"]:
        if translation["id"] in translation_ids:
            duplicate_translation_ids.add(translation["id"])
        translation_ids.add(translation["id"])
        if translation["conceptId"] not in concept_ids:
            dangling_refs.add(translation["conceptId"])

    converted: set[str] = set()
    empty: set[str] = set()
    for translation in master["translations"]:
        if translation["languageCode"] != lang:
            continue
        if translation["status"] == "APPROVED" and translation["text"].strip() != "":
            converted.add(translation["conceptId"])
        else:
            empty.add(translation["conceptId"])

    unknown_categories: set[str] = set()
    for concept in master["concepts"]:
        if concept["category"] not in KNOWN_CATEGORIES:
            unknown_categories.add(concept["category"])

    return {
        "languageCode": lang,
        "conceptsRead": len(master["concepts"]),
        "translationsRead": len(master["translations"]),
        "conceptsConverted": len(converted),
        "conceptsExcluded": len(set(master and [c["id"] for c in master["concepts"]]) - converted),
        "conceptsEmpty": len(empty),
        "duplicateConceptIds": sorted(duplicate_concept_ids),
        "duplicateTranslationIds": sorted(duplicate_translation_ids),
        "danglingConceptRefs": sorted(dangling_refs),
        "unknownCategories": sorted(unknown_categories),
    }


# ---------------------------------------------------------------------------
# Cuerpos de prueba compartidos por `--self-test` y `--fixture`
# ---------------------------------------------------------------------------

# Digests esperados de los cuerpos de prueba; fueron calculados con
# `shasum -a 256` de forma independiente (no con esta implementación).
SAMPLE_CHECKSUM = "sha256:be974b8b70ba0b4626723905d3039eb1e75a1b25cd0a7bc974cbe79be96c4041"
SAMPLE_CLINICAL_CHECKSUM = (
    "sha256:4f60b69f5411ea1c208a4675b2568b34be4e9872775e3c21bf08f3075cc6e673"
)
SAMPLE_ES_RULES_CHECKSUM = (
    "sha256:0326634ba51647f9bdf6bcf9edd04b8536f8a06cf2ec84f4e75a5af24170a075"
)

# Ids namespaced (`kuali-fix-*`, espec §7.3): registros de prueba no reutilizan
# el espacio `c1..c2448` del léxico embebido.
FIXTURE_CREATED_AT = "2026-01-01T00:00:00.000Z"
FIXTURE_SOURCE = "Fixture de prueba del generador de corpus (F-3)"


def sample_master() -> dict:
    return {
        "concepts": [
            {
                "id": "kuali-fix-c1",
                "spanishText": "dolor de cabeza",
                "category": "sintomas",
                "subcategory": None,
                "description": None,
                "criticality": 2,
            },
            {
                "id": "kuali-fix-c2",
                "spanishText": "fiebre",
                "category": "sintomas",
                "subcategory": "general",
                "description": "Temperatura corporal elevada",
                "criticality": 1,
            },
            {
                "id": "kuali-fix-c3",
                "spanishText": "estómago",
                "category": "anatomia",
                "subcategory": None,
                "description": None,
                "criticality": 0,
            },
        ],
        "translations": [
            {
                "id": "kuali-fix-t1",
                "conceptId": "kuali-fix-c1",
                "languageCode": "hch",
                "text": "kuali-fix-dolor-cabeza",
                "variant": None,
                "notes": None,
                "source": "curated",
                "status": "APPROVED",
                "createdAt": FIXTURE_CREATED_AT,
            },
            {
                "id": "kuali-fix-t2",
                "conceptId": "kuali-fix-c2",
                "languageCode": "hch",
                "text": "kuali-fix-fiebre",
                "variant": "kuali-fix-fiebre-alta",
                "notes": "Nota de prueba",
                "source": "curated",
                "status": "APPROVED",
                "createdAt": FIXTURE_CREATED_AT,
            },
            {
                "id": "kuali-fix-t3",
                "conceptId": "kuali-fix-c3",
                "languageCode": "hch",
                "text": "kuali-fix-estomago",
                "variant": None,
                "notes": None,
                "source": "curated",
                "status": "APPROVED",
                "createdAt": FIXTURE_CREATED_AT,
            },
        ],
    }


def sample_clinical() -> dict:
    return {
        "phrases": [
            {
                "variants": ["que te duele", "le duele"],
                "target": "piicucuíne",
                "label": "¿Qué te duele?",
            },
        ],
    }


def sample_es_rules() -> dict:
    return {
        "rules": {
            "stopWords": ["el", "la", "los"],
            "synonyms": [["panza", "estomago"]],
            "verbMap": [["tengo", "tener"]],
            "painTokens": ["dolor", "duele"],
            "symptomVerbs": ["tener", "presentar", "sentir"],
            "emotionVerbs": ["sentir", "estar"],
            "durationIgnores": ["desde", "hace", "cuanto"],
            "frequencyTokens": ["veces", "diario", "cada", "semana"],
        },
    }
