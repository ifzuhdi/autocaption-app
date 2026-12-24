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
    out = subprocess.run([sys.executable, SCRIPT, "--audio", os.path.join(HERE, "fixtures", clip), *extra], capture_output=True, text=True, encoding="utf-8")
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


def test_only_english_is_offered():
    """1.0 transcribes English with large-v3 and one aligner; the old choices are gone."""
    out = subprocess.run([sys.executable, SCRIPT, "--audio", os.path.join(HERE, "fixtures", "silence.wav"), "--language", "de"], capture_output=True, text=True, encoding="utf-8")
    assert out.returncode != 0 and "unrecognized arguments" in out.stderr
    sys.path.insert(0, os.path.join(HERE, ".."))
    import transcribe

    assert (transcribe.MODEL, transcribe.ALIGNER) == ("large-v3", "facebook/wav2vec2-base-960h")


def test_transcribes_without_pyav():
    """The packaged transcriber ships without PyAV; audio arrives already decoded."""
    block = (
        "import sys, runpy\n"
        "class NoAv:\n"
        "    def find_spec(self, name, path=None, target=None):\n"
        "        if name == 'av' or name.startswith('av.'):\n"
        "            raise ImportError('PyAV is not shipped')\n"
        "sys.meta_path.insert(0, NoAv())\n"
        f"sys.argv = [{SCRIPT!r}, '--audio', {os.path.join(HERE, 'fixtures', 'english.wav')!r}]\n"
        f"runpy.run_path({SCRIPT!r}, run_name='__main__')\n"
    )
    out = subprocess.run([sys.executable, "-c", block], capture_output=True, text=True, encoding="utf-8")
    assert out.returncode == 0, out.stderr
    words = json.loads(out.stdout.splitlines()[-1])["words"]
    assert "coffee" in [re.sub(r"[^a-z]", "", w["text"].lower()) for w in words]


def test_a_one_second_clip_with_one_word_gives_that_word():
    words = run("one-word.wav")[-1]["words"]
    assert [re.sub(r"[^a-z]", "", w["text"].lower()) for w in words] == ["coffee"]


def test_a_one_second_clip_without_speech_gives_no_words():
    assert run("short-silence.wav")[-1] == {"type": "result", "words": []}
