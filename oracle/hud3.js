const { create } = require('./drive.js');
const d = create(); d.start('123'); d.step({});
console.log(d.ev(`JSON.stringify({dmg:tech.damageAdjustments(), def:m.defense(), maxH:m.maxHealth})`));
