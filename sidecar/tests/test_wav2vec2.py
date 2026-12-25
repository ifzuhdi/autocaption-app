"""The forced alignment that times each word (sidecar/wav2vec2.py), on small hand-made inputs."""
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
from wav2vec2 import erf, forced_align, gelu, merge_tokens  # noqa: E402

BLANK = 0


def frames(*rows):
    """Log probabilities where each frame strongly favours the label given for it."""
    out = np.full((len(rows), 4), np.log(0.01), np.float32)
    for t, label in enumerate(rows):
        out[t, label] = np.log(0.97)
    return out


def test_each_letter_is_placed_on_the_frames_that_hear_it():
    labels, _ = forced_align(frames(0, 1, 1, 0, 2, 0), [1, 2], BLANK)
    assert list(labels) == [0, 1, 1, 0, 2, 0]
    assert merge_tokens(labels, None, BLANK) == [(1, 3), (4, 5)]


def test_a_doubled_letter_gets_a_gap_between_its_two_spans():
    labels, _ = forced_align(frames(1, 1, 0, 1), [1, 1], BLANK)
    assert merge_tokens(labels, None, BLANK) == [(0, 2), (3, 4)]


def test_every_letter_is_placed_even_where_the_audio_disagrees():
    labels, _ = forced_align(frames(3, 3, 3, 3), [1, 2], BLANK)
    spans = merge_tokens(labels, None, BLANK)
    assert len(spans) == 2 and spans[0][1] <= spans[1][0]


def test_audio_too_short_for_the_letters_is_refused():
    with pytest.raises(ValueError):
        forced_align(frames(1, 0), [1, 2, 3], BLANK)


def test_the_activation_matches_the_exact_gelu():
    import math

    x = np.linspace(-6, 6, 1001, dtype=np.float32)
    exact = np.array([0.5 * v * (1 + math.erf(v / math.sqrt(2))) for v in x.tolist()], np.float32)
    assert np.abs(gelu(x.copy()) - exact).max() < 1e-6
    assert np.abs(erf(np.array([0.5], np.float32))[0] - math.erf(0.5)) < 2e-7
