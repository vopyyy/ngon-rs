const { create } = require('./drive.js');
const d = create(); d.start('123'); d.step({});
console.log(d.ev(`JSON.stringify({h:document.getElementById('damage-bar').style.height, hw:document.getElementById('health').style.width, tl:document.getElementById('text-log').innerHTML})`));
