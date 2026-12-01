"""Paridad byte a byte del generador Python contra la salida TS real.

Los paquetes de `data/packages/` fueron escritos por `JSON.stringify(v, null, 2)
+ "\\n"` (TS). Si el port Python reproduce (a) el orden de claves de la
cabecera, (b) el cuerpo tal cual y (c) el serializador, regenerar cada paquete
desde su propio cuerpo con los mismos parámetros de cabecera debe producir
bytes idénticos. Esto valida el generador independiente de drift de la fuente
maestra (el checksum del cuerpo ya se verifica en `test_checksum_parity.py`).
"""

import json
from pathlib import Path

import pytest

from corpus_tools.generate import (
    build_clinical,
    build_es_rules,
    build_lexicon,
    write_fixture,
)
from corpus_tools.masters import (
    SAMPLE_CHECKSUM,
    SAMPLE_CLINICAL_CHECKSUM,
    SAMPLE_ES_RULES_CHECKSUM,
    sample_clinical,
    sample_es_rules,
    sample_master,
)

REPO_ROOT = Path(__file__).resolve().parents[2]
PACKAGES_DIR = REPO_ROOT / "data" / "packages"
RESOURCES_DIR = REPO_ROOT / "src-tauri" / "resources"
MASTER_DIR = REPO_ROOT / "data" / "master"
FIXTURE = REPO_ROOT / "src-tauri" / "tests" / "fixtures" / "sample_lexicon_package.json"

ALL_PACKAGES = sorted(PACKAGES_DIR.glob("*.json"))


def serialize(value) -> bytes:
    """Serialización idéntica a `JSON.stringify(v, null, 2) + '\\n'` (TS)."""
    return (json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode("utf-8")


@pytest.mark.parametrize("path", ALL_PACKAGES, ids=lambda path: path.name)
def test_regenerated_package_is_byte_identical(path):
    """Reempaquetar el cuerpo de un paquete TS real reproduce sus bytes exactos."""
    package = json.loads(path.read_text(encoding="utf-8"))
    header = package["header"]
    lang = header.get("languageCode", "")
    lang_name = header.get("languageName", "")
    sources = list(header["sources"])
    created_at = header["createdAt"]
    version = header["packageVersion"]

    if header["kind"] == "lexicon":
        body = {"concepts": package["concepts"], "translations": package["translations"]}
        rebuilt = build_lexicon(body, lang, lang_name, version, sources, created_at)
    elif header["kind"] == "clinical":
        body = {"phrases": package["phrases"]}
        rebuilt = build_clinical(body, lang, lang_name, version, sources, created_at)
    else:
        body = {"rules": package["rules"]}
        rebuilt = build_es_rules(body, version, sources, created_at)

    assert serialize(rebuilt) == path.read_bytes(), (
        f"{path.name}: la regeneración Python no es byte-idéntica a la salida TS."
    )


def test_embedded_resources_byte_identical():
    """Los recursos embebidos (solo cuerpo) se regeneran byte-idénticos desde master."""
    # La referencia es el paquete MÁS RECIENTE de cada kind: el corpus crece con
    # cada curación y el recurso embebido siempre refleja la última versión.
    cases = [
        ("hch", "lexicon-hch.json", ("lexicon", "kuali-lexicon-hch")),
        ("hch", "clinical-hch.json", ("clinical", "kuali-clinical-hch")),
        (None, "es-rules.json", ("es-rules", "kuali-es-rules")),
    ]
    for lang, resource_name, (kind, package_prefix) in cases:
        # Orden por semver (el glob alfabético pondría v1.10 antes que v1.2).
        candidates = sorted(
            PACKAGES_DIR.glob(f"{package_prefix}-v*.json"),
            key=lambda path: tuple(int(part) for part in path.stem.rsplit("-v", 1)[-1].split(".")),
        )
        assert candidates, f"sin paquetes para {package_prefix}"
        package_path = candidates[-1]
        package = json.loads(package_path.read_text(encoding="utf-8"))
        if kind == "lexicon":
            body = {"concepts": package["concepts"], "translations": package["translations"]}
        elif kind == "clinical":
            body = {"phrases": package["phrases"]}
        else:
            body = {"rules": package["rules"]}

        assert serialize(body) == (RESOURCES_DIR / resource_name).read_bytes(), (
            f"{resource_name}: el recurso embebido no coincide con el cuerpo del paquete."
        )


def test_self_test_checksums():
    """Los digests conocidos (calculados con shasum -a 256) se reproducen en Python."""
    from corpus_tools.canonical import (
        checksum_of_records,
        clinical_records,
        es_rules_records,
        lexicon_records,
    )

    assert (
        checksum_of_records(
            lexicon_records(sample_master()["concepts"], sample_master()["translations"])
        )
        == SAMPLE_CHECKSUM
    )
    assert checksum_of_records(clinical_records(sample_clinical()["phrases"])) == (
        SAMPLE_CLINICAL_CHECKSUM
    )
    assert checksum_of_records(es_rules_records(sample_es_rules()["rules"])) == (
        SAMPLE_ES_RULES_CHECKSUM
    )


def test_fixture_is_byte_reproducible(tmp_path):
    """`--fixture` regenera el fixture byte-idéntico (createdAt fijo en Git)."""
    out = tmp_path / "sample_lexicon_package.json"
    write_fixture(out)
    assert out.read_bytes() == FIXTURE.read_bytes()


def test_embedded_resource_matches_master(tmp_path):
    """El recurso embebido de hch es el cuerpo de `data/master/lexicon-hch.json`."""
    master = json.loads((MASTER_DIR / "lexicon-hch.json").read_text(encoding="utf-8"))
    embedded = json.loads((RESOURCES_DIR / "lexicon-hch.json").read_text(encoding="utf-8"))
    assert master["concepts"] == embedded["concepts"]
    assert master["translations"] == embedded["translations"]
