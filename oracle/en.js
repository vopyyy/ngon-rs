const { create } = require('./drive.js');
const d = create(); d.start('123');
for (let f=1; f<=40; f++){ d.step({}); console.log(d.ev('[m.energy].join(" ")').replace(/^/,f+' ')); }
