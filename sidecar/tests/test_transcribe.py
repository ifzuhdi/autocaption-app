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


def models_missing():
    """Any pinned file not in the project's models folder with its exact size."""
    root = os.path.join(HERE, "..", "..", "models")
    rows = json.load(open(os.path.join(HERE, "..", "models.json")))
    return [r["file"] for r in rows if not os.path.isfile(p := os.path.join(root, r["folder"], r["file"])) or os.path.getsize(p) != r["bytes"]]


if models_missing():
    pytest.exit("The speech models are missing. Run `npm run models` first.", returncode=1)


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


def run_measured(path):
    """Runs the transcriber; returns its words, what it logged, and its peak memory in bytes."""
    block = (
        "import ctypes, runpy, sys\n"
        "from ctypes import wintypes\n"
        f"sys.argv = [{SCRIPT!r}, '--audio', {str(path)!r}]\n"
        "try:\n"
        f"    runpy.run_path({SCRIPT!r}, run_name='__main__')\n"
        "finally:\n"
        "    class Counters(ctypes.Structure):\n"
        "        _fields_ = [('cb', wintypes.DWORD), ('faults', wintypes.DWORD)] + [(n, ctypes.c_size_t) for n in ('peak', 'now', 'a', 'b', 'c', 'd', 'e', 'f')]\n"
        "    c = Counters(); c.cb = ctypes.sizeof(c)\n"
        "    kernel32, psapi = ctypes.WinDLL('kernel32'), ctypes.WinDLL('psapi')\n"
        "    kernel32.GetCurrentProcess.restype = wintypes.HANDLE\n"
        "    psapi.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD]\n"
        "    psapi.GetProcessMemoryInfo(kernel32.GetCurrentProcess(), ctypes.byref(c), c.cb)\n"
        "    print('peak', c.peak, file=sys.stderr)\n"
    )
    out = subprocess.run([sys.executable, "-c", block], capture_output=True, text=True, encoding="utf-8")
    assert out.returncode == 0, out.stderr
    peak = int(re.findall(r"^peak (\d+)$", out.stderr, re.M)[-1])
    assert peak > 1e8, "the peak memory wasn't measured"
    assert "no alignment model" not in out.stderr, out.stderr
    return json.loads(out.stdout.splitlines()[-1])["words"], out.stderr, peak


def read_wav(path):
    with wave.open(str(path)) as w:
        return np.frombuffer(w.readframes(w.getnframes()), np.int16)


def spoken(clip):
    """Where the voice says each word: its own position, moved to where sound begins (it counts the
    pause before a sentence as part of the word)."""
    words = json.load(open(os.path.join(HERE, "fixtures", clip + ".json")))
    a = read_wav(os.path.join(HERE, "fixtures", clip + ".wav")).astype(float)
    for word, after in zip(words, words[1:] + [None]):
        i, stop = int(word["start"] * 16000), int(after["start"] * 16000) if after else len(a)
        while i + 160 <= stop and np.sqrt(np.mean(a[i : i + 160] ** 2)) < 300:
            i += 160
        word["start"] = i / 16000 if i + 160 <= stop else word["start"]
    return words


def bare(text):
    return re.sub(r"[^a-z]", "", text.lower())


def assert_timed_like(words, reference):
    assert [bare(w["text"]) for w in words] == [bare(r["text"]) for r in reference]
    late = [(w["text"], w["start"], r["start"]) for w, r in zip(words, reference) if abs(w["start"] - r["start"]) > 0.15]
    assert not late, late


def test_words_keep_their_timing_across_a_minute_of_silence():
    words, log, peak = run_measured(os.path.join(HERE, "fixtures", "long-silence.wav"))
    assert_timed_like(words, spoken("long-silence"))
    assert "alignment failed" not in log and peak < 4e9


def test_fast_speech_gives_every_word_in_order_without_overlaps():
    words, log, peak = run_measured(os.path.join(HERE, "fixtures", "fast.wav"))
    assert [bare(w["text"]) for w in words] == [bare(r["text"]) for r in spoken("fast")]
    assert all(a["end"] <= b["start"] for a, b in zip(words, words[1:]))
    assert "alignment failed" not in log and peak < 4e9


def test_four_minutes_of_quiet_room_stay_under_4_gb(tmp_path):
    """One sentence from the speech model can span the whole silence; it is aligned in pieces."""
    a = read_wav(os.path.join(HERE, "fixtures", "long-silence.wav"))
    cut, extra = 30 * 16000, 180
    clip = tmp_path / "four-minutes.wav"
    with wave.open(str(clip), "wb") as w:
        w.setnchannels(1), w.setsampwidth(2), w.setframerate(16000)
        hiss = np.random.default_rng(1).normal(0, 30, extra * 16000).astype(np.int16)  # a quiet room, not digital silence
        w.writeframes(np.concatenate([a[:cut], hiss, a[cut:]]).tobytes())
    reference = [dict(r, start=r["start"] + (extra if r["start"] > 30 else 0)) for r in spoken("long-silence")]
    words, log, peak = run_measured(clip)
    assert_timed_like(words, reference)
    assert "alignment failed" not in log and peak < 4e9, peak
