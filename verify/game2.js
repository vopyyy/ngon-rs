// Oracle: camera / aim / legs trace of the ORIGINAL game with a scripted mouse
const { create } = require('../oracle/drive.js');
function script(f) {
  const i = { up: false, down: false, left: false, right: false };
  if (f >= 61 && f <= 120) i.right = true;
  else if (f >= 121 && f <= 130) { i.right = true; i.up = true; }
  else if (f >= 131 && f <= 180) i.left = true;
  else if (f >= 181 && f <= 210) i.down = true;
  else if (f >= 211 && f <= 240) { i.left = true; i.up = true; }
  return i;
}
function mouse(f) { return f >= 150 ? [300, 500] : f >= 50 ? [900, 200] : [640, 360]; }
const n = +process.argv[2] || 300;
const d = create(); d.start('123');
for (let f = 1; f <= n; f++) {
  const [mx, my] = mouse(f);
  d.ev(`simulation.mouse.x=${mx}; simulation.mouse.y=${my};`);
  d.step(script(f));
  console.log(d.ev(`[${f}, m.transX, m.transY, simulation.zoomScale, simulation.edgeZoomOutSmooth, m.angle, m.walk_cycle, m.stepSize, m.foot.x, m.foot.y, m.knee.x, m.knee.y].join(' ')`));
}
