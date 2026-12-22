# 12 fix: stop the export when the app closes

- **Group:** Features
- **Branch:** `fix/export-on-close`
- **Spec:** C3, C15; engineering review

## What to build

Closing the app during an export leaves FFmpeg running and a partial video behind. Give the export the same protection the transcriber already has: it stops when the app closes or crashes. Clean up the leftover partial file.

## Done when

- [ ] Closing the window mid-export stops FFmpeg within 2 seconds.
- [ ] No `.part.mp4` file is left once the app has been closed normally, or has been started again after a crash.
- [ ] Cancel inside the app still stops the export and removes the partial file.
- [ ] The original video and any earlier export are unchanged.

## Depends on

None. Can start right away.

## Note

From the engineering review, not in the spec.
