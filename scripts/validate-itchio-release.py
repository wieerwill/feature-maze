import argparse
import posixpath
import re
import sys
import zipfile
from pathlib import Path, PurePosixPath
from xml.etree import ElementTree


MAX_FILES = 1000
MAX_PATH_LENGTH = 240
MAX_FILE_SIZE = 200 * 1024 * 1024
MAX_EXTRACTED_SIZE = 500 * 1024 * 1024
REQUIRED_FILES = {
    "index.html",
    "ASSET-CREDITS.txt",
    "bevy_nix_template.js",
    "bevy_nix_template_bg.wasm",
    "assets/audio/forest_frolic_loop.ogg",
    "assets/audio/dirty_shoes_blues.ogg",
    "assets/audio/breath.ogg",
    "assets/audio/make_love.ogg",
    "assets/audio/sfx/CREDITS.md",
    "assets/audio/sfx/Complete.ogg",
    "assets/audio/sfx/Fire 3 - Rpg.ogg",
    "assets/audio/sfx/Heavy glass break 1.ogg",
    "assets/audio/sfx/Magic Enchantment.ogg",
    "assets/audio/sfx/Ping Sound Ricochet.ogg",
    "assets/audio/sfx/Power down - Rpg.ogg",
    "assets/audio/sfx/Soft Magic Spell Cast Whoosh (Fantasy RPG).ogg",
    "assets/audio/sfx/UI Button Click.ogg",
    "assets/ancient-courtyard-001.png",
    "assets/player-characters.png",
    "assets/shaders/terrain_blend.wesl",
    "assets/tiles/terrain-registry.tsv",
    "assets/tilesets/LICENSE-CC0.txt",
    "assets/tilesets/ancient-courtyard-001.tsx",
    "assets/tilesets/sokoban-32.png",
    "assets/tilesets/sokoban-32.tsx",
    "assets/tilesets/terrain/terrain-brush-32.png",
    "assets/tilesets/terrain/terrain-brush.tsx",
    "assets/tilesets/doors/button-pressed.png",
    "assets/tilesets/doors/button-unpressed.png",
    "assets/tilesets/doors/door-blue-closed.png",
    "assets/tilesets/doors/door-red-closed.png",
}
REQUIRED_MAPS = {f"assets/levels/level-{level:03}.tmx" for level in range(1, 5)}


def load_files(source):
    source = Path(source)
    if source.is_dir():
        return {
            path.relative_to(source).as_posix(): path.read_bytes()
            for path in source.rglob("*")
            if path.is_file()
        }
    with zipfile.ZipFile(source) as archive:
        return {
            entry.filename: archive.read(entry)
            for entry in archive.infolist()
            if not entry.is_dir()
        }


def safe_asset_path(base, reference):
    if reference.startswith(("/", "\\")) or "\\" in reference:
        raise ValueError(f"resource path is not relative: {reference}")
    resolved = posixpath.normpath(posixpath.join(posixpath.dirname(base), reference))
    if resolved == ".." or resolved.startswith("../"):
        raise ValueError(f"resource path escapes the release: {base} -> {reference}")
    return resolved


def validate_references(files):
    pending = list(REQUIRED_MAPS)
    visited = set()
    while pending:
        path = pending.pop()
        if path in visited:
            continue
        visited.add(path)
        try:
            root = ElementTree.fromstring(files[path])
        except KeyError:
            raise ValueError(f"missing Tiled map or tileset: {path}") from None
        except ElementTree.ParseError as error:
            raise ValueError(f"invalid Tiled XML in {path}: {error}") from error

        for element in root.iter():
            if element.tag == "property" and element.get("name") == "music":
                reference = element.get("value", "")
                dependency = safe_asset_path("assets/level.tmx", reference)
                if dependency not in files:
                    raise ValueError(f"missing case-sensitive music asset: {path} -> {dependency}")
            reference = element.get("source")
            if not reference:
                continue
            dependency = safe_asset_path(path, reference)
            if dependency not in files:
                raise ValueError(f"missing case-sensitive Tiled dependency: {path} -> {dependency}")
            if dependency.endswith((".tmx", ".tsx")):
                pending.append(dependency)


def validate(source, report):
    files = load_files(source)
    names = set(files)
    missing = sorted((REQUIRED_FILES | REQUIRED_MAPS) - names)
    if missing:
        raise ValueError("missing required release files: " + ", ".join(missing))
    if any(path.startswith("assets/fixtures/") for path in names):
        raise ValueError("test fixtures must not be included in the release")
    if any(path.startswith(".git/") or "/.git/" in path for path in names):
        raise ValueError("Git metadata must not be included in the release")
    if not any(path.endswith(".wasm") for path in names):
        raise ValueError("release archive contains no WebAssembly module")
    for line in files["assets/tiles/terrain-registry.tsv"].decode("utf-8").splitlines()[1:]:
        fields = line.split("\t")
        if len(fields) != 2 or f"assets/{fields[1]}" not in names:
            raise ValueError(f"terrain registry references a missing texture: {line}")

    for name in names:
        path = PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts or "\\" in name:
            raise ValueError(f"unsafe archive path: {name}")
        if len(name) > MAX_PATH_LENGTH:
            raise ValueError(f"archive path exceeds {MAX_PATH_LENGTH} characters: {name}")

    if len(files) > MAX_FILES:
        raise ValueError(f"release contains {len(files)} files; itch.io limit is {MAX_FILES}")
    extracted_size = sum(len(data) for data in files.values())
    if extracted_size > MAX_EXTRACTED_SIZE:
        raise ValueError(f"release extracts to {extracted_size} bytes; itch.io limit is {MAX_EXTRACTED_SIZE}")
    for name, data in files.items():
        if len(data) > MAX_FILE_SIZE:
            raise ValueError(f"file exceeds itch.io's {MAX_FILE_SIZE}-byte limit: {name}")

    html = files["index.html"].decode("utf-8")
    if re.search(r"(?:src|href)=[\"'](?:https?:)?//", html, re.IGNORECASE):
        raise ValueError("index.html must not load JavaScript, assets or services from external URLs")
    validate_references(files)

    if report:
        archive_size = Path(source).stat().st_size if Path(source).is_file() else 0
        print(f"Release archive: {Path(source).resolve()}")
        print(f"Archive size: {archive_size} bytes")
        print(f"Extracted size: {extracted_size} bytes")
        print(f"File count: {len(files)}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("source", help="release staging directory or ZIP archive")
    parser.add_argument("--report", action="store_true", help="print final archive statistics")
    args = parser.parse_args()
    try:
        validate(args.source, args.report)
    except (OSError, ValueError, zipfile.BadZipFile) as error:
        print(f"Release validation failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
