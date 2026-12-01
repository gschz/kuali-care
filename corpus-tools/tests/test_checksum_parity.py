"""Paridad del contrato canónico Python ↔ Rust ↔ TS (guía v1.1 §15).

La prueba más riesgosa de la migración del toolchain: los checksums calculados
con esta implementación Python deben coincidir con las cabeceras reales de los
paquetes generados por `scripts/package-corpus.ts` y validados por el
importador Rust (`packages.rs::parse_and_validate`).
"""

import json
from pathlib import Path

import pytest

from corpus_tools.canonical import (
    body_records,
    checksum_matches,
    package_checksum,
    verify_format_version,
)

REPO_ROOT = Path(__file__).resolve().parents[2]
PACKAGES_DIR = REPO_ROOT / "data" / "packages"
FIXTURE = REPO_ROOT / "src-tauri" / "tests" / "fixtures" / "sample_lexicon_package.json"
RESOURCES_DIR = REPO_ROOT / "src-tauri" / "resources"

ALL_PACKAGES = sorted(PACKAGES_DIR.glob("*.json")) + [FIXTURE]


def test_repo_has_packages():
    """El repo debe tener paquetes reales para verificar la paridad."""
    assert len(ALL_PACKAGES) >= 6


@pytest.mark.parametrize("path", ALL_PACKAGES, ids=lambda path: path.name)
def test_checksum_matches_header(path):
    """Paridad: el checksum calculado en Python coincide con la cabecera real."""
    package = json.loads(path.read_text(encoding="utf-8"))
    header = package["header"]
    verify_format_version(header)

    computed = package_checksum(package)
    assert checksum_matches(header["checksum"], computed), (
        f"{path.name}: declarado {header['checksum']}, calculado {computed}"
    )


def test_unknown_kind_rejected():
    package = json.loads(FIXTURE.read_text(encoding="utf-8"))
    package["header"]["kind"] = "desconocido"
    with pytest.raises(ValueError, match="kind desconocido"):
        body_records(package)


def test_format_version_guard():
    package = json.loads(FIXTURE.read_text(encoding="utf-8"))
    package["header"]["formatVersion"] = 2
    with pytest.raises(ValueError, match="no soportada"):
        verify_format_version(package["header"])


def test_embedded_resources_are_body_only():
    """Los recursos embebidos son solo cuerpo (sin cabecera): parsean y producen registros."""
    lexicon = json.loads((RESOURCES_DIR / "lexicon-hch.json").read_text(encoding="utf-8"))
    clinical = json.loads((RESOURCES_DIR / "clinical-hch.json").read_text(encoding="utf-8"))
    rules = json.loads((RESOURCES_DIR / "es-rules.json").read_text(encoding="utf-8"))

    lex_records = body_records({"header": {"kind": "lexicon"}, **lexicon})
    clinical_records_ = body_records({"header": {"kind": "clinical"}, **clinical})
    rules_records = body_records({"header": {"kind": "es-rules"}, **rules})

    assert len(lex_records) > 0
    assert len(clinical_records_) > 0
    assert len(rules_records) > 0
