// Headless driver for the original n-gon: deterministic runs with scripted input.
const vm = require('vm');
const { load } = require('./load.js');
function create(opts = {}) {
  const o = load(opts); o.run();
  const ev = (s) => vm.runInContext(s, o.context, { timeout: 60000 });
  ev("simulation.makeGunHUD=function(){}; simulation.inGameConsole=function(){}; simulation.textLog=function(){}; simulation.drawCursor=function(){};");
  return {
    ev,
    start(seedStr = '123') {
      ev(`document.getElementById('seed').value='${seedStr}'; Math.seed = Math.abs(Math.hash('${seedStr}'))`);
      ev('simulation.startGame()');
    },
    // one browser "cycle()" call, minus the frame-rate gating
    step(input = {}) {
      const set = Object.entries(input).map(([k, v]) => `input.${k}=${JSON.stringify(v)};`).join('');
      ev(`${set} simulation.cycle++; m.cycle++; if (simulation.clearNow) { simulation.clearNow = false; simulation.clearMap(); level.start(); } simulation.loop();`);
    },
  };
}
module.exports = { create };
if (require.main === module) {
  const d = create(); d.start('123');
  const snap = () => d.ev('JSON.stringify({p:player.position,v:player.velocity,g:m.onGround,lvl:level.levels[level.onLevel],map:map.length,body:body.length,mob:mob.length,pu:powerUp.length})');
  for (let i = 1; i <= 200; i++) { d.step(i > 100 ? { right: true } : {}); if ([1, 2, 10, 50, 100, 150, 200].includes(i)) console.log(i, snap()); }
}
