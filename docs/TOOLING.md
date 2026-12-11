# Tooling

Rust first; native Linux target, no npm. The owner maintains [nix-pilot](https://github.com/sguzman/nix-pilot) as the development tool cache. Verified nix-pilot main e8c527c38d5464ae0e66f64dca7f2c6bf0150924 declares release-26.11 and locks nixpkgs to 8ffbc60b79e394393670d18a3c9a6b3d72aac6eb, with Rust 1.99.1 and graphics packages including raylib, GLFW, SDL3 and software Mesa. That hash is a nixpkgs commit, not a nix-pilot commit.

The reference headless test command is `cargo test --locked`. Initial CI runs dependency-free Rust on the hosted runner, not a claim of local Nix or Forge verification. No Nix shell command is supplied yet; at P01 provide one small launch/test script using the verified owner's pinned toolchain and graphics packages. Reuse caches, avoid system modifications or driver changes. Keep Cargo compatibility; test Forge when the actual graphical executable exists. Renderer and audio dependencies are not selected yet.

## P01 native adapter
SDL2 system library via pkg-config; a small C shim is compiled by build.rs only for the optional native feature. Rust core has no registry dependencies. Hosted CI uses libsdl2-dev and Xvfb. Pinned Nix launch: `bash scripts/playtest.sh` (not yet host-tested). No driver changes; accelerated SDL renderer with software fallback. Native compile, deterministic route and keyboard smoke pending. SDL2 is a provisional backend; no audio/controller integration yet. Cargo fmt gate temporarily omitted for newly authored modules because local rustfmt is unavailable; next iteration restore gate and format using actual toolchain output. Forge evaluation remains pending.

P01 CI 48682399880 passed hosted native and headless paths. Formatting diff is emitted as advisory in the next run to enable correction without local rustfmt. Local Nix/Forge and controller remain unverified.

P02 run 48696845543 passed; exact CI rustfmt output restored and strict formatting gate re-enabled. New gate execution pending.

## Owner launch correction
The first actual host launch generated both WAVs successfully but failed at `pkg-config --cflags sdl2`. The previous `nix shell` provided executable packages without the mkShell build-input setup hooks. Replaced it with pinned `nix develop --impure --file shell.nix`, SDL2 as build input and pkg-config as native build input. Added preflight and build-script stderr diagnostics. No system changes. Host retry pending.
