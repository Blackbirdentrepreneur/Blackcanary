import numpy as np
import pytest

from blackcanary_lab.metrics import bootstrap_ci, cosine, edit_distance, eer, normalize_text, wer


def test_normalize_keeps_accents_drops_punctuation():
    assert normalize_text("¿Cómo   estás, Ana?") == "cómo estás ana"


def test_edit_distance():
    assert edit_distance("a b c".split(), "a x c".split()) == 1
    assert edit_distance([], "a b".split()) == 2


def test_wer_corpus_level():
    assert wer(["hello world", "a b c d"], ["hello world", "a b x d"]) == pytest.approx(1 / 6)


def test_wer_perfect_and_mismatch():
    assert wer(["The cat."], ["the cat"]) == 0.0
    with pytest.raises(ValueError):
        wer(["a"], [])


def test_eer_perfect_separation_is_zero():
    r = eer([0.9, 0.8, 0.1, 0.2], [1, 1, 0, 0])
    assert r.eer == pytest.approx(0.0)


def test_eer_inverted_is_one():
    assert eer([0.1, 0.2, 0.9, 0.8], [1, 1, 0, 0]).eer == pytest.approx(1.0)


def test_eer_random_scores_near_half():
    rng = np.random.default_rng(1)
    s = rng.normal(size=20_000)
    y = rng.integers(0, 2, size=20_000)
    assert eer(s, y).eer == pytest.approx(0.5, abs=0.02)


def test_eer_gaussian_matches_theory():
    # Two unit-variance Gaussians separated by d': EER = Phi(-d'/2).
    rng = np.random.default_rng(2)
    n = 50_000
    s = np.concatenate([rng.normal(2.0, 1, n), rng.normal(0.0, 1, n)])
    y = np.concatenate([np.ones(n), np.zeros(n)])
    from math import erf, sqrt

    expected = 0.5 * (1 + erf(-1.0 / sqrt(2)))  # Phi(-1) ≈ 0.1587
    assert eer(s, y).eer == pytest.approx(expected, abs=0.01)


def test_eer_requires_both_classes():
    with pytest.raises(ValueError):
        eer([0.1, 0.2], [1, 1])


def test_cosine():
    assert cosine(np.array([1, 0]), np.array([1, 0])) == pytest.approx(1.0)
    assert cosine(np.array([1, 0]), np.array([0, 1])) == pytest.approx(0.0)
    assert cosine(np.zeros(3), np.ones(3)) == 0.0


def test_bootstrap_ci_contains_mean():
    est, lo, hi = bootstrap_ci([1.0, 2.0, 3.0, 4.0, 5.0], n_boot=500)
    assert lo <= est <= hi
    assert est == pytest.approx(3.0)
