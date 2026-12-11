# Project charter

## Owner-approved direction

A simpler platformer experiment, preserving the slick Technical Modernism of earlier game work but replacing complex management systems with immediately understandable physical play. Geometric modernist composition, immense and oppressive landscape scale, bold dominant-color-led levels, magnificent large-monitor vistas, and music spanning lo-fi ambient to brooding pressure. Contrast this with genuine warmth, security and cozy communal coexistence. Intermediate refuge/save/launch spaces are candidate functions, not committed mechanics. See [creative direction](CREATIVE_DIRECTION.md). No specific landscape type is selected. The source of inspiration was the top-right blue-toned architectural platformer panel in a web-image moodboard; exact identity is unresolved. Inspiration is aesthetic, not an instruction to replicate its scene or assets.

Platformer Lab is a working repository name. Final product name and release model are undecided. **Story, setting and landscape type are intentionally unfinished and reserved for the owner.** See [narrative reservation](NARRATIVE_STATUS.md). Do not invent canon or block the playable slice on it.

## Design pillars

1. **Readable movement.** Run, jump, land. The player understands the objective and receives immediate physical feedback.
2. **Landscape as atmosphere.** A tiny moving figure near the bottom of a frame dominated by looming masses, layered depth and vast negative space. Natural, architectural or abstract test forms are interchangeable and non-canonical.
3. **Exposure and warmth.** Haunting scale and sustained tonal pressure contrast with genuine safety, softer sound and intimate interaction. Neither emotional mode is a fixed story premise.
4. **Color-led vistas.** Distinct dominant color per traversal level, beautiful large-display backdrop composition and legible foreground.
5. **Small complete increments.** A beautiful single playable room before adding another. Each proposed mechanic must have a concrete reason to exist.

## First playable slice

One original side-view room with a starting position, a short traversal route, a few jumps of different lengths, one safe checkpoint/reset and a clearly readable exit. Keyboard and controller are targets. Move left/right, jump, reset; no combat or hazards beyond a fall/reset in the first slice. Initial goal is reach the illuminated exit. A real title menu, pause/resume and simple settings are included in the first polished slice, rather than dropping the player into a debug dashboard. No required manual to understand movement.

The headless bootstrap is not this slice. The room must become playable and then receive owner feedback. Scope increases only with owner approval after that.

## Explicit non-goals

Economy simulation, crafting, equipment, stats, skill trees, extensive narrative, procedural generation, multiplayer, combat, complex AI, quests, collectibles, achievements, elaborate save systems (simple refuge saving is a future candidate only) and general-purpose engine tooling. These are not backlog commitments. No need to decide them now.

## Acceptance

Owner can understand controls and goal immediately, move around without confusion, and assess whether the scene and sound achieve the intended mood. Automated tests cover predictable movement and collision, not subjective feel. If the room fails creatively, improve or replace that room instead of creating more systems.

## Next bounded milestone (2026-12-11)
Following completion of the first technical slice and creative documentation, owner authorized P06–P11 through an opening vertical slice. See [opening production](OPENING_PRODUCTION.md) and [narrative architecture](NARRATIVE_ARCHITECTURE.md). One provisional refuge, one traversal segment, minimal interaction, useful tool study and return benefit are in scope. All prior non-goals remain except these explicitly bounded experiments; no combat, broad inventory, economy, crafting, final lore or later acts.
