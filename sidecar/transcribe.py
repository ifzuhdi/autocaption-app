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
MODELS = {"accurate": "large-v3", "fast": "large-v3-turbo"}
ALIGNERS = {
    "en": "facebook/wav2vec2-base-960h",
    "de": "jonatasgrosman/wav2vec2-large-xlsr-53-german",
    "id": "cahya/wav2vec2-large-xlsr-indonesian",
}
UNSURE = 0.3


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


def model_path(name):
    """A models folder beside the installed app wins over the developer's download cache."""
    root = os.environ.get("AUTOCAPTION_MODELS")
    if root:
        local = os.path.join(root, name.split("/")[-1])
        if os.path.isdir(local):
            return local
    return name


def read_audio(path):
    with wave.open(path, "rb") as w:
        if w.getframerate() != RATE or w.getnchannels() != 1 or w.getsampwidth() != 2:
            raise ValueError("expected 16 kHz mono 16-bit audio")
        return np.frombuffer(w.readframes(w.getnframes()), np.int16).astype(np.float32) / 32768.0


def threads():
    import psutil

    return psutil.cpu_count(logical=False) or 4


def speech_pieces(audio):
    """Stretches of speech between pauses, for detecting the language of each."""
    from faster_whisper.vad import VadOptions, get_speech_timestamps

    found = get_speech_timestamps(audio, VadOptions(min_silence_duration_ms=500, max_speech_duration_s=20))
    return [(p["start"], p["end"]) for p in found]


def run_whisper(model, audio, language, names, offset=0.0, on_progress=None):
    segments, info = model.transcribe(
        audio,
        language=language,
        hotwords=", ".join(names) or None,
        word_timestamps=True,
        vad_filter=True,
        beam_size=5,
        condition_on_previous_text=False,
    )
    out = []
    for s in segments:
        words = [
            {"text": w.word.strip(), "start": offset + w.start, "end": offset + w.end, "confidence": round(float(w.probability), 3), "language": language or info.language}
            for w in (s.words or [])
            if w.word.strip()
        ]
        if words:
            out.append({"start": offset + s.start, "end": offset + s.end, "language": words[0]["language"], "words": words})
        if on_progress:
            on_progress(s.end / max(len(audio) / RATE, 0.001))
    return out


def transcribe(audio, language, model_name, names):
    from faster_whisper import WhisperModel

    stage = Stage("loading")
    model = WhisperModel(model_path(MODELS[model_name]), device="cpu", compute_type="int8", cpu_threads=threads())
    stage.at(1)
    stage = Stage("transcribing")
    if language != "mixed":
        return run_whisper(model, audio, language, names, on_progress=stage.at)
    pieces = speech_pieces(audio)
    segments = []
    for n, (a, b) in enumerate(pieces):
        piece = audio[a:b]
        _, _, probabilities = model.detect_language(piece)
        chances = dict(probabilities)
        best = max(("en", "de", "id"), key=lambda c: chances.get(c, 0.0))
        segments += run_whisper(model, piece, best, names, offset=a / RATE)
        stage.at((n + 1) / len(pieces))
    return segments


class Aligner:
    """Snaps words to the audio with a wav2vec2 model (CTC forced alignment)."""

    def __init__(self, language):
        import torch
        from transformers import Wav2Vec2ForCTC, Wav2Vec2Processor

        torch.set_num_threads(threads())
        path = model_path(ALIGNERS[language])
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
                values = self.processor(chunk, sampling_rate=RATE, return_tensors="pt").input_values
                with torch.no_grad():
                    log_probs = torch.log_softmax(self.model(values).logits, -1)
                blank = self.vocab[self.processor.tokenizer.pad_token]
                path, scores = torchaudio.functional.forced_align(log_probs, torch.tensor([tokens]), blank=blank)
                spans = torchaudio.functional.merge_tokens(path[0], scores[0].exp(), blank=blank)
                seconds = len(chunk) / RATE / log_probs.shape[1]
                for span, i in zip(spans, owner):
                    if i is not None:
                        first, last = placed.get(i, (span.start, span.end))
                        placed[i] = (min(first, span.start), max(last, span.end))
                placed = {i: (begin / RATE + a * seconds, begin / RATE + b * seconds) for i, (a, b) in placed.items()}
            except Exception as error:  # a failed section keeps the speech model's timing
                print(f"alignment failed: {error}", file=sys.stderr)
                placed = {}
        for i, word in enumerate(words):
            if i in placed:
                word["start"], word["end"] = placed[i]
            else:
                word["confidence"] = min(word["confidence"], UNSURE)


def align(audio, segments):
    stage = Stage("aligning")
    aligner, loaded = None, None
    done = 0
    # One alignment model in memory at a time, so work language by language.
    for segment in sorted(segments, key=lambda s: s["language"]):
        language = segment["language"]
        if language != loaded:
            loaded, aligner = language, None
            try:
                aligner = Aligner(language) if language in ALIGNERS else None
            except Exception as error:
                print(f"no alignment model for {language}: {error}", file=sys.stderr)
        if aligner:
            aligner.align(audio, segment["words"])
        else:
            for word in segment["words"]:
                word["confidence"] = min(word["confidence"], UNSURE)
        done += 1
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
    parser.add_argument("--language", default="en", choices=["en", "de", "id", "mixed"])
    parser.add_argument("--model", default="accurate", choices=sorted(MODELS))
    parser.add_argument("--names", help="UTF-8 file with one name or term per line")
    args = parser.parse_args()
    try:
        names = []
        if args.names:
            with open(args.names, encoding="utf-8") as f:
                names = [line.strip() for line in f if line.strip()]
        audio = read_audio(args.audio)
        segments = transcribe(audio, args.language, args.model, names)
        import gc

        gc.collect()  # the speech model is gone before an alignment model loads
        if segments:
            align(audio, segments)
        emit("result", words=tidy(segments))
    except MemoryError:
        emit("error", message="The laptop ran out of memory while transcribing.", action="Close other programs and try again, or choose the fast draft model.")
        sys.exit(1)
    except Exception as error:
        print(repr(error), file=sys.stderr)
        emit("error", message=f"Transcription failed ({type(error).__name__}).", action="Try again. If it fails again, check that the models folder is complete.")
        sys.exit(1)


if __name__ == "__main__":
    main()
