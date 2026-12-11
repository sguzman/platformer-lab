# Second production phase — depth before breadth

Owner authorized continuation after positive preliminary P11 desktop feedback, 2026-12-11. The existing opening is a promising but rough foundation. Owner specifically requested explicit QA instructions for distinctive/new behavior and noted that the exterior transition was not sufficiently communicated; untested features must not be treated as failures or approvals.

| Gate | Bounded deliverable | Acceptance |
|---|---|---|
| P12 | Character presentation | Distinct provisional silhouettes, readable idle/walk/jump/land poses and subtle inhabitant animation; native capture/replay and physics regression |
| P13 | Environmental enrichment | Refine existing village and exterior with layered details, lighting, motion and stronger composition; native large/small capture evidence; preserve readability |
| P14 | Communal life and narrative presentation | A few ordinary ambient inhabitant activities and less intrusive contextual dialogue; no population simulator or branching engine; explicit interaction guidance |
| P15 | Traversal enrichment | Extend the existing exterior into a richer bounded route with a distinctive vista and meaningful traversal rhythm; existing tool remains useful; deterministic route and recovery tests |
| P16 | Technology refinement | Improve tangible tool discovery, deployment feedback and practical benefit, with at most one additional bounded utility study if needed; no combat or inventory framework |
| P17 | Integrated review | Preserve home/departure/discovery/return arc, native end-to-end and launcher tests, actual captures, one targeted owner playtest; stop |

Work sequentially; each gate is a bounded experiment, not a final content commitment. Reuse Rust/SDL/Nix, preserve legacy modes, avoid new dependencies unless justified. No later story acts, final canon, release, spending, combat or generalized simulation authorized. P11 exterior transition, audio/listening and return remain owner-unverified; batch these into P17 rather than demanding immediate repeat QA. If a blocker requires owner action earlier, give a focused test.

## QA handoff contract
Every owner-facing playtest must include exact launch command, controls, a short ordered route, trigger/location for each noteworthy change, expected visible/audible behavior, and what feedback matters. Explicitly identify untested or optional portions. Example: speak twice to left worker, interact at hearth, walk right to gate and press E; expect warm village music to crossfade to brooding exterior music and violet landscape. Do not merely ask whether a transition worked without explaining how to reach it. No generic repeat testing of unchanged features unless regression warrants it.
