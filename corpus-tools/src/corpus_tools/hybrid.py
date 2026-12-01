"""Traductor estadístico híbrido experimental Wixárika-español.

El motor usa únicamente la biblioteca estándar y produce artefactos derivados:
modelo por frases, léxico estadístico y candidatos clínicos. No modifica los
maestros ni presenta sus salidas como traducciones validadas.
"""

from __future__ import annotations

import argparse
import itertools
import json
import math
import re
import sys
import unicodedata
from collections import Counter, defaultdict
from pathlib import Path

TOKEN_RE = re.compile(r"[^\W_]+(?:[+'’'-][^\W_]+)*[+']?", re.UNICODE)
MAX_PHRASE = 4
NULL = "<NULL>"


def load_jsonl(path: Path) -> list[dict]:
    return [
        json.loads(line)
        for line in path.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]


def tokenize(text: str, *, morphological: bool = False) -> list[str]:
    text = unicodedata.normalize("NFC", text).casefold()
    tokens = TOKEN_RE.findall(text)
    if not morphological:
        return tokens
    result: list[str] = []
    for token in tokens:
        parts = [part for part in token.split("-") if part]
        result.extend(parts or [token])
    return result


def _translation_text(value: str) -> list[str]:
    return [token for item in re.split(r"[,;]", value) for token in tokenize(item)]


def load_seed_lexicon(path: Path) -> list[tuple[list[str], list[str], dict]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    concepts = {row["id"]: row for row in data["concepts"]}
    pairs = []
    for row in data["translations"]:
        concept = concepts.get(row["conceptId"])
        if not concept:
            continue
        spanish = _translation_text(concept["spanishText"])
        wix = tokenize(row["text"])
        if spanish and wix:
            pairs.append(
                (spanish, wix, {"translationId": row["id"], "conceptId": row["conceptId"]})
            )
    return pairs


def _pair_records(records: list[dict], *, morphological: bool) -> list[tuple[list[str], list[str], str]]:
    pairs = []
    for record in records:
        wix = record.get("wixarika")
        spanish = record.get("spanish")
        if not isinstance(wix, str) or not isinstance(spanish, str):
            continue
        source = tokenize(spanish, morphological=False)
        target = tokenize(wix, morphological=morphological)
        if source and target:
            pairs.append((source, target, record["id"]))
    return pairs


def _train_lexical(
    pairs: list[tuple[list[str], list[str], str]],
    seed_pairs: list[tuple[list[str], list[str], dict]],
    *,
    iterations: int = 5,
) -> dict[str, dict[str, float]]:
    """Entrena p(target|source) con EM IBM-1 y pares semilla ponderados."""
    data: list[tuple[list[str], list[str], float]] = [
        (source, target, 1.0) for source, target, _ in pairs
    ]
    data.extend((source, target, 2.0) for source, target, _ in seed_pairs)
    vocabulary: dict[str, set[str]] = defaultdict(set)
    for source, target, _ in data:
        for source_word in source + [NULL]:
            vocabulary[source_word].update(target)
    probabilities: dict[str, dict[str, float]] = {
        source: {target: 1 / len(targets) for target in targets}
        for source, targets in vocabulary.items()
    }
    for _ in range(iterations):
        counts: dict[str, Counter[str]] = defaultdict(Counter)
        totals: Counter[str] = Counter()
        for source, target, weight in data:
            source_words = source + [NULL]
            for target_word in target:
                denominator = sum(probabilities[word].get(target_word, 0.0) for word in source_words)
                if denominator <= 0:
                    continue
                for source_word in source_words:
                    contribution = weight * probabilities[source_word].get(target_word, 0.0) / denominator
                    counts[source_word][target_word] += contribution
                    totals[source_word] += contribution
        for source_word, target_counts in counts.items():
            probabilities[source_word] = {
                target: value / totals[source_word]
                for target, value in target_counts.items()
                if value > 0
            }
    return probabilities


def _align(
    source: list[str], target: list[str], probabilities: dict[str, dict[str, float]]
) -> list[tuple[int, int]]:
    links = []
    for target_index, target_word in enumerate(target):
        candidates = [
            (source_index, probabilities.get(source_word, {}).get(target_word, 0.0))
            for source_index, source_word in enumerate(source)
        ]
        if not candidates:
            continue
        source_index, score = max(candidates, key=lambda item: item[1])
        if score > 0:
            links.append((source_index, target_index))
    return links


def _extract_phrases(
    pairs: list[tuple[list[str], list[str], str]],
    probabilities: dict[str, dict[str, float]],
) -> Counter[tuple[tuple[str, ...], tuple[str, ...]]]:
    phrase_counts: Counter[tuple[tuple[str, ...], tuple[str, ...]]] = Counter()
    for source, target, _ in pairs:
        links = _align(source, target, probabilities)
        links_by_source: dict[int, list[int]] = defaultdict(list)
        for source_index, target_index in links:
            links_by_source[source_index].append(target_index)
        for start in range(len(source)):
            for end in range(start, min(len(source), start + MAX_PHRASE)):
                target_indexes = [
                    index
                    for source_index in range(start, end + 1)
                    for index in links_by_source.get(source_index, [])
                ]
                if not target_indexes:
                    continue
                target_start, target_end = min(target_indexes), max(target_indexes)
                consistent = all(
                    start <= source_index <= end
                    for source_index, target_index in links
                    if target_start <= target_index <= target_end
                )
                if consistent:
                    phrase_counts[
                        (tuple(source[start : end + 1]), tuple(target[target_start : target_end + 1]))
                    ] += 1
    return phrase_counts


def _language_model(records: list[tuple[list[str], list[str], str]]) -> dict[str, dict]:
    unigram = Counter()
    bigram = Counter()
    for _, target, _ in records:
        sequence = ["<BOS>"] + target + ["<EOS>"]
        unigram.update(sequence)
        bigram.update(itertools.pairwise(sequence))
    return {"unigram": dict(unigram), "bigram": {f"{a}\t{b}": count for (a, b), count in bigram.items()}}


def _top_table(
    probabilities: dict[str, dict[str, float]], limit: int = 12
) -> dict[str, list[dict]]:
    return {
        source: [
            {"target": target, "probability": round(probability, 8)}
            for target, probability in sorted(values.items(), key=lambda item: -item[1])[:limit]
        ]
        for source, values in probabilities.items()
        if source != NULL
    }


def train_variant(
    records: list[dict],
    seed_pairs: list[tuple[list[str], list[str], dict]],
    *,
    name: str,
    morphological: bool,
) -> dict:
    pairs = _pair_records(records, morphological=morphological)
    probabilities = _train_lexical(pairs, seed_pairs)
    phrase_counts = _extract_phrases(pairs, probabilities)
    source_totals: Counter[tuple[str, ...]] = Counter()
    for (source, _), count in phrase_counts.items():
        source_totals[source] += count
    phrase_table = [
        {
            "source": list(source),
            "target": list(target),
            "count": count,
            "probability": round(count / source_totals[source], 8),
        }
        for (source, target), count in phrase_counts.most_common()
    ]
    return {
        "name": name,
        "morphological": morphological,
        "recordCount": len(pairs),
        "tokenCounts": {
            "source": sum(len(source) for source, _, _ in pairs),
            "target": sum(len(target) for _, target, _ in pairs),
        },
        "lexicalTable": _top_table(probabilities),
        "phraseTable": phrase_table,
        "languageModel": _language_model(pairs),
        "limitations": [
            "Entrenado con pares extraídos sin revisión nativa.",
            "La alineación es estadística y no demuestra equivalencia lingüística.",
            "La variante morfológica separa únicamente guiones explícitos.",
        ],
    }


def _phrase_index(model: dict) -> dict[tuple[str, ...], list[dict]]:
    index: dict[tuple[str, ...], list[dict]] = defaultdict(list)
    for phrase in model["phraseTable"]:
        index[tuple(phrase["source"])].append(phrase)
    return index


def load_automatic_lexicon(path: Path) -> dict[str, list[dict]]:
    data = json.loads(path.read_text(encoding="utf-8"))
    concepts = {item["id"]: item for item in data.get("concepts", [])}
    index: dict[str, list[dict]] = defaultdict(list)
    for row in data.get("translations", []):
        if row.get("candidateState") != "CANDIDATE":
            continue
        concept = concepts.get(row.get("conceptId"))
        if not concept:
            continue
        source = str(concept.get("spanishText", "")).casefold().strip()
        target = str(row.get("text", "")).strip()
        if source and target:
            index[source].append(
                {
                    "target": target,
                    "probability": float(row.get("confidence", 0.0)),
                    "source": row.get("source"),
                    "evidence": [row.get("id"), row.get("conceptId")],
                }
            )
    return index


def _augment_lexical_table(model: dict, automatic_lexicon: dict[str, list[dict]]) -> dict:
    augmented = dict(model)
    lexical = {key: list(value) for key, value in model.get("lexicalTable", {}).items()}
    for source, options in automatic_lexicon.items():
        token = source.split()
        if len(token) != 1:
            continue
        target_options = lexical.setdefault(token[0], [])
        known = {item.get("target") for item in target_options}
        for option in options:
            if option["target"] not in known:
                target_options.append(option)
    augmented["lexicalTable"] = lexical
    return augmented


def translate(text: str, model: dict, *, max_tokens: int = 40) -> dict:
    source = tokenize(text, morphological=model.get("morphological", False))
    index = _phrase_index(model)
    lexical = model["lexicalTable"]
    states: dict[int, tuple[float, list[str], list[dict]]] = {0: (0.0, [], [])}
    for position in range(len(source)):
        if position not in states:
            continue
        score, output, evidence = states[position]
        options = []
        for end in range(position + 1, min(len(source), position + MAX_PHRASE) + 1):
            options.extend((end, phrase) for phrase in index.get(tuple(source[position:end]), []))
        if not options:
            # Sin evidencia léxica: probabilidad honesta de 0; el filtro de demo descarta estos segmentos.
            options = [
                (
                    position + 1,
                    {
                        "source": [source[position]],
                        "target": [item["target"] for item in lexical.get(source[position], [])[:1]],
                        "probability": lexical.get(source[position], [{}])[0].get("probability", 0.0),
                        "matched": bool(lexical.get(source[position])),
                    },
                )
            ]
        for end, phrase in options:
            target = phrase.get("target", [])
            if not target:
                target = [source[position]]
            phrase_score = math.log(max(float(phrase.get("probability", 0.01)), 1e-8))
            candidate = (score + phrase_score, output + target, evidence + [phrase])
            previous = states.get(end)
            if previous is None or candidate[0] > previous[0]:
                states[end] = candidate
    if not source:
        return {"input": text, "output": "", "score": 0.0, "evidence": [], "status": "empty"}
    score, output, evidence = states.get(len(source), (float("-inf"), source, []))
    return {
        "input": text,
        "output": " ".join(output[:max_tokens]),
        "score": round(score, 8),
        "evidence": evidence,
        "status": "automatic_candidate",
        "uncertainties": [
            "Salida generada estadísticamente sin revisión nativa.",
            "Puede contener palabras desconocidas o alineamientos espurios.",
        ],
    }


def compose_demo_phrases(
    phrases_path: Path,
    model: dict,
    *,
    automatic_lexicon_path: Path | None = None,
) -> dict:
    phrases = json.loads(phrases_path.read_text(encoding="utf-8"))
    if not isinstance(phrases, list) or not all(isinstance(item, str) for item in phrases):
        raise ValueError("El archivo de frases demo debe ser un arreglo JSON de cadenas.")
    if automatic_lexicon_path:
        model = _augment_lexical_table(model, load_automatic_lexicon(automatic_lexicon_path))
    generated = []
    kept = 0
    filtered_out = 0
    for phrase in phrases:
        result = translate(phrase, model)
        source_tokens = tokenize(phrase)
        covered = set()
        segments = []
        for evidence in result["evidence"]:
            source = evidence.get("source", [])
            if evidence.get("matched", True):
                covered.update(source)
            segments.append(
                {
                    "spanish": " ".join(source),
                    "wixarika": " ".join(evidence.get("target", [])),
                    "count": evidence.get("count"),
                    "probability": evidence.get("probability"),
                    "source": evidence.get("source"),
                    "matched": evidence.get("matched", True),
                }
            )
        missing = [token for token in source_tokens if token not in covered]
        ambiguous = sorted(
            {
                token
                for token in source_tokens
                if len(model.get("lexicalTable", {}).get(token, [])) > 1
            }
        )
        coverage = round((len(source_tokens) - len(missing)) / len(source_tokens), 4) if source_tokens else 0
        # Criterio de conservación: se descarta la composición si algún
        # segmento carece de evidencia (probabilidad cero y sin matched).
        if any((segment["probability"] or 0.0) == 0.0 and not segment["matched"] for segment in segments):
            filtered_out += 1
            continue
        kept += 1
        generated.append(
            {
                "id": f"demo-auto-{kept:03d}",
                "variants": [phrase],
                "target": result["output"],
                "status": "Composición experimental; pendiente de revisión lingüística",
                "validated": False,
                "coverage": coverage,
                "missing": missing,
                "ambiguous": ambiguous,
                "segments": segments,
                "model": model.get("name", "word"),
                "evidenceStatus": "automatic_candidate",
                "uncertainties": result["uncertainties"],
            }
        )
    return {
        "kind": "clinical-demo",
        "formatVersion": 3,
        "demoOnly": True,
        "generatedBy": "kuali-care-hybrid-v1",
        "source": phrases_path.as_posix(),
        "automaticLexicon": automatic_lexicon_path.as_posix() if automatic_lexicon_path else None,
        "status": "Composición experimental; pendiente de revisión lingüística",
        "validated": False,
        "phrases": generated,
        "filteredOut": filtered_out,
        "limitations": [
            "Las salidas son candidatos estadísticos y no traducciones validadas.",
            "La cobertura mide tokens recuperados, no exactitud ni gramaticalidad.",
            "No deben usarse para atender pacientes ni como instrucciones clínicas.",
        ],
    }


def _automatic_lexicon(
    master_path: Path, model: dict, *, model_name: str
) -> dict:
    master = json.loads(master_path.read_text(encoding="utf-8"))
    concepts = list(master["concepts"])
    translations = list(master["translations"])
    existing = {(row["text"].casefold(), row["conceptId"]) for row in translations}
    concept_by_spanish = {
        str(row["spanishText"]).casefold(): row["id"] for row in concepts
    }
    next_concept = len(concepts) + 1
    next_translation = len(translations) + 1
    generated = []
    for source, options in model["lexicalTable"].items():
        if source.startswith("<") or len(source) < 2:
            continue
        for option in options[:3]:
            target = option["target"]
            concept_id = concept_by_spanish.get(source)
            if concept_id is None:
                concept_id = f"auto-c{next_concept}"
                next_concept += 1
                concepts.append(
                    {
                        "id": concept_id,
                        "spanishText": source,
                        "category": "automatic_candidate",
                        "subcategory": None,
                        "description": None,
                        "criticality": 0,
                    }
                )
                concept_by_spanish[source] = concept_id
            if (target.casefold(), concept_id) in existing:
                continue
            generated.append(
                {
                    "id": f"auto-t{next_translation}",
                    "conceptId": concept_id,
                    "languageCode": "hch",
                    "text": target,
                    "variant": None,
                    "notes": "Candidato generado por alineamiento estadístico; no validado.",
                    "source": f"model:{model_name}",
                    "status": "tentative",
                    "createdAt": None,
                    "confidence": option["probability"],
                    "candidateState": "CANDIDATE",
                }
            )
            next_translation += 1
    translations.extend(generated)
    return {
        "formatVersion": 1,
        "generatedBy": "kuali-care-hybrid-v1",
        "sourceMaster": master_path.as_posix(),
        "model": model_name,
        "status": "automatic_candidates",
        "concepts": concepts,
        "translations": translations,
        "generatedCount": len(generated),
        "limitations": ["No reemplaza data/master/lexicon-hch.json."],
    }


def _automatic_clinical(master_path: Path, model: dict, *, model_name: str) -> dict:
    clinical = json.loads(master_path.read_text(encoding="utf-8"))
    phrases = []
    for phrase in clinical["phrases"]:
        copy = dict(phrase)
        copy["candidateState"] = "EXISTING_DOCUMENTED"
        phrases.append(copy)
    seen = {(variant.casefold(), phrase["target"].casefold()) for phrase in phrases for variant in phrase["variants"]}
    for phrase in clinical["phrases"]:
        for variant in phrase["variants"]:
            generated = translate(variant, model)
            output = generated["output"]
            if not output or (variant.casefold(), output.casefold()) in seen:
                continue
            phrases.append(
                {
                    "variants": [variant],
                    "target": output,
                    "label": f"Candidato automático para: {variant}",
                    "candidateState": "CANDIDATE",
                    "source": f"model:{model_name}",
                    "evidence": generated["evidence"],
                    "uncertainties": generated["uncertainties"],
                }
            )
            seen.add((variant.casefold(), output.casefold()))
    return {
        "formatVersion": 1,
        "generatedBy": "kuali-care-hybrid-v1",
        "sourceMaster": master_path.as_posix(),
        "model": model_name,
        "status": "automatic_candidates",
        "phrases": phrases,
        "generatedCount": len(phrases) - len(clinical["phrases"]),
        "limitations": ["No reemplaza data/master/clinical-hch.json."],
    }


def train_and_generate(
    *,
    train_path: Path,
    dev_path: Path,
    lexicon_path: Path,
    clinical_path: Path,
    output_dir: Path,
) -> dict:
    train_records = load_jsonl(train_path)
    dev_records = load_jsonl(dev_path)
    all_records = train_records + dev_records
    seed = load_seed_lexicon(lexicon_path)
    variants = [
        train_variant(all_records, seed, name="word", morphological=False),
        train_variant(all_records, seed, name="morpheme-conservative", morphological=True),
    ]
    model = {
        "formatVersion": 1,
        "generatedBy": "kuali-care-hybrid-v1",
        "training": {
            "train": train_path.as_posix(),
            "dev": dev_path.as_posix(),
            "records": len(all_records),
            "seedLexiconPairs": len(seed),
            "sourceStatus": "extracted_without_native_review",
        },
        "variants": variants,
        "defaultVariant": "word",
        "limitations": [
            "Modelo experimental; no es un traductor clínico validado.",
            "El split dev se usa para ampliar el material de entrenamiento diagnóstico.",
        ],
    }
    output_dir.mkdir(parents=True, exist_ok=True)
    (output_dir / "hybrid-model-v1.json").write_text(
        json.dumps(model, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8"
    )
    default = variants[0]
    lexicon = _automatic_lexicon(lexicon_path, default, model_name="word")
    (output_dir / "lexicon-hch-auto-v1.json").write_text(
        json.dumps(lexicon, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8"
    )
    clinical = _automatic_clinical(clinical_path, default, model_name="word")
    (output_dir / "clinical-hch-auto-v1.json").write_text(
        json.dumps(clinical, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8"
    )
    return {
        "model": model,
        "generated": {
            "lexicon": lexicon["generatedCount"],
            "clinical": clinical["generatedCount"],
        },
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Entrena el traductor híbrido experimental.")
    parser.add_argument("--train", type=Path, required=True)
    parser.add_argument("--dev", type=Path, required=True)
    parser.add_argument("--lexicon", type=Path, required=True)
    parser.add_argument("--clinical", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--translate", type=str)
    parser.add_argument("--model", type=Path)
    parser.add_argument("--variant", choices=("word", "morpheme-conservative"), default="word")
    args = parser.parse_args(argv)
    model_path = args.model or args.output_dir / "hybrid-model-v1.json"
    if args.translate and model_path.exists():
        result = {"model": json.loads(model_path.read_text(encoding="utf-8"))}
    else:
        result = train_and_generate(
            train_path=args.train,
            dev_path=args.dev,
            lexicon_path=args.lexicon,
            clinical_path=args.clinical,
            output_dir=args.output_dir,
        )
    if args.translate:
        selected = next(v for v in result["model"]["variants"] if v["name"] == args.variant)
        print(json.dumps(translate(args.translate, selected), ensure_ascii=False, indent=2))
    else:
        print(json.dumps(result["generated"], ensure_ascii=False, indent=2))
    return 0


def translate_main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Ejecuta inferencia del traductor híbrido.")
    parser.add_argument("--model", type=Path, required=True)
    parser.add_argument("--text", required=True)
    parser.add_argument("--variant", choices=("word", "morpheme-conservative"), default="word")
    args = parser.parse_args(argv)
    model = json.loads(args.model.read_text(encoding="utf-8"))
    selected = next(variant for variant in model["variants"] if variant["name"] == args.variant)
    print(json.dumps(translate(args.text, selected), ensure_ascii=False, indent=2))
    return 0


def demo_main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Genera composiciones experimentales para la demo.")
    parser.add_argument("--model", type=Path, required=True)
    parser.add_argument("--phrases", type=Path, required=True)
    parser.add_argument("--automatic-lexicon", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args(argv)
    model = json.loads(args.model.read_text(encoding="utf-8"))
    selected = next(variant for variant in model["variants"] if variant["name"] == "word")
    result = compose_demo_phrases(
        args.phrases,
        selected,
        automatic_lexicon_path=args.automatic_lexicon,
    )
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(
        json.dumps(result, ensure_ascii=False, separators=(",", ":")) + "\n",
        encoding="utf-8",
    )
    print(json.dumps({"phrases": len(result["phrases"]), "output": args.output.as_posix()}))
    return 0


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "demo":
        raise SystemExit(demo_main(sys.argv[2:]))
    raise SystemExit(main())
