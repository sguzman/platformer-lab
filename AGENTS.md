# Working rules

Read PROJECT_STATE.md, docs/CHARTER.md, docs/ROADMAP.md docs/CREATIVE_DIRECTION.md, docs/EXPERIENCE_DIRECTION.md and the identity documents before continuing. Resume the next unfinished gate. Keep the game understandable to its owner; playability and atmosphere outweigh the number of systems.

- Rust first, no npm. Keep the deterministic movement/collision code small and separate from rendering/audio. Prefer an existing lightweight native library over building a general-purpose engine; select after a focused spike. No abstract framework without a current need.
- Use the owner's pinned nix-pilot environment; see docs/TOOLING.md. Cargo is the reference test path; evaluate Forge when the playable build exists, recording actual compatibility and any fallback.
- Story, setting, landscape type and character identity are owner-reserved and unfinished. Read docs/NARRATIVE_STATUS.md. Do not invent lore, implied events, canon, landscape decisions or narrative prerequisites; use neutral, replaceable non-canonical studies.
- Preserve dominant-color-led levels, magnificent wide scenic backdrops and the exposure/refuge emotional contrast. Proposed palettes, refuge saving/launching and communal interactions are studies or candidate functions, not a level roster or implementation authorization. No canon follows from an aesthetic choice.
- Never grow mechanics, content or infrastructure beyond the approved milestone. No simulation, RPG systems or procedural world until explicitly authorized. A room with excellent movement and atmosphere is more valuable than a sprawling feature list.
- Visual/audio reference principles are approved direction, not final assets. Never reproduce the supplied inspiration screenshot, exact level composition, sprite, branding or soundtrack. Use original studies and license-verified assets. Do not copy assets from Compute Economy by default.
- Never claim aesthetic acceptance from CI. Batch a single playable-room review for movement, identity and sound. Explain controls in one short sentence. Use actual screenshots and playable audio, not mockups presented as runtime evidence.
- Commit evidence and update PROJECT_STATE.md each meaningful increment. No release, spending, repository visibility changes or publication beyond normal source commits without explicit approval. Compute Economy remains parked; read its license only.
