# P08 — Original musical studies

Four new non-canonical 96-second stereo PCM candidates at 24 kHz; existing title and traversal retained for compatibility. Source is original Rust oscillator/envelope composition, no imported samples or imitation of a specific game's music. Shared four-note motif with altered spacing, register, density and voicings.

| Candidate | Intended character |
|---|---|
| Ambient | Airy upper-register soft tones, sparse softened keys |
| Brooding | Lower unresolved chord colors, slowly evolving tones |
| Pressure | Low-register dissonant intervals, restrained melodic activity, controlled amplitude |
| Refuge | Warm consonant voicings, intimate short-decay keys and soft reflections |

These are musical experiments, not a claim of production-quality scoring. No actual listening review yet. No lore or level identity fixed. No noise/crackle layer. Current synthesis remains simple pitched oscillators, not recorded instruments.

Run existing launcher with `--study=cobalt` (ambient), `--study=violet` (brooding), or `--study=refuge` (refuge); `--music=pressure` or another named mode overrides music without changing scene. Title continues to use original title track. Original default room remains original traversal. The independent audio worker remains intact. All six tracks stay phase-continuous; a two-second smooth convex crossfade starts from current weights even when interrupted. Per-mode gains and separate sound controls retained. The new four tracks add about 36.9 MB of decoded PCM to the existing two tracks; no streaming or extra runtime dependency. The cache includes all six outputs and source hash. CI will archive four full WAVs with metric and hash logs; actual metrics pending. Transition regression uses distinguishable synthetic constant samples, checks smooth sample changes and weight normalization, rapid interruption and mute; the existing dummy-device 750ms render stall and missing-device tests remain. Subjective listening batched with P11. No extra owner action now.

## Technical gate
Both workflows passed; see [measured audio evidence](evidence/p08/README.md). Subjective listening deferred to P11. P09 next.
