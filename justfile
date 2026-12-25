set shell := ["bash", "-euo", "pipefail", "-c"]

default:
  @just --list

run:
  cargo run

# Start at a production level by number (e.g. just level 3).
level $NUMBER:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ ! "$NUMBER" =~ ^[0-9]{1,3}$ ]]; then
      echo "Usage: just level NUMBER (e.g. just level 3)" >&2
      exit 1
    fi
    printf -v map 'levels/level-%03d.tmx' "$((10#$NUMBER))"
    if [[ ! -f "assets/$map" ]]; then
      echo "Level not found: assets/$map" >&2
      exit 1
    fi
    FEATURE_LABYRINTH_LEVEL="$map" cargo run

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
  @./scripts/build-wasm-release.sh

release-native:
  cargo build --release --no-default-features --locked

release-preview:
    #!/usr/bin/env bash
    set -euo pipefail
    archive="dist/itchio-release.zip"
    preview_dir="target/itchio-preview"
    if [[ ! -f "$archive" ]]; then
      echo "Run just release before previewing the browser build." >&2
      exit 1
    fi
    rm -rf "$preview_dir"
    mkdir -p "$preview_dir"
    unzip -q "$archive" -d "$preview_dir"
    echo "Serving packaged release at http://127.0.0.1:8001"
    exec python3 -m http.server 8001 --bind 127.0.0.1 --directory "$preview_dir"

context:
  ./ai/scripts/build-context.sh

terrain-tiles:
    #!/usr/bin/env bash
    set -euo pipefail
    output_dir="assets/tilesets/terrain"
    mkdir -p "$output_dir/previews"
    temp_dir="$(mktemp -d)"
    trap 'rm -rf "$temp_dir"' EXIT
    brush_tiles=()
    terrain_ids=()
    terrain_labels=()
    terrain_colors=()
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
      case "$terrain_id" in
        grass) terrain_label="Grass"; brush_color="#79bd5f" ;;
        mossy_grass) terrain_label="Mossy Grass"; brush_color="#73955b" ;;
        dark_grass) terrain_label="Dark Grass"; brush_color="#4b633e" ;;
        mud) terrain_label="Mud"; brush_color="#8b664a" ;;
        water) terrain_label="Water"; brush_color="#5b9fd2" ;;
        dirt) terrain_label="Dirt"; brush_color="#a27b50" ;;
        bog) terrain_label="Bog"; brush_color="#78894d" ;;
        leaf_litter) terrain_label="Leaf Litter"; brush_color="#a4623e" ;;
        lichen) terrain_label="Lichen"; brush_color="#5f9a78" ;;
        mixed_ground) terrain_label="Mixed Ground"; brush_color="#899452" ;;
        *) printf 'No Tiled terrain palette color for %s\n' "$terrain_id" >&2; exit 1 ;;
      esac
      terrain_ids+=("$terrain_id")
      terrain_labels+=("$terrain_label")
      terrain_colors+=("$brush_color")
      magick "$source" -crop 32x32+0+0 +repage "$temp_dir/$terrain_id.png"
      brush_tiles+=("$temp_dir/$terrain_id.png")
    done < assets/tiles/terrain-registry.tsv
    terrain_count=${#brush_tiles[@]}
    columns=5
    rows=$(((terrain_count + columns - 1) / columns))
    magick montage "${brush_tiles[@]}" -tile "${columns}x${rows}" -geometry 32x32+0+0 -background none "$output_dir/terrain-brush-32.png"
    cat > "$output_dir/terrain-brush.tsx" <<EOF
    <?xml version="1.0" encoding="UTF-8"?>
    <tileset version="1.10" tiledversion="1.12.2" name="terrain-brush" tilewidth="32" tileheight="32" tilecount="$terrain_count" columns="$columns">
     <image source="terrain-brush-32.png" width="$((columns * 32))" height="$((rows * 32))"/>
    EOF
    for index in "${!terrain_ids[@]}"; do
      cat >> "$output_dir/terrain-brush.tsx" <<EOF
      <tile id="$index">
       <properties><property name="terrain_id" type="string" value="${terrain_ids[$index]}"/></properties>
      </tile>
    EOF
    done
    cat >> "$output_dir/terrain-brush.tsx" <<'EOF'
     <wangsets>
      <wangset name="Ground Terrain" type="corner" tile="0">
    EOF
    for index in "${!terrain_ids[@]}"; do
      cat >> "$output_dir/terrain-brush.tsx" <<EOF
       <wangcolor name="${terrain_labels[$index]}" color="${terrain_colors[$index]}" tile="$index" probability="1"/>
    EOF
    done
    for index in "${!terrain_ids[@]}"; do
      wang_index=$((index + 1))
      wang_id="0,$wang_index,0,$wang_index,0,$wang_index,0,$wang_index"
      printf '    <wangtile tileid="%s" wangid="%s"/>\n' "$index" "$wang_id" >> "$output_dir/terrain-brush.tsx"
    done
    cat >> "$output_dir/terrain-brush.tsx" <<'EOF'
      </wangset>
     </wangsets>
    </tileset>
    EOF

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
    tiled --quit "$output_dir"/*.tsx assets/levels/level-001.tmx assets/fixtures/terrain-junctions.tmx
    result_file="$temp_dir/terrain-paint-check"
    tiled --evaluate ai/scripts/verify-tiled-terrain.js assets/levels/level-001.tmx assets/tiles/terrain-registry.tsv "$result_file"
    test "$(cat "$result_file")" = "PASS"

courtyard-tiles-check:
    #!/usr/bin/env bash
    set -euo pipefail
    atlas="assets/tilesets/ancient-courtyard-001.tsx"
    image="assets/ancient-courtyard-001.png"
    grep -Fq 'tilewidth="32" tileheight="32" tilecount="1024" columns="32"' "$atlas"
    grep -Fq '<image source="../ancient-courtyard-001.png" width="1024" height="1024"/>' "$atlas"
    metadata="$(identify -regard-warnings -format '%m|%w|%h' "$image")"
    if [[ "$metadata" != "PNG|1024|1024" ]]; then
      printf 'Invalid courtyard atlas image: %s\n' "$metadata" >&2
      exit 1
    fi
    for level in assets/levels/level-*.tmx; do
      first_gid=105
      if [[ "$level" == "assets/levels/level-001.tmx" ]]; then
        first_gid=115
      fi
      expected="<tileset firstgid=\"$first_gid\" source=\"../tilesets/ancient-courtyard-001.tsx\"/>"
      if ! grep -Fq "$expected" "$level"; then
        printf 'Missing courtyard tileset or unexpected firstgid in %s\n' "$level" >&2
        exit 1
      fi
      duplicate_gids="$(grep -o 'firstgid="[0-9]*"' "$level" | sort | uniq -d)"
      if [[ -n "$duplicate_gids" ]]; then
        printf 'Overlapping tileset global IDs in %s: %s\n' "$level" "$duplicate_gids" >&2
        exit 1
      fi
    done
    tiled --quit "$atlas" assets/levels/level-*.tmx

terrain-preview MAP="fixtures/level-schema.tmx":
    FEATURE_LABYRINTH_LEVEL="{{MAP}}" cargo run

door-preview MAP="fixtures/doors.tmx":
  FEATURE_LABYRINTH_LEVEL="{{MAP}}" cargo run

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
