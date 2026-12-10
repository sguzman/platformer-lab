# Visual identity — Quiet Monumentalism

**Status:** baseline design direction established from owner request. Concrete palette and motif choices are proposed defaults to evaluate in the first playable room, not an assertion of final visual acceptance.

## Emotional target

A small presence moving through enormous, silent, engineered spaces. Beautiful rather than grimy; lonely rather than overtly terrifying. Cold, carefully controlled, contemplative and slightly ominous. Think contemporary architectural minimalism with cinematic atmospheric perspective, not a neon cyberpunk city or a business dashboard.

![Original threshold study](visual/threshold-study.svg)

The study is original vector art. It is not a gameplay capture and is not a reconstruction of the inspiration image.

## Color system

| Role | Hex | Use |
|---|---|---|
| Near-black | #080F18 | Foreground occlusion, deepest void |
| Graphite | #13212E | Traversable architecture, foreground masses |
| Slate | #22394B | Structural faces |
| Steel blue | #37546B | Mid-distance geometry |
| Fog blue | #68859A | Distant atmosphere |
| Pale mist | #A6BBC9 | Sparse atmospheric openings |
| Signal cyan | #78D6E5 | Player/route/exit indicators, sparingly |
| Warm amber | #D7AA72 | Rare secondary signal; optional contrast |

Colors are semantic, not a requirement to use all eight at once. Most of the scene is low-saturation blue-gray. Do not make traversable edges indistinguishable from scenery: foreground collision silhouettes must remain legible without glow or hue alone. Signal cyan is functional, not decoration. Warm accents are optional and rare.

## Shape grammar

- Rectilinear concrete-like masses, stepped volumes, deeply recessed vertical slots, narrow service galleries and long horizontal planes. Use a distinct motif: offset structural fins and recessed light seams, not the skyline, objects or exact arrangement in the reference.
- Large forms first, small detail second. Use solid mass and void rather than endless tiny props or noisy textures. One major architectural gesture per room; let silence and empty space carry mood.
- Materials: satin graphite, cool concrete, brushed metal, soft volumetric haze. No gratuitous grunge, chromatic aberration, scanlines or heavy bloom.
- Depth: three to four discrete visual planes (near occlusion, playable layer, structural midground, distant haze). Parallax is subtle and must not obscure the collision plane.
- Light: soft shafts and reflected pools, selective emissive seams, distant openings. Avoid full-screen gradients that erase gameplay contrast. Real lighting where useful; stylized layered shading is acceptable if it looks coherent.

## Camera and character

Side-on 2D gameplay; optional 2.5D-looking scenery, no perspective-dependent collision. Use a stable 16:9 design viewport with aspect-aware framing; don't stretch geometry. Camera follows gently with a small look-ahead, never hides the next landing. Initial test character about 4–6% of viewport height: simple distinct silhouette, minimal face/detail, readable against every route. Avoid reproducing the reference figure; prototype a small angular surveyor-like silhouette with a single pale seam. Character identity is open.

## Motion and interface

Movement animation prioritizes anticipation, contact and smooth transitions; short restrained landing particles, no screen shake by default. Collision surfaces are crisp, backgrounds soft. Title screen is a composed atmospheric scene with simple vertical menu; pause/settings separate from gameplay. Use a clean sans-serif and restrained mono micro-labels only where functional. HUD hidden unless needed for a prompt; no dashboard, inventory panel or debug overlay in normal play. Readable controls and reduced-motion option at polish stage.

## Differentiation policy

Inspiration is the abstract grammar of scale, layered depth, muted blue atmosphere and geometric silhouette. Do not trace, sample, crop or ship the moodboard image; do not reproduce its exact layout, skyline, character, lighting arrangement, unique iconography or audio. Build independent room compositions and original assets. Reference source is unidentified, so no claim of license or title. Store descriptive provenance only; do not commit the screenshot. Generic high-level style traits are not an originality guarantee; check the evolving game against recognizable works before naming or release.

## Visual review gate

Actual screenshots of the first playable room at normal and small window sizes; verify silhouette, landing readability, camera, hierarchy, and mood. Provide a side-by-side original variation only if needed. Owner evaluates the room itself, not a screenshot search or code-only rendering test.
