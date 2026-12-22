# 09 chore: stop shipping PyAV and cuDNN

- **Group:** Features
- **Branch:** `chore/trim-sidecar`
- **Spec:** N9

## What to build

The packaged transcriber leaves out three things it never uses: PyAV with its GPL video libraries, NVIDIA's cuDNN file, and an Intel stub library. The speech library must still load without PyAV. The separate FFmpeg programs stay.

## Done when

- [ ] The packaged sidecar has no `av`, `av.libs`, `cudnn64_9.dll` or `libiompstubs5md.dll`.
- [ ] The packaged sidecar gives the same words and timings for the English clip as before the change.
- [ ] While it runs, no `avcodec`, `libx264`, `libx265` or `cudnn` file is loaded into it.
- [ ] Running the packaging script twice gives the same trimmed folder.

## Depends on

None. Can start right away.
