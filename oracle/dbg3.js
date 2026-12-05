const { create } = require('./drive.js');
function script(f){const i={up:false,down:false,left:false,right:false}; if(f>=61&&f<=120)i.right=true; return i;}
const d = create(); d.start('123');
for (let f=1; f<=97; f++) d.step(script(f));
d.ev('input.right=true; simulation.cycle++; m.cycle++; simulation.gravity();');
const P=()=>d.ev('JSON.stringify([player.position.x,player.velocity.x,player.velocity.y,player.force.x,player.force.y,m.onGround,m.pos.x])');
console.log('pre', P());
d.ev('Engine.update(engine, simulation.delta)'); console.log('upd', P());
d.ev('m.groundControl()'); console.log('gc', P());
d.ev('m.move()'); console.log('mv', P());
d.ev('mobs.loop()'); console.log('mobs', P());
