set shell := ["bash", "-euo", "pipefail", "-c"]

default:
  @just --list

run:
  cargo run

watch:
  cargo watch -x run

check:
  cargo check

test:
  cargo test

nextest:
  cargo nextest run

lint:
  cargo fmt --all
  cargo clippy --workspace --all-targets --all-features -- -D warnings

release:
  cargo run --release --no-default-features

context:
  ./ai/scripts/build-context.sh

terrain-tiles:
    #!/usr/bin/env bash
    set -euo pipefail
    output_dir="assets/tilesets/terrain"
    mkdir -p "$output_dir/previews"
    while IFS=$'\t' read -r terrain_id asset_path; do
      [[ "$terrain_id" == "terrain_id" ]] && continue
      source="assets/$asset_path"
      metadata="$(identify -regard-warnings -format '%m|%w|%h' "$source")"
      IFS='|' read -r format width height <<< "$metadata"
      if [[ "$format" != PNG ]] || (( width % 32 != 0 || height % 32 != 0 )); then
        printf 'Invalid terrain atlas %s: %s\n' "$source" "$metadata" >&2
        exit 1
      fi
      columns=$((width / 32))
      tile_count=$((columns * height / 32))
      magick "$source" -filter point -resize 256x256 -strip "$output_dir/previews/$terrain_id.png"
      cat > "$output_dir/terrain-$terrain_id.tsx" <<EOF
    <?xml version="1.0" encoding="UTF-8"?>
    <tileset version="1.10" tiledversion="1.12.2" name="terrain-$terrain_id" tilewidth="32" tileheight="32" tilecount="$tile_count" columns="$columns">
     <properties>
      <property name="terrain_id" type="string" value="$terrain_id"/>
     </properties>
     <image source="../../$asset_path" width="$width" height="$height"/>
    </tileset>
    EOF
    done < assets/tiles/terrain-registry.tsv

terrain-tiles-check:
    #!/usr/bin/env bash
    set -euo pipefail
    output_dir="assets/tilesets/terrain"
    temp_dir="$(mktemp -d)"
    trap 'rm -rf "$temp_dir"' EXIT
    just terrain-tiles
    cp -R "$output_dir" "$temp_dir/first"
    just terrain-tiles
    diff -ru "$temp_dir/first" "$output_dir"
    tiled --quit "$output_dir"/*.tsx

ai-chat:
  ./ai/scripts/llama-chat.sh

ai-plan TASK:
  ./ai/scripts/llama-task.sh plan "{{TASK}}"

ai-fix TASK:
  ./ai/scripts/llama-task.sh fix "{{TASK}}"

ai-review TASK:
  ./ai/scripts/llama-task.sh review "{{TASK}}"

tree:
  tree -a -I target -I .git
