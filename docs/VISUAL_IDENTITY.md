# Visual identity — Bold color, monumental scale, warm refuge

**Status:** creative doctrine approved in direction on 2026-12-11; palette swatches, camera numbers and review resolutions below are proposed production guidelines, not final assets or validated performance. Supersedes the earlier low-saturation blue-gray default. See [creative direction](CREATIVE_DIRECTION.md) and [narrative reservation](NARRATIVE_STATUS.md).

## Emotional and compositional target

The player is a small, readable presence moving beneath immense, beautifully composed scenery. Vastness can be beautiful, brooding, oppressive and contemplative at once. Maintain clean geometric structure, rich atmospheric perspective and controlled contrast. Views should feel worth pausing to look at, especially on a large monitor. In refuge spaces, reverse the relationship between player and environment: people, local light and shared space become emotionally prominent, without requiring a different engine, genre or story.

The original [threshold study](visual/threshold-study.svg) and [native room captures](evidence/p02-pass2/README.md) are evidence of early experiments, not the final visual standard. The room's blue-gray palette is one possible color identity.

## Color is a level-level design decision

Every traversal level receives a distinctive dominant color family. A level can move from deep shadow through saturated midtones to radiant atmospheric highlights without changing its identity. Color must be bold and intentional, not washed out by uniform gray fog, ubiquitous bloom, or an arbitrary color filter over otherwise identical scenery.

Proposed reusable palette roles:

| Role | Purpose |
|---|---|
| Shadow anchor | Deep values with a trace of the level hue; legible silhouettes |
| Dominant family | The primary emotional color, concentrated in major scenic forms, atmosphere and light |
| Supporting family | Nearby or controlled contrasting hue to produce depth and variation |
| Radiant highlight | Selective luminous atmospheric opening, reflection or focal light |
| Functional accent | Distinct readable player, route, exit and interaction cues; consistent semantics across palettes |
| Human warmth | Local softer light, color relationships and contrast for moments of care and security |

No rigid percentage or fixed global palette. A single dominant family is not literal monochrome. Bold color does not mean max saturation everywhere: preserve a deliberate range of dark, mid and light values. Never encode collision, exits, interaction or danger by hue alone. Validate in grayscale and with color-vision simulations before art acceptance. The player must remain legible against the brightest and darkest plausible backdrop. Warmth can exist within blue, red or green; cold is not inherently hostile, and amber is not inherently safe.

The former prototype palette (#080F18, #13212E, #22394B, #37546B, #68859A, #A6BBC9, #78D6E5, #D7AA72) is retained as a historical swatch set only. See [sensory studies](EXPERIENCE_DIRECTION.md) for proposed new palettes.

## Backdrops are first-class artwork

- Establish a primary scenic gesture, distinctive silhouette and distant focal point before adding detail. Avoid repetitive column walls, generic interchangeable hills, or incidental scenery that merely fills space.
- Compose the entire wide frame as an image: foreground route, near occlusion, middle-distance mass, far monumental forms and atmospheric horizon. Use negative space deliberately. Separate foreground collision from replaceable scenery.
- Large shapes remain strong at a distance; fine detail, local light, surface treatment and subtle motion reward close viewing without becoming visual noise. Selective parallax should create depth, not disorientation. Vistas may be calm stretches or safe stopping places; do not force the player to rush past the composition.
- Use shadows, reflected color, haze, light shafts and gradients where they support the composition; do not mandate particular materials or landscape categories. Richness can come from illustration, geometric rendering or a hybrid. No asset pipeline, engine migration or technique is selected here.
- Avoid heavy grain, indiscriminate bloom, chromatic aberration and repetitive ornamental elements that weaken silhouettes.

## Large-monitor quality contract

Treat a full-screen wide view as a primary art target, not an enlarged screenshot of a small viewport. Proposed review matrix: native 1920x1080, 2560x1440, 3840x2160 (16:9); 640x360 for legibility, and 3440x1440 for ultrawide framing exploration. These are test targets, not a promise of support or an established GPU budget. Review actual pixel output at native resolution; avoid enlarging low-resolution background rasters unless intentional pixel art has been approved. Vector, procedural and high-resolution layered assets are candidates. Preserve crisp geometry and intentional text/sprite filtering.

Keep collision, physics and gameplay timing resolution-independent. Preserve aspect ratio, safe composition and visibility of the next landing; use aspect-aware composition or letterbox rather than stretching. Additional screen width must not unintentionally alter challenge, reveal hidden content or show unfinished scenery. Set performance budgets only after measuring the target hardware. Review in fullscreen and windowed mode, and at both near and comfortable viewing distances. The existing 960x540 logical room and small-window captures do not demonstrate 4K production quality.

## Camera, character, motion and interface

Stable side-on 2D gameplay with optional 2.5D-looking scenery. In ordinary traversal, the lower 15–25% of the frame and a player around 4–6% of frame height are useful starting composition targets, not immutable rules. Camera follows gently, anticipates landings and allows vista framing. Refuge may use closer framing or denser human-scale composition if it improves interaction clarity. No canonical character silhouette or clothing approved. Movement prioritizes anticipation, contact and clean silhouettes, no forced screen shake or distracting motion. UI remains sparse, high-contrast, scaled appropriately and visually subordinate; provisional bitmap text is not a final font decision. Reduced motion and readable text remain future polish goals.

## Warmth without breaking the aesthetic

Use localized soft light, layered warm midtones, visible interaction groupings and inviting negative space. Compose spaces that feel occupied and secure, without assuming a village type, era, technology, population, architectural material or indoor/outdoor location. People and places can remain visually beautiful in the same geometric art language; do not turn refuge into a different, cartoonish game. Avoid ominous visual treatment that undermines promised safety unless the owner later explicitly changes the direction.

## Originality and acceptance

No tracing, cropping, sampling or reproducing the unidentified inspiration image, character, exact skyline or scene composition. Original/licensed assets only, with provenance. No external reference is a production asset by default.

For a future approved production study, review native-resolution captures, playable route clarity, depth, palette coherence, view-worthiness, transitions, and a warm refuge contrast study. Compare at least two different dominant color studies before claiming the palette system works. Evaluate fullscreen quality with actual rendered output and owner review. Tests can verify technical behavior, never certify beauty. Do not start these studies automatically after this documentation pass.
