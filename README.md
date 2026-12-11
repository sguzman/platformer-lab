# Platformer Lab

A small game-development laboratory for a deeply atmospheric geometric 2D platformer. This is the repository name, not the eventual game's title.

**Core promise:** move, jump, land, reach the next space. Bold color-led levels, magnificent scenic backdrops, brooding audio and the contrast of secure communal warmth should make that simple experience memorable. Story and landscape type are deliberately unfinished; prototypes are non-canonical.

The first milestone is one playable room. No combat, inventory, economy, crafting, skill tree, lore encyclopedia or large content pipeline is authorized.

![Original visual study — not gameplay](docs/visual/threshold-study.svg)

*An original vector composition to communicate the proposed visual language, not a screenshot or final art.*

## Start here

- [Project charter and scope](docs/CHARTER.md)
- [Opening production plan](docs/OPENING_PRODUCTION.md)
- [Narrative architecture](docs/NARRATIVE_ARCHITECTURE.md)
- [Narrative and setting — intentionally unfinished](docs/NARRATIVE_STATUS.md)
- [Creative direction — monumentality and refuge](docs/CREATIVE_DIRECTION.md)
- [Experience structure and sensory studies](docs/EXPERIENCE_DIRECTION.md)
- [Visual identity](docs/VISUAL_IDENTITY.md)
- [Audio identity](docs/AUDIO_IDENTITY.md)
- [Campaigns and acceptance gates](docs/ROADMAP.md)
- [Current project state](PROJECT_STATE.md)
- [Asset rights and provenance](assets/PROVENANCE.md)

## Development

Rust, a dependency-free movement core and optional SDL2 native test room. Native Linux first. No general-purpose engine or audio backend commitment.

```sh
cargo test --locked
```

Use the pinned development environment in [tooling notes](docs/TOOLING.md) when working locally. The headless core runs without SDL2; the native prototype is launched with `bash scripts/playtest.sh` (Nix, verified on the owner's desktop). A/D or arrows to move, Space to jump, R to reset, Escape to pause/back. Menus support keyboard, mouse and SDL controller input. Audio levels persist in the local platformer-lab configuration. Prototype art and geometry are non-canonical. CI validates both paths.

## License

Original repository material is licensed under the [Permissive Commercial License (PCL), Version 1.0 — Draft 2](LICENSE). Third-party assets retain their own licenses and are tracked separately.

## First slice review

The first room has passed its automated technical gate ([CI 48703336290](https://github.com/sguzman/platformer-lab/actions/runs/48703336290)). See [one consolidated playtest](docs/PLAYTEST.md), [actual gameplay captures](docs/evidence/p02-pass2/README.md) and [menu captures](docs/evidence/p04/README.md). Owner desktop launch and traversal passed; the reported background audio defect was fixed and retested. The pre-story creative direction is now formalized. The next bounded P06–P11 opening study is approved; final art, canon and later content remain reserved.
