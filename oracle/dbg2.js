const { create } = require('./drive.js');
const d = create(); d.start('123');
d.step({}); // frame 1 loads level & runs loop
console.log(d.ev('JSON.stringify([player.velocity, player.position, player.positionPrev, player.deltaTime, player.force])'));
d.ev('simulation.cycle++; m.cycle++; simulation.gravity();');
console.log(d.ev('JSON.stringify([player.velocity, player.force])'));
d.ev('Engine.update(engine, simulation.delta)');
console.log(d.ev('JSON.stringify([player.velocity, player.position,player.positionPrev])'));
d.ev('simulation.wipe(); m.airControl(); ');
console.log(d.ev('JSON.stringify([player.velocity, player.force])'));
d.ev('m.move(); m.look(); simulation.camera(); level.custom(); powerUps.do(); mobs.draw();simulation.draw.body();');
console.log(d.ev('JSON.stringify([player.velocity])'));
d.ev('mobs.loop()');
console.log(d.ev('JSON.stringify([player.velocity])'));
d.ev('m.draw(); m.hold(); level.customTopLayer();');
console.log(d.ev('JSON.stringify([player.velocity])'));
