#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
pin=github:NixOS/nixpkgs/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb
exec nix shell "$pin#rustPackages_1_99.rustc" "$pin#rustPackages_1_99.cargo" "$pin#gcc" "$pin#binutils" "$pin#pkg-config" "$pin#SDL2" --command bash -c '
  set -euo pipefail
  if ! bash scripts/render-audio.sh; then echo "Optional soundtrack render failed" >&2; fi
  cargo run --locked --features native --bin platformer-lab "$@"
' play "$@"
