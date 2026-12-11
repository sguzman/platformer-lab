#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="${PL_AUDIO_DIR:-target/audio-studies}"
mkdir -p "$out"
hash=$(sha256sum research/audio/render.rs | cut -d ' ' -f 1)
if [[ -s "$out/title-study.wav" && -s "$out/traversal-study.wav" && -f "$out/source.sha" && "$(cat "$out/source.sha")" == "$hash" ]]; then exit 0; fi
tmp=$(mktemp -d "$out/.render.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
rustc --edition=2024 -O research/audio/render.rs -o "$tmp/render"
"$tmp/render" "$tmp"
mv "$tmp/title-study.wav" "$tmp/traversal-study.wav" "$out/"
printf '%s\n' "$hash" > "$tmp/source.sha"
mv "$tmp/source.sha" "$out/source.sha"
