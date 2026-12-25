"""wav2vec2 letter recognition and CTC forced alignment in NumPy.

Runs Meta's wav2vec2-base-960h straight from its safetensors weights, so the app ships no deep
learning framework (PyTorch carries Intel's MKL and OpenMP runtime, which have Intel licenses).
Follows the Hugging Face Wav2Vec2ForCTC model with the "group" feature extractor and post-norm layers.
"""
import json
import math
import os
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from numpy.lib.stride_tricks import sliding_window_view
from safetensors.numpy import load_file


def erf(x):
    """The error function, to float32 precision (Numerical Recipes' erfc fit, error below 1.2e-7).
    Works in place on a float32 array and returns it."""
    z = np.abs(x)
    t = 0.5 * z
    t += 1.0
    np.reciprocal(t, out=t)
    poly = t * 0.17087277
    for c in (-0.82215223, 1.48851587, -1.13520398, 0.27886807, -0.18628806, 0.09678418, 0.37409196, 1.00002368):
        poly += c
        poly *= t
    poly -= 1.26551223
    z *= z
    poly -= z
    np.exp(poly, out=poly)
    poly *= t
    np.subtract(1.0, poly, out=poly)
    return np.copysign(poly, x, out=poly)


POOL = ThreadPoolExecutor(os.cpu_count() or 4)


def gelu(x):
    """x * Phi(x), the exact GELU, in place, spread over every core."""
    x = np.ascontiguousarray(x, np.float32)

    def part(rows):
        chunk = x[rows]
        e = erf(chunk * np.float32(1 / math.sqrt(2.0)))
        e += 1.0
        e *= 0.5
        chunk *= e

    step = max(1, -(-len(x) // (os.cpu_count() or 4)))
    list(POOL.map(part, [slice(i, i + step) for i in range(0, len(x), step)]))
    return x


def layer_norm(x, weight, bias, eps=1e-5):
    mean = x.mean(-1, keepdims=True)
    var = ((x - mean) ** 2).mean(-1, keepdims=True)
    return (x - mean) / np.sqrt(var + eps) * weight + bias


def softmax(x):
    """Softmax over the last axis, in place, one slice of the first axis per thread."""
    def part(i):
        s = x[i]
        s -= s.max(-1, keepdims=True)
        np.exp(s, out=s)
        s /= s.sum(-1, keepdims=True)

    list(POOL.map(part, range(len(x))))
    return x


class Wav2Vec2:
    def __init__(self, folder):
        config = json.load(open(os.path.join(folder, "config.json"), encoding="utf-8"))
        self.kernels, self.strides = config["conv_kernel"], config["conv_stride"]
        self.layers, self.heads = config["num_hidden_layers"], config["num_attention_heads"]
        self.groups = config["num_conv_pos_embedding_groups"]
        self.eps = config["layer_norm_eps"]
        self.w = load_file(os.path.join(folder, "model.safetensors"))
        v, g = self.w["wav2vec2.encoder.pos_conv_embed.conv.weight_v"], self.w["wav2vec2.encoder.pos_conv_embed.conv.weight_g"]
        # Weight normalisation over every axis but the kernel's.
        self.pos_weight = (g * v / np.sqrt((v.astype(np.float64) ** 2).sum((0, 1), keepdims=True))).astype(np.float32)
        self.vocab = json.load(open(os.path.join(folder, "vocab.json"), encoding="utf-8"))
        special = os.path.join(folder, "special_tokens_map.json")
        self.pad = json.load(open(special, encoding="utf-8")).get("pad_token", "<pad>") if os.path.exists(special) else "<pad>"

    def p(self, name):
        return self.w[name]

    def linear(self, x, name):
        return x @ self.p(name + ".weight").T + self.p(name + ".bias")

    def log_probs(self, audio):
        """Log probabilities of each letter, one row per 20 ms frame, for 16 kHz mono float audio."""
        x = np.asarray(audio, np.float32)
        x = (x - x.mean()) / np.sqrt(x.var() + 1e-7)  # the feature extractor's normalisation
        # Convolutions over time; rows are frames, columns are channels.
        x = x[:, None]
        for i, (k, s) in enumerate(zip(self.kernels, self.strides)):
            w = self.p(f"wav2vec2.feature_extractor.conv_layers.{i}.conv.weight")  # (out, in, k)
            windows = sliding_window_view(x, k, axis=0)[::s]  # (frames, in, k)
            x = windows.reshape(len(windows), -1) @ w.reshape(len(w), -1).T
            if i == 0:  # group norm with one group per channel: each channel normalised over time
                x = (x - x.mean(0)) / np.sqrt(x.var(0) + self.eps)
                x = x * self.p("wav2vec2.feature_extractor.conv_layers.0.layer_norm.weight") + self.p("wav2vec2.feature_extractor.conv_layers.0.layer_norm.bias")
            x = gelu(x)
        x = layer_norm(x, self.p("wav2vec2.feature_projection.layer_norm.weight"), self.p("wav2vec2.feature_projection.layer_norm.bias"), self.eps)
        x = self.linear(x, "wav2vec2.feature_projection.projection")
        x = x + self.position(x)
        x = layer_norm(x, self.p("wav2vec2.encoder.layer_norm.weight"), self.p("wav2vec2.encoder.layer_norm.bias"), self.eps)
        for i in range(self.layers):
            x = self.layer(x, f"wav2vec2.encoder.layers.{i}")
        logits = self.linear(x, "lm_head")
        logits = logits - logits.max(-1, keepdims=True)
        return logits - np.log(np.exp(logits).sum(-1, keepdims=True))

    def position(self, x):
        """The grouped convolution that gives each frame a sense of position."""
        frames, width = x.shape
        k = self.pos_weight.shape[2]
        padded = np.pad(x, ((k // 2, k // 2), (0, 0)))
        size = width // self.groups
        out = np.empty_like(x)
        for g in range(self.groups):
            cols = slice(g * size, (g + 1) * size)
            windows = sliding_window_view(padded[:, cols], k, axis=0)[:frames]  # (frames, size, k)
            out[:, cols] = windows.reshape(frames, -1) @ self.pos_weight[cols].reshape(size, -1).T
        return gelu(out + self.p("wav2vec2.encoder.pos_conv_embed.conv.bias"))

    def layer(self, x, name):
        frames, width = x.shape
        size = width // self.heads
        q = self.linear(x, name + ".attention.q_proj") * size ** -0.5
        k = self.linear(x, name + ".attention.k_proj")
        v = self.linear(x, name + ".attention.v_proj")
        split = lambda t: t.reshape(frames, self.heads, size).transpose(1, 0, 2)
        attended = softmax(split(q) @ split(k).transpose(0, 2, 1)) @ split(v)
        attended = attended.transpose(1, 0, 2).reshape(frames, width)
        x = layer_norm(x + self.linear(attended, name + ".attention.out_proj"), self.p(name + ".layer_norm.weight"), self.p(name + ".layer_norm.bias"), self.eps)
        hidden = gelu(self.linear(x, name + ".feed_forward.intermediate_dense"))
        x = x + self.linear(hidden, name + ".feed_forward.output_dense")
        return layer_norm(x, self.p(name + ".final_layer_norm.weight"), self.p(name + ".final_layer_norm.bias"), self.eps)


def forced_align(log_probs, tokens, blank):
    """The most likely frame-by-frame path through `tokens` (CTC Viterbi), as (label, log prob) per frame."""
    frames = len(log_probs)
    states = np.full(2 * len(tokens) + 1, blank)
    states[1::2] = tokens
    count = len(states)
    if frames < len(tokens) + sum(a == b for a, b in zip(tokens, tokens[1:])):
        raise ValueError("audio too short for the words")
    # A label may be skipped over from two states back when it differs from that state's label.
    skip = np.zeros(count, bool)
    skip[2:] = (states[2:] != blank) & (states[2:] != states[:-2])
    score = np.full(count, -np.inf)
    score[:2] = log_probs[0, states[:2]]
    back = np.zeros((frames, count), np.int8)
    for t in range(1, frames):
        stay, step = score, np.concatenate(([-np.inf], score[:-1]))
        jump = np.where(skip, np.concatenate(([-np.inf, -np.inf], score[:-2])), -np.inf)
        best = np.argmax(np.stack((stay, step, jump)), 0)
        score = np.choose(best, (stay, step, jump)) + log_probs[t, states]
        back[t] = best
    s = count - 1 if score[-1] >= score[-2] or count == 1 else count - 2
    path = np.empty(frames, int)
    for t in range(frames - 1, -1, -1):
        path[t] = s
        s -= int(back[t, s])
    labels = states[path]
    return labels, log_probs[np.arange(frames), labels]


def merge_tokens(labels, probs, blank):
    """Runs of the same non-blank label as (start frame, end frame exclusive)."""
    spans, t = [], 0
    while t < len(labels):
        end = t + 1
        while end < len(labels) and labels[end] == labels[t]:
            end += 1
        if labels[t] != blank:
            spans.append((t, end))
        t = end
    return spans
