#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

if ! command -v identify >/dev/null 2>&1; then
  printf 'ImageMagick is required. Run this script in the Nix assets shell.\n' >&2
  exit 1
fi

expected_files=(
  bog-mud-001.png
  brown-leaf-litter-001.png
  clear-shallow-water-001.png
  clover-ground-001.png
  damp-emerald-lichen-001.png
  grass-to-dirt-001.png
  loamy-garden-earth-001.png
  mossy-bog-mat-001.png
  mossy-meadow-grass-001.png
  shadowed-grass-001.png
)

expected="$(printf '%s\n' "${expected_files[@]}")"
actual="$(find assets/tiles -maxdepth 1 -type f -name '*.png' -print | sed 's#^assets/tiles/##' | sort)"

if [[ "$actual" != "$expected" ]]; then
  printf 'Texture inventory mismatch. Expected:\n%s\nFound:\n%s\n' "$expected" "$actual" >&2
  exit 1
fi

for name in "${expected_files[@]}"; do
  path="assets/tiles/$name"
  metadata="$(identify -regard-warnings -format '%m|%w|%h|%z|%[colorspace]|%[channels]' "$path")"
  IFS='|' read -r format width height bit_depth colorspace channels <<< "$metadata"
  opaque="$(identify -regard-warnings -format '%[opaque]' "$path")"
  expected_channels=srgb

  if [[ "$name" == clear-shallow-water-001.png ]]; then
    expected_channels=srgba
  fi

  if [[ "$format" != PNG || "$width" != 1024 || "$height" != 1024 || "$bit_depth" != 8 || "$colorspace" != sRGB || "$channels" != "$expected_channels"* || "$opaque" != True ]]; then
    printf 'Invalid texture metadata: %s (%s)\n' "$name" "$metadata" >&2
    exit 1
  fi

  printf 'PASS %s: %s %sx%s, %s-bit sRGB %s, opaque\n' "$name" "$format" "$width" "$height" "$bit_depth" "$expected_channels"
done
