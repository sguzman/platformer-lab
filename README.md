# Platformer Lab

A small game-development laboratory for a deeply atmospheric geometric 2D platformer. This is the repository name, not the eventual game's title.

**Core promise:** move, jump, land, reach the next space. The looming landscape, lighting and sound should make that simple experience memorable. Story and landscape type are deliberately unfinished; prototypes are non-canonical.

The first milestone is one playable room. No combat, inventory, economy, crafting, skill tree, lore encyclopedia or large content pipeline is authorized.

![Original visual study — not gameplay](docs/visual/threshold-study.svg)

*An original vector composition to communicate the proposed visual language, not a screenshot or final art.*

## Start here

- [Project charter and scope](docs/CHARTER.md)
- [Narrative and setting — intentionally unfinished](docs/NARRATIVE_STATUS.md)
- [Visual identity](docs/VISUAL_IDENTITY.md)
- [Audio identity](docs/AUDIO_IDENTITY.md)
- [Campaigns and acceptance gates](docs/ROADMAP.md)
- [Current project state](PROJECT_STATE.md)
- [Asset rights and provenance](assets/PROVENANCE.md)

## Development

Rust, a dependency-free movement experiment, native Linux first. Renderer and audio backend selection is deferred to the first playable room; no engine commitment yet.

```sh
cargo test --locked
```

Use the pinned development environment in [tooling notes](docs/TOOLING.md) when working locally. This initial crate is headless, not a game executable. CI validates the bootstrap on push.

## License

Original repository material is licensed under the [Permissive Commercial License (PCL), Version 1.0 — Draft 2](LICENSE). Third-party assets retain their own licenses and are tracked separately.
