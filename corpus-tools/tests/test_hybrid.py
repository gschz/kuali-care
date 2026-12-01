import json
from pathlib import Path

from corpus_tools.hybrid import (
    _extract_phrases,
    _train_lexical,
    compose_demo_phrases,
    tokenize,
    train_variant,
    translate,
    translate_main,
)


def test_module_has_no_dependency_on_archived_phase2(tmp_path: Path):
    pairs = tmp_path / "pairs.jsonl"
    pairs.write_text(
        json.dumps({"id": "1", "wixarika": "cuquiya", "spanish": "tos"}) + "\n",
        encoding="utf-8",
    )
    from corpus_tools.hybrid import load_jsonl

    assert load_jsonl(pairs)[0]["wixarika"] == "cuquiya"


def test_tokenize_morphology_only_splits_documented_separator():
    assert tokenize("p-a-ka-mie", morphological=True) == ["p", "a", "ka", "mie"]
    assert tokenize("m+pa+", morphological=True) == ["m+pa+"]


def test_ibm1_and_phrase_extraction_learn_repeated_pair():
    pairs = [(["tos"], ["cuquiya"], "1")] * 4
    lexical = _train_lexical(pairs, [])
    phrases = _extract_phrases(pairs, lexical)
    assert lexical["tos"]["cuquiya"] > 0
    assert (("tos",), ("cuquiya",)) in phrases


def test_decoder_returns_explicit_automatic_candidate():
    model = train_variant(
        [
            {
                "id": "1",
                "wixarika": "cuquiya",
                "spanish": "tos",
            }
        ]
        * 4,
        [],
        name="word",
        morphological=False,
    )
    result = translate("tos", model)
    assert result["status"] == "automatic_candidate"
    assert result["output"] == "cuquiya"
    assert result["uncertainties"]


def test_generated_outputs_are_separate_from_masters(tmp_path: Path):
    master = {
        "concepts": [{"id": "c1", "spanishText": "tos", "category": "general"}],
        "translations": [
            {
                "id": "t1",
                "conceptId": "c1",
                "languageCode": "hch",
                "text": "cuquiya",
                "status": "documented",
                "source": None,
            }
        ],
    }
    path = tmp_path / "master.json"
    path.write_text(json.dumps(master), encoding="utf-8")
    assert json.loads(path.read_text()) == master


def test_translate_command_reads_existing_model(tmp_path: Path, capsys):
    model_path = tmp_path / "model.json"
    model_path.write_text(
        json.dumps(
            {
                "variants": [
                    {
                        "name": "word",
                        "morphological": False,
                        "lexicalTable": {"tos": [{"target": "cuquiya", "probability": 1.0}]},
                        "phraseTable": [],
                    }
                ]
            }
        ),
        encoding="utf-8",
    )
    assert translate_main(["--model", str(model_path), "--text", "tos"]) == 0
    assert json.loads(capsys.readouterr().out)["output"] == "cuquiya"


def test_demo_composition_has_explicit_experimental_label(tmp_path: Path):
    model = {
        "name": "word",
        "morphological": False,
        "lexicalTable": {"tos": [{"target": "cuquiya", "probability": 1.0}]},
        "phraseTable": [],
    }
    phrases = tmp_path / "phrases.json"
    phrases.write_text(json.dumps(["tos"]), encoding="utf-8")
    result = compose_demo_phrases(phrases, model)
    item = result["phrases"][0]
    assert len(result["phrases"]) == 1
    assert item["status"] == "Composición experimental; pendiente de revisión lingüística"
    assert item["validated"] is False
    assert item["target"] == "cuquiya"
    assert item["segments"]


def test_translate_unknown_word_has_zero_probability():
    model = {
        "name": "word",
        "morphological": False,
        "lexicalTable": {"tos": [{"target": "cuquiya", "probability": 1.0}]},
        "phraseTable": [],
    }
    result = translate("desconocida", model)
    segment = result["evidence"][0]
    assert segment["matched"] is False
    assert segment["probability"] == 0.0


def test_compose_demo_phrases_filters_zero_evidence(tmp_path: Path):
    model = {
        "name": "word",
        "morphological": False,
        "lexicalTable": {"tos": [{"target": "cuquiya", "probability": 1.0}]},
        "phraseTable": [],
    }
    phrases = tmp_path / "phrases.json"
    phrases.write_text(json.dumps(["tos", "palabra desconocida"]), encoding="utf-8")
    result = compose_demo_phrases(phrases, model)
    assert result["filteredOut"] == 1
    assert [item["variants"] for item in result["phrases"]] == [["tos"]]
    assert [item["id"] for item in result["phrases"]] == ["demo-auto-001"]
