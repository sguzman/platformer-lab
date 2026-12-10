# Visual identity — Oppressive Monumentalism

**Status:** baseline design direction established from owner request. Concrete palette and motif choices are proposed defaults to evaluate in the first playable room, not an assertion of final visual acceptance.

## Emotional target

A tiny presence moving beneath a vast, looming landscape that dominates the frame and haunts the player through scale. Beautiful, oppressive, lonely and contemplative rather than overtly terrifying. Retain sleek modernist geometry, cinematic atmospheric perspective and restrained light. Cities, rugged mountains, ruins and other forms are possible visual studies, not a world or biome decision. The cause, age, purpose and identity of the landscape are unknown and must remain so. See [narrative reservation](NARRATIVE_STATUS.md).

![Original threshold study](visual/threshold-study.svg)

The earlier study is original vector art, not gameplay or a reconstruction of the inspiration image. It is a non-canonical interior composition and does not establish the landscape type. The next visual study should test the landscape-dominated framing below.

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

- Use massive geometric silhouettes, stepped or rugged profiles, deep recesses, offset forms and long planes where appropriate. Structural fins and light seams are optional test motifs, not evidence of a particular civilization, material, location or setting.
- Large forms first, small detail second. The looming background is emotionally dominant, not decoration. One major compositional gesture per slice; let silence, mass and negative space carry mood.
- Test cool matte surfaces and soft volumetric haze; no canonical material palette yet. No gratuitous grunge, chromatic aberration, scanlines or heavy bloom.
- Depth: four compositional planes: readable playable foreground, near masses, far monumental silhouettes, and atmospheric horizon. Keep scenery replaceable independently of collision. Parallax is subtle and must not obscure the collision plane.
- Light: soft shafts and reflected pools, selective emissive seams, distant openings. Avoid full-screen gradients that erase gameplay contrast. Real lighting where useful; stylized layered shading is acceptable if it looks coherent.

## Camera and character

Side-on 2D gameplay; optional 2.5D-looking scenery, no perspective-dependent collision. Use a stable 16:9 design viewport with aspect-aware framing; don't stretch geometry. As a test composition, aim for the player and route in the lower 15–25% of the frame during ordinary grounded traversal, with the upper space dominated by immense looming forms. This is a framing target, not a rigid constraint during jumps or accessibility adjustments. Camera follows gently with look-ahead, never hides the next landing. Initial placeholder figure about 4–6% of viewport height: distinct, readable silhouette with no identity, occupation, costume lore or backstory. Avoid reproducing the reference figure.

## Motion and interface

Movement animation prioritizes anticipation, contact and smooth transitions; short restrained landing particles, no screen shake by default. Collision surfaces are crisp, backgrounds soft. Title screen is a composed atmospheric scene with simple vertical menu; pause/settings separate from gameplay. Use a clean sans-serif and restrained mono micro-labels only where functional. HUD hidden unless needed for a prompt; no dashboard, inventory panel or debug overlay in normal play. Readable controls and reduced-motion option at polish stage.

## Differentiation policy

Inspiration is the abstract grammar of scale, layered depth, muted blue atmosphere and geometric silhouette. Do not trace, sample, crop or ship the moodboard image; do not reproduce its exact layout, skyline, character, lighting arrangement, unique iconography or audio. Build independent room compositions and original assets. Reference source is unidentified, so no claim of license or title. Store descriptive provenance only; do not commit the screenshot. Generic high-level style traits are not an originality guarantee; check the evolving game against recognizable works before naming or release.

## Visual review gate

Actual screenshots of the first playable room at normal and small window sizes; verify silhouette, landing readability, camera, hierarchy, and mood. Provide a side-by-side original variation only if needed. Owner evaluates the room itself, not a screenshot search or code-only rendering test.
