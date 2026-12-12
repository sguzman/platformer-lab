# Campaigns

Development is deliberately bounded. Each gate is a deliverable, not a reason to add features.

| ID | Campaign | Acceptance gate | Status |
|---|---|---|---|
| P00 | Bootstrap and identity | Exact PCL, charter, identity docs, original visual study, minimal Rust crate and CI | Verified (CI 48677473303) |
| P01 | Movement room | Lightweight native renderer chosen with evidence; fixed-step movement, jump, landing, simple solid platforms, reset/exit; deterministic regression tests; one native room | Verified (48682399880) |
| P02 | Visual room | Original composition, layered depth, restrained light, readable player/collision edges, actual captures and camera behavior | Technical gate passed (48696845543); owner review pending |
| P03 | Audio room | Small licensed/original music and effects shortlist, playable candidates, independent audio levels, transitions and listening evidence | Technical mixer verified (48699591493); listening pending |
| P04 | Polished first slice | Real title/pause/settings, clear controls, keyboard/controller target, native Linux QA, one consolidated owner playtest | Owner desktop launch and traversal verified; background audio regression and owner workspace-switch retest passed; first slice complete |
| P05 | Pre-story creative formalization | Document color-led large-display visuals, ambient-to-oppressive audio, warmth/refuge contrast, provisional sensory studies and explicit scope boundary | Documentation complete; no runtime work |
| P06 | Narrative architecture | Traceable direction ledger, story spine, scene contracts and unresolved choices | Complete — documentation |
| P07 | Scenic rendering | Distinct bold traversal compositions, refuge contrast, native high-resolution and aspect evidence | Technical studies passed (48806712509); owner art review batched |
| P08 | Musical development | Original ambient, brooding, oppressive and warm candidates; transition checks | Technical gate passed (48809376890); listening batched |
| P09 | Communal spaces | One safe playable refuge with minimal interaction | Technical gate passed (48814364109); owner review batched |
| P10 | Technology progression | One useful tool study with measurable gameplay benefit | Technical gate passed (48818439907); owner review batched |
| P11 | Opening vertical slice | Integrated opening, discovery and return; batched owner review | Technical gate passed (48823685079, strict CI 48824272612); preliminary owner feedback positive; remaining review batched P17 |

P01–P03 may share the same room. P02/P03 can iterate without new mechanics. P04 is the first stop gate: only after owner feedback decide whether to add a second room or stop. P05 was a documentation-only pass. Owner subsequently approved bounded P06–P11 production via continuation. See [production plan](OPENING_PRODUCTION.md). P11 review occurred; owner authorized the bounded [second production phase](SECOND_PRODUCTION.md). Stop at P17 review; no later acts or release work authorized. No release plan or commercial name is implied.

### Narrative and landscape reservation

Story, setting, landscape type and protagonist identity are explicitly unfinished and owner-reserved. Every prototype is non-canonical. Working narrative architecture and non-canonical opening studies are authorized; final canon, biome commitment and later-act production remain reserved. See [reservation](NARRATIVE_STATUS.md).

### P01 constraints

Start with the supplied small headless movement experiment. Measure and tune movement feel through a single native room. Candidate renderer selection should weigh build simplicity, GPU acceleration, input/audio support, native Linux/Wayland/X11 reliability, and maintainability. Do not build multiple engines or launch a benchmark campaign. Keep collisions deterministic and test floor, wall, jump, landing, fall/reset, exit. No slopes, complex moving platforms, wall jump, dash, double jump or enemies until a concrete playtest motivates them.

### Definition of done

For any gate: code/docs committed, actual checks recorded, remaining uncertainty and next action explicit. Aesthetic approval is human, never inferred from passing tests. At P04 the owner gets one runnable command and a short review, not a series of benchmark chores.

## Second production phase

| ID | Campaign | Status |
|---|---|---|
| P12 | Character presentation | Technical gate passed (48864797417); owner review batched |
| P13 | Environmental enrichment | Technical gate passed (48870457156); owner review batched |
| P14 | Communal life and narrative presentation | Technical gate passed (48872330604); owner review batched |
| P15 | Traversal enrichment | Technical gate passed (48882805594); owner review batched |
| P16 | Technology refinement | Technical gate passed (48885144324); owner review batched |
| P17 | Integrated review | Technical gate passed (48895634077); owner feedback received; project parked |

## Parking decision (2026-12-12)

Project parked at owner request after P17 feedback. See [parked handoff](PARKED_HANDOFF.md). No active or authorized next campaign.
