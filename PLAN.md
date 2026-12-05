# n-gon Rust port plan

Goal: exact Rust/wasm rebuild of n-gon (incl. mods: Singularity, Shrine, Gambit, Crucible, extra maps, debug panel).
Published progressively at /ngon-rs/rust/ ; the real JS game stays at the site root.

## Verification method
* `verify/` : Matter.js physics scenes run in node (bundled lib/matter.min.js) vs Rust examples; bit-exact diff via verify/cmp.py.
* `oracle/` : the ORIGINAL n-gon JS run headless in node (stub DOM, seeded Math.random). `oracle/drive.js` = start a run,
  step frames with scripted input, snapshot state. Every game layer is compared against it frame by frame.
* Math: sin/cos ported 1:1 from V8 fdlibm (src/matter/fmath.rs) -> 0 mismatches vs node. pow/atan2/acos currently libm (musl)
  and still differ from V8 for ~5% of inputs; port V8's versions before anything that depends on them is compared.

## Milestones
- [x] M1 Matter.js port (bit-exact over 1500 frames, 166 bodies, constraints, compound, sleeping, events)
- [x] oracle harness (original game runs headless; level "initial" = 24 map pieces, 3 bodies, 5 mobs, 1 powerup)
- [~] M2 core loop, player, camera, legs, level "initial" geometry + wire mobs, Canvas2D draw, HUD basics: DONE and published at /rust/ (frame-exact physics vs oracle). Remaining for M2: power-up orbs (difficulty/instructions/gun/heal/research), exit logic, title page/start flow, V8 pow/acos/exp/log.
- [ ] M3 mobs/spawn, bullets, guns
- [ ] M4 fields, techs, powerups, remaining levels, UI
- [ ] M5 mods

## Scale (lines of JS): level 40k, tech 14k, spawn 15.5k, bullet 8k, player 7.7k, simulation 2.5k, index 2.1k, powerup 1.9k, mob 1.5k, lore 1.3k
## Known facts
* Bodies.fromVertices: poly-decomp is NOT loaded (commented out in index.html) -> convex sort / hull only.
* Body.create evaluates the final Body.set({axes,area,mass,inertia}) args before applying (setMass clobbers inertia then setInertia restores).
* Collision._findSupports returns a shared array: fallback `p[g++]=m[0]` becomes x[0] (vertex of A). Already replicated.

## IMPORTANT
* The shipped bundle (ngon-rs/index.html) is MODDED and differs from /tmp/ngsrc n-gon-master in places (e.g. damage-bar uses 0.63 not 0.53, real start power-ups list). The oracle must eventually load the modded bundle's JS, not master. Diff them before porting each system.
