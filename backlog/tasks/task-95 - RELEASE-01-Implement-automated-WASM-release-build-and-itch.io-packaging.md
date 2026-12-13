---
id: TASK-95
title: 'RELEASE-01: Implement automated WASM release build and itch.io packaging'
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-13T11:12:54Z'
updated_date: '2026-12-13T15:44:03Z'
labels:
  - release
  - wasm
  - itchio
  - build
  - packaging
  - nix
  - distribution
dependencies: []
references:
  - https://itch.io/docs/creators/html5
modified_files:
  - .gitignore
  - README.md
  - requirements.md
  - flake.nix
  - justfile
  - index.html
  - ASSET-CREDITS.txt
  - scripts/build-wasm-release.sh
  - scripts/validate-itchio-release.py
  - src/main.rs
  - src/input/lobby.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - src/world/terrain.rs
priority: high
ordinal: 94000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Implement a reproducible single-command release pipeline that compiles the complete Rust and Bevy game to WebAssembly and packages it into a self-contained ZIP archive ready for direct upload to itch.io as an HTML5 browser game. The archive must contain everything required to play the complete game without additional installations, external services, CDN dependencies, or separately hosted assets. WASM browser compatibility is a mandatory release requirement, not an optional feature.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A single just release command builds and packages the complete browser game.
- [x] #2 The release pipeline runs entirely within the existing Nix development environment.
- [x] #3 All required build dependencies and the WASM compilation target are provided through Nix.
- [x] #4 The existing native development workflow remains functional.
- [x] #5 The game compiles successfully for wasm32-unknown-unknown in release mode.
- [x] #6 JavaScript bindings and WebAssembly runtime files are generated automatically.
- [x] #7 The release pipeline produces dist/itchio-release.zip without manual file copying or packaging.
- [x] #8 The ZIP archive contains index.html directly at its root.
- [x] #9 The ZIP archive contains all required HTML, JavaScript, WASM and runtime asset files.
- [x] #10 All production maps, tilesets, terrain textures and transitively referenced assets are included.
- [x] #11 All required fonts, audio, shaders, sprites and runtime configuration files are included.
- [x] #12 Required third-party licenses and attribution files are included.
- [x] #13 The release contains no unnecessary source code, development tooling, Git metadata or test fixtures.
- [x] #14 All runtime resource paths are relative, case-correct and independent of the development machine.
- [x] #15 The game requires no external CDN, API, backend service or separately hosted assets.
- [x] #16 The game works when hosted under a nested URL path.
- [x] #17 The game works inside an iframe without requiring unsupported hosting configuration.
- [ ] #18 The game canvas scales correctly within the itch.io viewport and fullscreen mode.
- [x] #19 Browser loading and initialization failures produce understandable error messages.
- [x] #20 The complete release archive satisfies the current official itch.io HTML5 ZIP requirements.
- [x] #21 Archive validation automatically detects missing required files and packaging errors.
- [x] #22 A failed release build returns a non-zero exit status and does not expose a stale release archive.
- [x] #23 Repeated release builds do not include stale files from previous builds.
- [x] #24 A just release-preview command serves the packaged game locally.
- [x] #25 The extracted ZIP runs independently from the source repository when served over HTTP.
- [x] #26 Browser developer tools report no unresolved asset-loading errors or uncaught initialization exceptions.
- [ ] #27 Textured terrain, shaders and all production levels render correctly in the browser.
- [ ] #28 Two-player keyboard controls and supported gamepad configurations work in the browser.
- [ ] #29 Core gameplay mechanics, ability swapping, level progression and restart behavior remain functional.
- [ ] #30 Every production level can be completed using the packaged browser release.
- [ ] #31 The release is tested successfully in Chromium and Firefox.
- [x] #32 Safari compatibility is tested where available or explicitly documented as unverified.
- [x] #33 Archive size, extracted size, file count and final output path are reported after each successful release.
- [ ] #34 The actual ZIP archive is successfully uploaded to an itch.io draft or restricted project page and verified through browser gameplay.
- [x] #35 README.md documents the complete build, preview, packaging and upload workflow.
- [x] #36 requirements.md identifies WASM and itch.io distribution as mandatory release requirements.
- [x] #37 All required formatting, compilation, linting and automated tests pass.
- [x] #38 Actual build results, browser test results, archive validation and remaining limitations are recorded in Backlog.md.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Audit the existing Cargo configuration, Nix flake, Justfile, asset pipeline and pinned Bevy version for WebAssembly compatibility.
2. Identify native-only dependencies, APIs and features that prevent browser execution.
3. Resolve WASM compatibility issues while preserving native development and gameplay functionality.
4. Add the wasm32-unknown-unknown compilation target to the existing Nix development environment.
5. Provide all required build tools through Nix, including compatible versions of wasm-bindgen-cli, ZIP utilities and any required optimization or web bundling tools.
6. Ensure the wasm-bindgen CLI version matches the version required by the Rust dependency graph.
7. Reuse existing web build tooling where available. Otherwise, implement the simplest compatible WASM build pipeline.
8. Configure a production release profile optimized for browser performance, startup time and binary size.
9. Compile the game using the release profile and wasm32-unknown-unknown target.
10. Generate the required JavaScript bindings and WebAssembly runtime files.
11. Apply safe WASM optimization where supported and verify that optimization does not break gameplay.
12. Create a minimal production index.html that initializes the game and displays its canvas.
13. Implement a responsive game canvas that preserves the intended aspect ratio and supports itch.io iframe embedding and fullscreen behavior.
14. Provide a visible loading state and actionable initialization error messages.
15. Verify browser keyboard focus, controller detection, gamepad input, audio initialization and fullscreen restrictions.
16. Audit filesystem access, threading, networking, timers, persistence and other platform-dependent functionality.
17. Replace or conditionally compile native-only functionality with browser-compatible alternatives.
18. Ensure the selected Bevy rendering backend works in the supported browsers and does not require unavailable server headers or cross-origin isolation.
19. Run the existing asset-generation pipeline before packaging where required.
20. Create a clean release staging directory for every build.
21. Include all runtime assets, including textures, sprites, terrain tiles, generated terrain assets, shaders, fonts, audio, configuration files, maps and tilesets.
22. Include all Tiled TMX, TSX and transitively referenced image files required by every production level.
23. Preserve the relative directory structure expected by the game and Tiled asset loader.
24. Verify case-sensitive asset paths and eliminate absolute filesystem paths, repository-relative assumptions and references to development directories.
25. Ensure all HTML, JavaScript, WASM and asset URLs resolve relative to the deployed game directory.
26. Include required third-party asset licenses, attribution files and credits.
27. Exclude source code, Git metadata, Backlog.md records, development tooling, test fixtures, temporary files, native binaries and unused intermediate assets from the release package.
28. Generate an inventory of packaged runtime files and verify that all required assets are present.
29. Create a ZIP archive with index.html directly at its root, without an enclosing parent directory.
30. Validate the archive against the current official itch.io HTML5 packaging requirements, including extracted file count, path lengths, individual file sizes and total extracted size.
31. Implement a single just release command that performs compilation, asset generation, staging, optimization, validation and ZIP creation automatically.
32. Store the final archive at dist/itchio-release.zip and print its absolute path, archive size, extracted size and file count after successful completion.
33. Ensure failed builds return a non-zero exit status and cannot leave a stale archive that appears to be a successful new release.
34. Add a just release-preview command that serves the extracted release package through a local static HTTP server.
35. Test the packaged release independently from the repository and development asset directories.
36. Test deployment under a nested URL path and inside an iframe to reproduce itch.io hosting conditions.
37. Inspect browser developer tools for missing assets, HTTP errors, JavaScript exceptions, WASM initialization failures and rendering errors.
38. Play through every production level using the packaged browser build.
39. Verify keyboard input, two-player controls, supported gamepad configurations, ability swapping, terrain rendering, level progression and restart behavior.
40. Test the release package in current Chromium and Firefox browsers. Test Safari where available.
41. Perform a human-controlled test upload to itch.io and verify the actual hosted browser game before publication.
42. Document the complete release workflow, output locations, preview command, browser requirements and itch.io upload settings in README.md.
43. Update requirements.md to establish WASM browser distribution and self-contained ZIP packaging as mandatory release requirements.
44. Run all required formatting, compilation, linting and automated tests and record actual verification evidence in Backlog.md.

45. Parse and validate gameplay definitions from the Bevy-loaded TiledMapAsset so production map loading works in browsers without host filesystem access.
46. Keep path-based Tiled parsing for native tests and fixtures only; make terrain registry validation use AssetServer load state at runtime and retain native filesystem checks for diagnostics.
47. Pin wasm-bindgen CLI to the Cargo lockfile-compatible version through the existing Nix flake; provide ZIP, Python preview server and release build tools in Nix.
48. Add clean staging and archive validation, a root-level HTML entrypoint, and local preview recipe; include runtime assets and licenses while excluding fixtures and editor previews.
49. Update README and requirements for mandatory WASM/itch.io delivery, then run available native and browser release checks and record limits via the Backlog CLI.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation and verification update (2026-12-13):

- Nix release command passed. Final ZIP: 38,577,178 bytes; extracted size: 125,495,347 bytes; 33 files.
- Formatting, cargo check, strict Clippy, and all 207 workspace tests passed. The native release build also passed.
- Extracted ZIP loaded in Chromium with WebGL enabled at the root URL, a nested URL, and in an iframe. Two-keyboard mode entered gameplay; WASD and arrow input moved their players. The lobby prompt now despawns when gameplay starts.
- Fresh Chromium developer tools reported no HTTP errors, asset load failures, console errors, or uncaught exceptions on the final root page. A simulated missing JavaScript module displayed an actionable alert; the archive validator rejected a package missing the required JavaScript file.
- A controlled Cargo failure returned non-zero and removed the stale ZIP. The final successful release build recreated and validated the archive.
- Firefox is not installed. Safari remains unverified because Safari remote automation is disabled. A full browser playthrough of every level, browser gamepad testing, and the itch.io upload remain incomplete; keep the task In Progress for manual release review.
<!-- SECTION:NOTES:END -->
