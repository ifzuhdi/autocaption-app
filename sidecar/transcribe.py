"""Offline transcription. Audio in; progress and a word-timed transcript out, one JSON object per line."""
import argparse
import json
import os
import re
import sys
import time
import wave

os.environ["HF_HUB_OFFLINE"] = "1"  # The app never downloads anything.
os.environ["TRANSFORMERS_OFFLINE"] = "1"

import numpy as np

RATE = 16000
LANGUAGE = "en"
MODEL = "large-v3"
ALIGNER = "facebook/wav2vec2-base-960h"
UNSURE = 0.3
PIECE = 30  # seconds of audio the alignment model hears at once; its memory grows with the square


def emit(kind, **fields):
    print(json.dumps({"type": kind, **fields}), flush=True)


class Stage:
    """Progress with an estimate of the seconds left."""

    def __init__(self, name):
        self.name, self.began = name, time.monotonic()
        emit("progress", stage=name, fraction=0.0, eta=None)

    def at(self, fraction):
        fraction = min(max(fraction, 0.0), 1.0)
        spent = time.monotonic() - self.began
        eta = round(spent * (1 - fraction) / fraction, 1) if fraction > 0.02 else None
        emit("progress", stage=self.name, fraction=round(fraction, 4), eta=eta)


class NoModels(Exception):
    pass


def model_path(name):
    """The models folder beside the installed app, or a developer's, filled by `npm run models`."""
    root = os.environ.get("SUBTITLEIN_MODELS") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "models")
    local = os.path.join(root, name.split("/")[-1].replace("faster-whisper-", ""))
    if not os.path.isdir(local):
        raise NoModels(local)
    return local


def read_audio(path):
    with wave.open(path, "rb") as w:
        if w.getframerate() != RATE or w.getnchannels() != 1 or w.getsampwidth() != 2:
            raise ValueError("expected 16 kHz mono 16-bit audio")
        return np.frombuffer(w.readframes(w.getnframes()), np.int16).astype(np.float32) / 32768.0


def threads():
    import psutil

    return psutil.cpu_count(logical=False) or 4


def without_pyav():
    """PyAV isn't shipped: faster-whisper imports it only to decode files, and it gets the audio
    already decoded. An empty stand-in lets it load."""
    try:
        import av  # noqa: F401
    except ImportError:
        import types

        sys.modules["av"] = types.ModuleType("av")


def run_whisper(model, audio, names, on_progress=None):
    segments, _ = model.transcribe(
        audio,
        language=LANGUAGE,
        hotwords=", ".join(names) or None,
        word_timestamps=True,
        vad_filter=True,
        beam_size=5,
        condition_on_previous_text=False,
    )
    out = []
    for s in segments:
        words = [
            {"text": w.word.strip(), "start": w.start, "end": w.end, "confidence": round(float(w.probability), 3), "language": LANGUAGE}
            for w in (s.words or [])
            if w.word.strip()
        ]
        if words:
            out.append({"start": s.start, "end": s.end, "words": words})
        if on_progress:
            on_progress(s.end / max(len(audio) / RATE, 0.001))
    return out


def transcribe(audio, names):
    without_pyav()
    from faster_whisper import WhisperModel

    stage = Stage("loading")
    model = WhisperModel(model_path(MODEL), device="cpu", compute_type="int8", cpu_threads=threads())
    stage.at(1)
    return run_whisper(model, audio, names, on_progress=Stage("transcribing").at)


class Aligner:
    """Snaps words to the audio with a wav2vec2 model (CTC forced alignment)."""

    def __init__(self):
        import torch
        from transformers import Wav2Vec2ForCTC, Wav2Vec2Processor

        torch.set_num_threads(threads())
        path = model_path(ALIGNER)
        self.processor = Wav2Vec2Processor.from_pretrained(path)
        self.model = Wav2Vec2ForCTC.from_pretrained(path).eval()
        self.vocab = self.processor.tokenizer.get_vocab()
        self.upper = "A" in self.vocab

    def spell(self, word):
        text = word.upper() if self.upper else word.lower()
        return [self.vocab[c] for c in text if c.isalpha() and c in self.vocab]

    def align(self, audio, words):
        """Retimes `words` in place. Words it cannot place keep their time and are flagged."""
        import torch
        import torchaudio

        begin = max(int((words[0]["start"] - 0.2) * RATE), 0)
        chunk = audio[begin : int((words[-1]["end"] + 0.3) * RATE)]
        tokens, owner = [], []
        for i, word in enumerate(words):
            letters = self.spell(word["text"])
            if letters and tokens:
                tokens.append(self.vocab["|"])
                owner.append(None)
            tokens += letters
            owner += [i] * len(letters)
        placed = {}
        if tokens and len(chunk) >= 400:
            try:
                # Heard in pieces, aligned as one: a word the speech model put on the wrong side of a
                # long pause still finds its sound.
                parts, times = [], []
                for a, b in pieces(chunk):
                    values = self.processor(chunk[a:b], sampling_rate=RATE, return_tensors="pt").input_values
                    with torch.no_grad():
                        parts.append(torch.log_softmax(self.model(values).logits, -1))
                    frames = parts[-1].shape[1]
                    times += [(begin + a) / RATE + k * (b - a) / RATE / frames for k in range(frames)]
                times.append((begin + len(chunk)) / RATE)  # each frame's start in seconds, then the end
                log_probs = torch.cat(parts, 1)
                blank = self.vocab[self.processor.tokenizer.pad_token]
                path, scores = torchaudio.functional.forced_align(log_probs, torch.tensor([tokens]), blank=blank)
                spans = torchaudio.functional.merge_tokens(path[0], scores[0].exp(), blank=blank)
                for span, i in zip(spans, owner):
                    if i is not None:
                        first, last = placed.get(i, (span.start, span.end))
                        placed[i] = (min(first, span.start), max(last, span.end))
                placed = {i: (times[a], times[b]) for i, (a, b) in placed.items()}
            except Exception as error:  # a failed section keeps the speech model's timing
                print(f"alignment failed: {error}", file=sys.stderr)
                placed = {}
        for i, word in enumerate(words):
            if i in placed:
                word["start"], word["end"] = placed[i]
            else:
                word["confidence"] = min(word["confidence"], UNSURE)


def pieces(audio, longest=PIECE * RATE, window=RATE // 10):
    """Cuts audio into parts of at most `longest` samples, each cut at the quietest tenth of a second
    in the last third of the part, so no word is split if a pause is near."""
    cuts, begin = [0], 0
    while len(audio) - begin > longest:
        lo, hi = begin + longest * 2 // 3, begin + longest - window
        loudness = [float(np.mean(np.abs(audio[i : i + window]))) for i in range(lo, hi + 1, window // 2)]
        begin = lo + loudness.index(min(loudness)) * (window // 2) + window // 2
        cuts.append(begin)
    return list(zip(cuts, cuts[1:] + [len(audio)]))


def align(audio, segments):
    stage = Stage("aligning")
    try:
        aligner = Aligner()
    except Exception as error:
        print(f"no alignment model: {error}", file=sys.stderr)
        aligner = None
    for done, segment in enumerate(segments, 1):
        if aligner:
            aligner.align(audio, segment["words"])
        else:
            for word in segment["words"]:
                word["confidence"] = min(word["confidence"], UNSURE)
        stage.at(done / len(segments))


def tidy(segments):
    """Words in time order, with sensible lengths and no overlaps."""
    words = sorted((w for s in segments for w in s["words"]), key=lambda w: w["start"])
    for i, word in enumerate(words):
        word["start"] = round(word["start"], 3)
        following = words[i + 1]["start"] if i + 1 < len(words) else float("inf")
        word["end"] = round(max(min(word["end"], following), word["start"] + 0.02), 3)
    return words


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--audio", required=True)
    parser.add_argument("--names", help="UTF-8 file with one name or term per line")
    args = parser.parse_args()
    try:
        names = []
        if args.names:
            with open(args.names, encoding="utf-8") as f:
                names = [line.strip() for line in f if line.strip()]
        audio = read_audio(args.audio)
        segments = transcribe(audio, names)
        import gc

        gc.collect()  # the speech model is gone before an alignment model loads
        if segments:
            align(audio, segments)
        emit("result", words=tidy(segments))
    except NoModels:
        emit("error", message="The speech model isn't downloaded yet.", action="Download it from the start screen, then try again.")
        sys.exit(1)
    except MemoryError:
        emit("error", message="The laptop ran out of memory while transcribing.", action="Close other programs, then try again.")
        sys.exit(1)
    except Exception as error:
        print(repr(error), file=sys.stderr)
        emit("error", message=f"Transcription failed ({type(error).__name__}).", action="Try again. If it fails again, check that the models folder is complete.")
        sys.exit(1)


if __name__ == "__main__":
    main()
