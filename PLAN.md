# n-gon Rust port: exact-parity plan

Goal: same game, same physics, same visuals as the original JS (plus the Singularity/Shrine/Gambit/Crucible mods).
Original: ~95k lines of JS (level 40k, spawn 15k, tech 14k, bullet 8k, player 7.7k) + Matter.js.

Approach (the only one that can match the original):
- No Bevy, no Rapier. Rust -> wasm32, drawn with Canvas2D through web-sys so output matches the original draw calls.
- Port Matter.js itself (vector, bodies, SAT collision, resolver, constraints, sleeping) so physics match.
- Port game code in dependency order. Original JS is the oracle.

Milestones (each one is published at /rust/ so progress is visible):
1. Matter.js port + node harness: same scene, N frames, positions must match the JS engine.
2. Core loop, player movement, camera, map rendering for level 1 (initial).
3. Mobs + spawning + bullets + basic guns.
4. Fields, techs, powerups, remaining levels, UI/menus.
5. Mods (Singularity, Shrine, Gambit, Crucible, extra maps, debug panel).
Verification: record the same input script in both versions, compare state per frame.
