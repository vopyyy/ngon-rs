// Loads the original n-gon JS headlessly (stub DOM/canvas) so Rust ports can be compared against it frame by frame.
const fs = require('fs'), vm = require('vm'), path = require('path');
const SRC = process.env.NGON_SRC || '/tmp/ngsrc/n-gon-master';
function stub(name = 'stub') {
  const fn = function () { return stub(name + '()'); };
  return new Proxy(fn, {
    get(t, p) {
      if (p === Symbol.toPrimitive) return () => 0;
      if (p === 'then') return undefined;
      if (p === 'length') return 0;
      if (p === 'width' || p === 'height' || p === 'clientWidth' || p === 'clientHeight' || p === 'innerWidth' || p === 'innerHeight' || p === 'offsetWidth') return 1280;
      if (p === 'value' || p === 'innerHTML' || p === 'textContent') return '';
      if (p in t) return t[p];
      return stub(name + '.' + String(p));
    },
    set(t, p, v) { t[p] = v; return true; },
    apply() { return stub(name + '()'); },
    construct() { return stub(name + 'new'); },
  });
}
function makeEnv(opts = {}) {
  const store = {};
  const canvasEl = { width: 1280, height: 720, getContext: () => ctx, style: {}, addEventListener() {}, getBoundingClientRect: () => ({ left: 0, top: 0 }), requestPointerLock() {}, };
  const ctx = stub('ctx');
  const els = new Map();
  const doc = new Proxy({}, {
    get(t, p) {
      if (p === 'getElementById') return (id) => { if (id === 'canvas') return canvasEl; if (!els.has(id)) els.set(id, stub('el#' + id)); return els.get(id); };
      if (p === 'createElement') return () => stub('createElement');
      if (p === 'body' || p === 'documentElement') return stub('body');
      if (p === 'addEventListener') return () => {};
      return stub('document.' + String(p));
    },
    set() { return true; },
  });
  const win = {};
  const g = {
    console, Math: Object.create(Math), Date, JSON, Object, Array, String, Number, Boolean, Map, Set, WeakMap, Symbol, Promise, parseFloat, parseInt, isNaN, isFinite,
    Float64Array, Float32Array, Int32Array, Uint8Array, Uint32Array, Error, RegExp, Infinity, NaN, undefined, setTimeout: () => 0, clearTimeout() {}, setInterval: () => 0, clearInterval() {},
    requestAnimationFrame: () => 0, cancelAnimationFrame() {},
    document: doc, window: win, localStorage: { getItem: (k) => (k in store ? store[k] : null), setItem: (k, v) => { store[k] = String(v); }, removeItem: (k) => { delete store[k]; }, clear() {} },
    navigator: { userAgent: 'node', getGamepads: () => [] }, performance: { now: () => 0 }, location: { href: '', reload() {} }, history: stub('history'),
    Image: function () { return stub('Image'); }, Audio: function () { return stub('Audio'); }, AudioContext: function () { return stub('AudioContext'); }, XMLHttpRequest: function () { return stub('xhr'); },
    alert() {}, prompt: () => '', confirm: () => true, fetch: () => Promise.resolve(stub('fetch')), URL: stub('URL'), Blob: function () {}, FileReader: function () {},
    getComputedStyle: () => stub('computedStyle'), screen: { width: 1280, height: 720 }, devicePixelRatio: 1, innerWidth: 1280, innerHeight: 720, matchMedia: () => stub('mm'),
    Path2D: function () { return stub('Path2D'); }, OffscreenCanvas: function () { return stub('Offscreen'); }, DOMParser: function () { return stub('DOMParser'); }, Uint16Array, Int16Array, Int8Array, BigInt, ArrayBuffer, DataView, Reflect, Proxy,
    structuredClone: (x) => JSON.parse(JSON.stringify(x)),
  };
  Object.assign(win, g, { addEventListener() {}, removeEventListener() {}, innerWidth: 1280, innerHeight: 720 });
  g.window = new Proxy(win, { get(t, p) { return p in t ? t[p] : stub('window.' + String(p)); }, set(t, p, v) { t[p] = v; return true; } });
  g.globalThis = g; g.self = g; g.top = g; g.parent = g;
  return { g, canvasEl, ctx };
}
function load(opts = {}) {
  const { g, canvasEl } = makeEnv(opts);
  g.canvas = canvasEl;
  const context = vm.createContext(g);
  // deterministic Math.random (xorshift128+ seeded) so Rust can reproduce the exact same stream
  let s0 = BigInt(opts.seed0 || 0x9E3779B97F4A7C15n), s1 = BigInt(opts.seed1 || 0xBF58476D1CE4E5B9n); const M64 = (1n << 64n) - 1n;
  g.Math.random = function () {
    let x = s0, y = s1; s0 = y; x ^= (x << 23n) & M64; x ^= x >> 17n; x ^= y ^ (y >> 26n); s1 = x & M64;
    const r = (s0 + s1) & M64; return Number(r >> 11n) / 9007199254740992;
  };
  const files = [];
  for (const f of ['lib/matter.min.js', 'js/simulation.js', 'js/player.js', 'js/powerup.js', 'js/tech.js', 'js/bullet.js', 'js/mob.js', 'js/spawn.js', 'js/level.js', 'js/lore.js', 'js/engine.js', 'js/index.js']) {
    files.push([f, fs.readFileSync(path.join(SRC, f), 'utf8')]);
  }
  return { context, files, run() { for (const [f, src] of files) vm.runInContext(src, context, { filename: f }); } };
}
module.exports = { load, stub, makeEnv };
if (require.main === module) {
  const o = load();
  try { o.run(); console.log('loaded OK'); }
  catch (e) { console.log('LOAD ERROR', e && e.stack ? e.stack.split('\n').slice(0, 6).join('\n') : e); }
}
