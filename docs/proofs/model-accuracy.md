# Proof 1: model accuracy and speed (ticket #1)

Measured 2026-12-19 on the target laptop (i7-12700H, 15.7 GB, no NVIDIA GPU).

## Result

- **Default: `large-v3`, int8, CPU.** Fewest mistakes. About 1.5 times the video's length.
- **Fast draft: `large-v3-turbo`, int8, CPU.** A little faster than real time, but it breaks brand names.

## Method

- One real DaVinci export: 61.3 s, 1080x1920, English, one speaker (an AeroPress recipe).
- Reference: the owner's own captioned version of the same video. Its 136 burned-in word captions and their start times were read off the frames.
- Each model ran alone in its own process: faster-whisper (beam 5, speech detection on, 14 threads), then word alignment with `facebook/wav2vec2-base-960h`. The speech model was unloaded before the alignment model loaded.
- Nothing else heavy was started by the build during the runs. Other programs open on the laptop were not closed.

## Numbers

| | large-v3 | large-v3-turbo |
|---|---|---|
| Load | 10.2 s | 6.8 s |
| Transcribe | 83.6 s | 47.1 s |
| Align | 6.7 s | 7.5 s |
| Peak memory | 3.22 GB | 1.86 GB |
| Reference words matched (of 136) | 131 | 124 |
| Start time vs reference, median | 23 ms | 19 ms |
| Start time vs reference, 9 in 10 within | 160 ms | 103 ms |

## Errors

Both models differ from the reference in writing style: "18 grams" for "18g", "92 degrees" for "92°C", "100 milliliters" for "100ml".

Both also wrote a few small words the reference does not have ("really", "that", "an", "a", "the", "and"). These are probably spoken and left out of the captions by hand, but that was not checked by ear.

| Real mistake | large-v3 | turbo |
|---|---|---|
| "AeroPress" | correct | "air press" twice, "aero press" once |
| "Comandante" (grinder) | "commandante" | "commandante" |
| "55 clicks" | "55" | "55" |
| "we", "going to", "the" | correct | "we're", "gonna", "a" |

The names list (ticket #20) is the intended fix for "Comandante".

## For the build

- Words with digits could not be aligned (9 of 145), because the alignment model only knows letters. Ticket #8 keeps the speech model's own timing for them and flags them.
- One video and one speaker is a small sample. It settles the choice of model, not an accuracy percentage.
