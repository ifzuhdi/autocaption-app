# 19 test: time transcription on a limited CPU

- **Group:** Features
- **Branch:** `test/slow-cpu-timing`
- **Spec:** RR8a; engineering review

## What to build

The only speed figure comes from a 14-core i7. Time one run limited to 4 threads, and one that also forces the lowest CPU features, to stand in for an ordinary and an old laptop. Check that the 10-minute "stopped making progress" limit never triggers on a slow but healthy run.

## Done when

- [ ] Both runs are timed on the same clip of at least 5 minutes, with peak memory.
- [ ] The longest gap between progress messages is recorded. If it is over 5 minutes, the limit is raised.
- [ ] The README has a speed range to quote, and says it was simulated on a faster PC.

## Depends on

- [10 fix: keep word timing across long silences](10-long-silences.md)

## Note

From the engineering review, not in the spec.
