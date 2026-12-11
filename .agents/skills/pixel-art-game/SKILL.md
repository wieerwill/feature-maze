---
name: pixel-art-game
description: Apply consistent pixel-art asset and presentation rules when the user requests pixel-art game work, including generated assets, rendering, animation, or visual review. Do not activate for unrelated game work or add gameplay to the starter without a request.
---

# Pixel Art Game Work

Use this skill only when the user asks for pixel-art visuals, assets, rendering, animation, or review. Keep the starter game-free unless the user explicitly requests game content.

## Workflow

1. Read the repository `AGENTS.md` and `docs/ai/pixel-art-game-rules.md`.
2. Before making assets or rendering changes, turn the user's art direction into a short numeric brief: render resolution and display scale, tile and character sizes, palette, lighting, layers, animation style, and fonts. Ask only for decisions that block the work; otherwise state reasonable choices in the result.
3. Keep asset density, palette, shading, lighting, layer order, and motion consistent with that brief. Treat the examples in the rules document as options rather than mandatory defaults.
4. For implementation-specific Bevy work, consult the repository's Bevy 0.20.1 source index and local documentation before using APIs. Do not invent API names.
5. Review the result at native render size and intended display scale. Check pixel consistency, palette use, grayscale readability, and whether foreground art obscures playable or interactive areas.
6. Report the brief, changed files, how to run the result, and the relevant manual visual checks.

The reference rules are in `docs/ai/pixel-art-game-rules.md`.
