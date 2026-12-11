# Pixel Art Game Rules

Use these rules when a project explicitly requests pixel-art visuals. They guide asset creation and presentation while keeping the starter template free of game-specific content until the user asks for it. Treat numeric examples as starting points, not universal requirements.

## Set a numeric art brief

Before creating or integrating assets, record:

- Internal render resolution and intended display scale
- Tile size, character height, and the pixel density shared by assets
- Palette size and color ramps for important materials
- Shared light direction and outline policy
- Layer order and parallax behavior
- Animation frame sizes, timing, and movement style
- Pixel font sizes and interface scale
- Visual traits to avoid, such as mixed pixel sizes, noisy shading, or soft alpha edges

Choose the canvas and asset density together. Example internal canvases include 320x180, 384x216, 480x270, and 640x360; tile sizes such as 8, 16, or 32 pixels can work when characters, props, and interface elements follow the same grid. Give important facial features enough pixels to read at the game's actual display size.

## 1. Keep one pixel grid

Use a consistent pixel density across tiles, characters, props, effects, and text. Avoid mixing large hard-edged pixels with fine detailed art unless the style deliberately explains the difference. Preserve the chosen grid when importing generated assets; do not shrink detailed art until it becomes uneven or unreadable.

## 2. Scale art crisply and move the camera deliberately

Render to a low-resolution target and upscale with nearest-neighbor filtering at an integer scale where possible. If the window size is not an integer multiple, choose a deliberate policy: letterbox, show more of the world, or use a tested sharp-bilinear filter. Avoid ordinary bilinear filtering, fractional nearest-neighbor scaling, and stretching the image to arbitrary dimensions.

Choose whether the camera follows the art pixel grid or moves smoothly in screen space. Keep that choice consistent. Fixed-step simulation can help make motion timing predictable; verify the result in motion as well as in still screenshots.

## 3. Use a controlled palette

Define a project palette and reusable ramps for common materials. A palette of 16 to 64 colors is one possible constraint, not a requirement. Keep important shapes readable by value and silhouette before relying on hue. Hue-shift shadows and highlights only when they support the chosen style.

Keep lighting, fades, particles, and other effects within the palette where practical. Use dithering sparingly, and attach its pattern to the world rather than the screen when it represents surface texture.

## 4. Make lighting and shading consistent

Choose a shared light direction, such as top-left, and cluster colors into clear shapes. Avoid noisy ramps, pillow shading, and outlining every object in black by default. Painted lighting is a good starting choice for authored scenes. If lighting is computed, use stepped falloff and map the result back to the palette. Avoid soft translucent overlays that conflict with crisp pixel clusters.

## 5. Organize depth into readable layers

Define a stable order for sky, far background, middle distance, playable layer, foreground, effects, and interface. Farther layers can use lower contrast and slower parallax. Keep the playable layer easiest to read. Foreground art must not hide walkable, climbable, or interactive areas. Keep interface elements fixed to the screen unless the design explicitly requires world-space UI.

## 6. Animate and move with the chosen pixel style

Use intentional poses, frame timing, and holds. Avoid generic sprite rotation or scaling when it breaks the pixel grid; redraw the needed views or use a pixel-aware transformation when appropriate. Keep particle colors within the palette and prefer discrete color steps over soft alpha fades. Decide whether characters and effects move on whole art pixels or smoothly in screen space, then keep the choice consistent. Smooth pixel art is valid when it is deliberate and coherent.

## 7. Clean generated art for the grid

Keep a stable style description and reference set for generated assets. Choose a resolution that suits the intended pixel density. When processing images into a grid, detect the actual cell size and grid origin instead of assuming them. Select representative cell colors without averaging away crisp clusters, map colors to the project palette, use hard transparency, and manually inspect the result.

Review related assets side by side at their in-game size. Correct mismatched pixel density, palette drift, edge noise, and unclear silhouettes before integration. Keep the original source available when conversion is destructive.

## 8. Verify visual rules in the running game

Check screenshots at native render size and intended display scale. Confirm consistent pixel blocks, expected palette usage, and readable player, hazards, and interactable objects in grayscale. Check that foreground art preserves playable space. Ask for an independent visual review when possible, then fix specific findings.

Treat the first working build as a blockout. Confirm scale, silhouettes, layer order, and camera behavior before spending time on detailed polish.

## Optional: sprite stacking

For a fixed-angle top-down style, stacked horizontal sprite slices can add height and allow consistent rotation or lifting. This requires multiple views and careful alignment. Use it only when the requested art direction benefits from it; it adds asset and rendering work and is not the default for the template.

## Source

Distilled from the user-provided article "How to Make Real Pixel Art Games with AI" by the Mopan Team (December 11, 2026). These rules are paraphrased and adapted for engine-neutral asset workflows and this Bevy template.
