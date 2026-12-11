# P07 first-pass evidence

Actual SDL captures from commit 365a030, [CI 48797155823](https://github.com/sguzman/platformer-lab/actions/runs/48797155823). These are downscaled previews of the verified native-size BMPs; full-resolution JPEGs were uploaded in that run's movement-room artifact. Inspected all six previews. Distinct color/composition and clear player/route; refuge architecture repetitive; floating horizontal accents could imply platforms. Ultrawide readback incorrectly packed the logical viewport to the left; do not use that capture as evidence of centered presentation. Second pass corrects these issues.

| Study / output | 60 presented frames, wall ms |
|---|---:|
| Cobalt 1920x1080 | 978 |
| Violet 2560x1440 | 1085 |
| Cobalt 3840x2160 | 3593 |
| Refuge 1920x1080 | 958 |
| Violet 3440x1440 | 1146 |
| Violet 640x360 | 931 |

Virtual CI display timings include presentation, not owner GPU benchmarks; 4K was substantially slower. No guarantee of host performance.

![cobalt-1920x1080](cobalt-1920x1080.jpg)

![violet-2560x1440](violet-2560x1440.jpg)

![cobalt-3840x2160](cobalt-3840x2160.jpg)

![refuge-1920x1080](refuge-1920x1080.jpg)

![violet-3440x1440](violet-3440x1440.jpg)

![violet-640x360](violet-640x360.jpg)
