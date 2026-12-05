// Oracle trace of the ORIGINAL game, same scripted input as examples/game1.rs
const { create } = require('../oracle/drive.js');
function script(f) {
  const i = { up: false, down: false, left: false, right: false };
  if (process.env.SCRIPT === '2') {
    if (f >= 61 && f <= 700) i.right = true;
    if (f % 50 < 8 && f > 100) i.up = true;
    if (f > 700 && f <= 760) i.left = true;
    return i;
  }
  if (f >= 61 && f <= 120) i.right = true;
  else if (f >= 121 && f <= 130) { i.right = true; i.up = true; }
  else if (f >= 131 && f <= 180) i.left = true;
  else if (f >= 181 && f <= 210) i.down = true;
  else if (f >= 211 && f <= 240) { i.left = true; i.up = true; }
  return i;
}
const n = +process.argv[2] || 300;
const d = create(); d.start('123');
for (let f = 1; f <= n; f++) {
  d.step(script(f));
  console.log(d.ev(`[${f}, player.position.x, player.position.y, player.velocity.x, player.velocity.y, +m.onGround, +m.crouch, m.yOff, m.hardLandCD].join(' ')`));
}
