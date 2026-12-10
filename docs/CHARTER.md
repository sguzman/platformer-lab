# Project charter

## Owner-approved direction

A simpler platformer experiment, preserving the slick Technical Modernism of earlier game work but replacing complex management systems with immediately understandable physical play. Geometric industrial/modernist environments, profound moody atmosphere, and restrained ambient/lo-fi audio. The source of inspiration was the top-right blue-toned architectural platformer panel in a web-image moodboard; exact identity is unresolved. Inspiration is aesthetic, not an instruction to replicate its scene or assets.

Platformer Lab is a working repository name. Final product name, setting, narrative and release model are undecided.

## Design pillars

1. **Readable movement.** Run, jump, land. The player understands the objective and receives immediate physical feedback.
2. **Geometry as atmosphere.** Massive simple forms, negative space, architectural repetition, depth and a tiny moving figure.
3. **Quiet tension.** Sparse light and deliberately composed sound, not horror, constant noise or visual clutter.
4. **Small complete increments.** A beautiful single playable room before adding another. Each proposed mechanic must have a concrete reason to exist.

## First playable slice

One original side-view room with a starting position, a short traversal route, a few jumps of different lengths, one safe checkpoint/reset and a clearly readable exit. Keyboard and controller are targets. Move left/right, jump, reset; no combat or hazards beyond a fall/reset in the first slice. Initial goal is reach the illuminated exit. A real title menu, pause/resume and simple settings are included in the first polished slice, rather than dropping the player into a debug dashboard. No required manual to understand movement.

The headless bootstrap is not this slice. The room must become playable and then receive owner feedback. Scope increases only with owner approval after that.

## Explicit non-goals

Economy simulation, crafting, equipment, stats, skill trees, extensive narrative, procedural generation, multiplayer, combat, complex AI, quests, collectibles, achievements, elaborate save systems and general-purpose engine tooling. These are not backlog commitments. No need to decide them now.

## Acceptance

Owner can understand controls and goal immediately, move around without confusion, and assess whether the scene and sound achieve the intended mood. Automated tests cover predictable movement and collision, not subjective feel. If the room fails creatively, improve or replace that room instead of creating more systems.
