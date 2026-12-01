from corpus_tools.orthography import canonical_orthographic, canonical_search


def test_modern_wixarika_standard_maps_legacy_fourth_vowel():
    result = canonical_orthographic("Hɨxi ‘KWÍNIYA")
    assert result["orthographic"] == "h+xi 'kwíniya"
    assert "ɨ->+" in result["changes"]
    assert "unsupported:í" in result["warnings"]


def test_hyphen_has_separate_orthographic_and_morpheme_views():
    result = canonical_orthographic("'a-xari p+-xeta")
    assert result["orthographic"] == "'a xari p+ xeta"
    assert result["morpheme"] == "'a-xari p+-xeta"
    assert "hyphen-preserved-in-morpheme-view" in result["changes"]


def test_search_keeps_original_i_distinct():
    assert canonical_search("ɨ") == "+"
    assert canonical_search("i") == "i"
