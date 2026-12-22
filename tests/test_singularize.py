"""Tests for singularize, ported from inflection 0.6.1.

Upstream reference:

    def singularize(word):
        for inflection in UNCOUNTABLES:
            if re.search(r'(?i)\\b(%s)\\Z' % inflection, word):
                return word

        for rule, replacement in SINGULARS:
            if re.search(rule, word):
                return re.sub(rule, replacement, word)
        return word
"""

import inspect

import pytest

import inflectrs


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("posts", "post"),
        ("octopi", "octopus"),
        ("sheep", "sheep"),
        ("word", "word"),
        ("CamelOctopi", "CamelOctopus"),
        ("people", "person"),
        ("kine", "cow"),
        ("matrices", "matrix"),
        ("analyses", "analysis"),
        ("news", "news"),
        ("bus", "bus"),
        ("glasses", "glass"),
        ("", ""),
        ("quizzes", "quiz"),
        ("vertices", "vertex"),
        ("oxen", "ox"),
        ("statuses", "status"),
        ("mice", "mouse"),
        ("movies", "movie"),
        ("series", "series"),
        ("queries", "query"),
        ("wolves", "wolf"),
        ("knives", "knife"),
        ("data", "datum"),
        ("databases", "database"),
        ("children", "child"),
        ("men", "man"),
        ("women", "woman"),
        ("moves", "move"),
        ("zombies", "zombie"),
        ("sexes", "sex"),
        ("species", "species"),
    ],
)
def test_singularize_matches_upstream_table(word, expected):
    assert inflectrs.singularize(word) == expected


@pytest.mark.parametrize(
    ("word", "expected"),
    [
        ("People", "Person"),
        ("POSTS", "POST"),
        ("KINE", "Kow"),
        ("OCTOPI", "OCTOPus"),
    ],
)
def test_singularize_keeps_case_of_captured_group(word, expected):
    assert inflectrs.singularize(word) == expected


@pytest.mark.parametrize("word", ["Sheep", "SHEEP", "FiSh"])
def test_singularize_checks_uncountables_case_insensitively(word):
    assert inflectrs.singularize(word) == word


def test_singularize_dollar_matches_before_trailing_newline():
    assert inflectrs.singularize("posts\n") == "post\n"


def test_singularize_uncountable_check_does_not_match_before_trailing_newline():
    # \Z only matches at the very end, unlike $.
    assert inflectrs.singularize("species\n") == "specie\n"


def test_singularize_unicode_word():
    assert inflectrs.singularize("cafés") == "café"


def test_singularize_unicode_case_insensitive_long_s():
    # Python (?i) matches U+017F LATIN SMALL LETTER LONG S against "s".
    assert inflectrs.singularize("postſ") == "post"


def test_singularize_uncountable_phrase_at_word_boundary_is_unchanged():
    assert inflectrs.singularize("tall sheep") == "tall sheep"


def test_singularize_sees_runtime_added_uncountable():
    try:
        inflectrs.UNCOUNTABLES.add("posts")
        assert inflectrs.singularize("posts") == "posts"
    finally:
        inflectrs.UNCOUNTABLES.discard("posts")


def test_singularize_runtime_uncountable_phrase_at_word_boundary_is_unchanged():
    try:
        inflectrs.UNCOUNTABLES.add("posts")
        assert inflectrs.singularize("tall posts") == "tall posts"
    finally:
        inflectrs.UNCOUNTABLES.discard("posts")


def test_singularize_runtime_uncountable_without_word_boundary_is_singularized():
    try:
        inflectrs.UNCOUNTABLES.add("posts")
        assert inflectrs.singularize("tallposts") == "tallpost"
    finally:
        inflectrs.UNCOUNTABLES.discard("posts")


def test_singularize_word_boundary_is_unicode_aware():
    try:
        inflectrs.UNCOUNTABLES.add("posts")
        assert inflectrs.singularize("éposts") == "épost"
    finally:
        inflectrs.UNCOUNTABLES.discard("posts")


def test_singularize_sees_runtime_removed_uncountable():
    try:
        inflectrs.UNCOUNTABLES.remove("species")
        assert inflectrs.singularize("species") == "specie"
    finally:
        inflectrs.UNCOUNTABLES.add("species")


def test_singularize_honours_rebound_uncountables():
    original = inflectrs.UNCOUNTABLES
    try:
        inflectrs.UNCOUNTABLES = {"posts"}
        assert (inflectrs.singularize("posts"), inflectrs.singularize("species")) == (
            "posts",
            "specie",
        )
    finally:
        inflectrs.UNCOUNTABLES = original


@pytest.mark.parametrize("word", [None, 1, b"posts", ["posts"]])
def test_singularize_raises_type_error_for_non_str_argument(word):
    with pytest.raises(TypeError):
        inflectrs.singularize(word)


def test_singularize_raises_type_error_without_arguments():
    with pytest.raises(TypeError):
        inflectrs.singularize()


def test_singularize_is_exposed_on_module():
    assert callable(getattr(inflectrs, "singularize", None))


def test_singularize_takes_single_parameter_named_word():
    assert list(inspect.signature(inflectrs.singularize).parameters) == ["word"]


def test_singularize_accepts_word_keyword():
    assert inflectrs.singularize(word="posts") == "post"


def test_singularize_returns_str():
    assert type(inflectrs.singularize("posts")) is str


@pytest.mark.parametrize(
    "name",
    [
        "__version__",
        "ordinal",
        "ordinalize",
        "underscore",
        "dasherize",
        "humanize",
        "camelize",
        "transliterate",
        "parameterize",
        "pluralize",
        "UNCOUNTABLES",
    ],
)
def test_earlier_exports_still_present_alongside_singularize(name):
    assert hasattr(inflectrs, name)
