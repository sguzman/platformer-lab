# Tooling

Rust first; native Linux target, no npm. The owner maintains [nix-pilot](https://github.com/sguzman/nix-pilot) as the development tool cache. Verified nix-pilot main e8c527c38d5464ae0e66f64dca7f2c6bf0150924 declares release-26.11 and locks nixpkgs to 8ffbc60b79e394393670d18a3c9a6b3d72aac6eb, with Rust 1.99.1 and graphics packages including raylib, GLFW, SDL3 and software Mesa. That hash is a nixpkgs commit, not a nix-pilot commit.

The reference headless test command is `cargo test --locked`. Initial CI runs dependency-free Rust on the hosted runner, not a claim of local Nix or Forge verification. No Nix shell command is supplied yet; at P01 provide one small launch/test script using the verified owner's pinned toolchain and graphics packages. Reuse caches, avoid system modifications or driver changes. Keep Cargo compatibility; test Forge when the actual graphical executable exists. Renderer and audio dependencies are not selected yet.
