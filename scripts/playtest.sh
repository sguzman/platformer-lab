#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# mkShell activates pkg-config setup hooks and SDL2's development output.
exec nix develop --impure --file shell.nix --command bash -c '
  set -euo pipefail
  pkg-config --modversion sdl2
  pkg-config --cflags --libs sdl2
  if ! bash scripts/render-audio.sh; then echo "Optional soundtrack render failed" >&2; fi
  cargo run --locked --features native --bin platformer-lab -- "$@"
' play "$@"
