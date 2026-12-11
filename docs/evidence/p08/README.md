# P08 technical evidence

Original audio render workflow [48809376806](https://github.com/sguzman/platformer-lab/actions/runs/48809376806) and native/headless CI [48809376890](https://github.com/sguzman/platformer-lab/actions/runs/48809376890) passed for e22c2bc. Actual renderer metrics agreed between workflows.

| Candidate | Seconds | Peak | RMS | Seam PCM |
|---|---:|---:|---:|---:|
| Title | 96 | .106106 | .022741 | 45 |
| Traversal | 128 | .106352 | .022638 | 43 |
| Ambient | 96 | .073090 | .016837 | 70 |
| Brooding | 96 | .079065 | .019214 | 55 |
| Pressure | 96 | .079926 | .021324 | 8 |
| Refuge | 96 | .083676 | .018149 | 67 |

All six passed renderer peak/RMS/seam bounds; source and launcher remain durable. CI verified cache hit, smooth six-mode synthetic transitions, interruption and mute, worker progress 10 -> 46 blocks during main-thread stall with no observed empty queue, missing-device fallback and other native regressions. Full four WAVs and SHA256 manifest in CI movement-room artifact 16535781073. Actual human listening and host workspace retest of expanded mixer are still pending; metrics are not evidence of musical excellence. Exact CI rustfmt output restored and strict gate enabled. Total duration 608 seconds. No new canon.
