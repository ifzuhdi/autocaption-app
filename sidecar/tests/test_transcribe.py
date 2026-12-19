"""The transcriber's contract: progress events, then a word-timed transcript."""
import json
import os
import re
import subprocess

import pytest
import sys
import wave

import numpy as np

HERE = os.path.dirname(__file__)
SCRIPT = os.path.join(HERE, "..", "transcribe.py")


def run(clip, *extra):
    out = subprocess.run([sys.executable, SCRIPT, "--audio", os.path.join(HERE, "fixtures", clip), "--model", "fast", *extra], capture_output=True, text=True, encoding="utf-8")
    assert out.returncode == 0, out.stderr
    return [json.loads(line) for line in out.stdout.splitlines()]


def speech_bounds(clip):
    """Where each phrase really starts, read from the signal itself (a gap of over 1 s splits)."""
    with wave.open(os.path.join(HERE, "fixtures", clip)) as w:
        a = np.abs(np.frombuffer(w.readframes(w.getnframes()), np.int16).astype(int))
    loud = np.flatnonzero(a > 600) / 16000
    return [loud[0]] + [loud[i + 1] for i in np.flatnonzero(np.diff(loud) > 1.0)]


def test_english_speech_gives_timed_words():
    events = run("english.wav")
    assert events[-1]["type"] == "result"
    stages = [e["stage"] for e in events if e["type"] == "progress"]
    assert {"loading", "transcribing", "aligning"} <= set(stages)
    assert all(0 <= e["fraction"] <= 1 for e in events if e["type"] == "progress")
    words = events[-1]["words"]
    text = [re.sub(r"[^a-z]", "", w["text"].lower()) for w in words]
    for key in ["coffee", "water", "pour", "slowly"]:
        assert key in text, text
    assert all(w["start"] < w["end"] and 0 <= w["confidence"] <= 1 and w["language"] == "en" for w in words)
    assert all(a["start"] <= b["start"] for a, b in zip(words, words[1:]))
    first, second = speech_bounds("english.wav")
    assert abs(words[0]["start"] - first) < 0.15
    then = words[text.index("then")]
    assert abs(then["start"] - second) < 0.15


def test_silence_invents_no_words():
    assert run("silence.wav")[-1] == {"type": "result", "words": []}


@pytest.mark.parametrize("language", ["de", "id"])
def test_the_word_timing_model_for_each_language_loads(language):
    out = subprocess.run([sys.executable, SCRIPT, "--audio", os.path.join(HERE, "fixtures", "english.wav"), "--model", "fast", "--language", language], capture_output=True, text=True, encoding="utf-8")
    events = [json.loads(line) for line in out.stdout.splitlines()]
    assert events[-1]["type"] == "result" and events[-1]["words"], out.stderr
    assert "no alignment model" not in out.stderr and "alignment failed" not in out.stderr, out.stderr


def test_mixed_takes_english_speech_as_english():
    words = run("english.wav", "--language", "mixed")[-1]["words"]
    assert words and {w["language"] for w in words} == {"en"}
