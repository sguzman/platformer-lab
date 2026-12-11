#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="${PL_AUDIO_DIR:-target/audio-studies}"
mkdir -p "$out"
hash=$(sha256sum research/audio/render.rs | cut -d ' ' -f 1)
names=(title traversal ambient brooding pressure refuge)
complete=true
for name in "${names[@]}"; do
    [[ -s "$out/$name-study.wav" ]] || complete=false
done
if $complete && [[ -f "$out/source.sha" && "$(cat "$out/source.sha")" == "$hash" ]]; then exit 0; fi
tmp=$(mktemp -d "$out/.render.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
rustc --edition=2024 -O research/audio/render.rs -o "$tmp/render"
"$tmp/render" "$tmp"
for name in "${names[@]}"; do mv "$tmp/$name-study.wav" "$out/"; done
printf '%s\n' "$hash" > "$tmp/source.sha"
mv "$tmp/source.sha" "$out/source.sha"
