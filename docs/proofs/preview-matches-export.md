# Proof 3: preview matches export (ticket #3)

**It matches.** The fallback (our own renderer with FFmpeg overlays) is not needed.

## Setup

One ASS document with a box, an outline, a soft shadow and a highlighted, larger word, at 1080x1920 and 1920x1080.

- Preview side: `C:/msys64/ucrt64/bin/libass-9.dll` called directly.
- Export side: MSYS2 FFmpeg 9.1, whose `avfilter` loads that same DLL, writing lossless H.264 (`-qp 0`, yuv444p, BT.709).

The common prebuilt FFmpeg downloads have libass built in, so they can't share a library file with the app. MSYS2's build links it dynamically.

## Result

| | 1080x1920 | 1920x1080 |
|---|---|---|
| Largest difference, any channel (0-255) | 7 | 7 |
| Mean difference over drawn pixels | 1.7 | 1.7 |
| Pixels differing by more than 8 | 0 | 0 |

The difference is rounding in the RGB to YUV round trip.

**Recorded tolerance:** no channel differs by more than 8, and the mean over drawn pixels is at most 2.5.

## For the build

- Draw in YUV and tag the colour matrix and range. Feeding RGB straight to FFmpeg's `ass` filter drew white as 235 instead of 255.
- Real exports are 4:2:0, which softens coloured text edges. That is normal H.264 and is not part of this comparison.
