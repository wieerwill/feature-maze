#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

archive="$repo_root/dist/itchio-release.zip"
archive_tmp="$archive.tmp"
mkdir -p "$repo_root/dist" "$repo_root/target"
rm -f "$archive" "$archive_tmp"
stage="$(mktemp -d "$repo_root/target/itchio-release.XXXXXX")"
trap 'rm -rf "$stage"; rm -f "$archive_tmp"' EXIT

expected_bindgen="$(python3 -c 'import tomllib; lock = tomllib.load(open("Cargo.lock", "rb")); print(next(p["version"] for p in lock["package"] if p["name"] == "wasm-bindgen"))')"
actual_bindgen="$(wasm-bindgen --version | awk '{ print $2 }')"
if [[ "$actual_bindgen" != "$expected_bindgen" ]]; then
  printf 'wasm-bindgen CLI %s does not match Cargo.lock version %s\n' "$actual_bindgen" "$expected_bindgen" >&2
  exit 1
fi

cargo build --release --locked --no-default-features --target wasm32-unknown-unknown
wasm-bindgen \
  --target web \
  --out-name bevy_nix_template \
  --no-typescript \
  --out-dir "$stage" \
  target/wasm32-unknown-unknown/release/bevy-nix-template.wasm

cp index.html ASSET-CREDITS.txt "$stage/"
mkdir -p \
  "$stage/assets/audio" \
  "$stage/assets/levels" \
  "$stage/assets/shaders" \
  "$stage/assets/tiles" \
  "$stage/assets/tilesets/doors" \
  "$stage/assets/tilesets/terrain"
cp assets/audio/forest_frolic_loop.ogg "$stage/assets/audio/"
cp assets/levels/*.tmx "$stage/assets/levels/"
cp assets/shaders/terrain_blend.wesl "$stage/assets/shaders/"
cp assets/tiles/*.png assets/tiles/terrain-registry.tsv "$stage/assets/tiles/"
cp assets/ancient-courtyard-001.png assets/player-characters.png "$stage/assets/"
cp \
  assets/tilesets/LICENSE-CC0.txt \
  assets/tilesets/ancient-courtyard-001.tsx \
  assets/tilesets/sokoban-32.png \
  assets/tilesets/sokoban-32.tsx \
  "$stage/assets/tilesets/"
cp assets/tilesets/doors/*.png "$stage/assets/tilesets/doors/"
cp \
  assets/tilesets/terrain/terrain-brush-32.png \
  assets/tilesets/terrain/terrain-brush.tsx \
  "$stage/assets/tilesets/terrain/"

python3 scripts/validate-itchio-release.py "$stage"
(cd "$stage" && zip -X -q -r "$archive_tmp" *)
python3 scripts/validate-itchio-release.py "$archive_tmp"
mv "$archive_tmp" "$archive"
python3 scripts/validate-itchio-release.py "$archive" --report
