const { create } = require('./drive.js');
const d = create(); d.start('123'); d.step();
console.log(d.ev(`JSON.stringify({Fx:m.Fx,jf:m.jumpForce,FxAir:m.FxAir,g:simulation.g,fx:[tech.baseFx,m.fieldFx,m.squirrelFx,tech.fastTime],jump:[tech.baseJumpForce,m.fieldJump,m.squirrelJump,tech.fastTimeJump],mass:player.mass,inertia:player.inertia,invI:player.inverseInertia,area:player.area,pos:player.position,world:engine.world.bodies.length, cons:engine.world.constraints.length, mobs: mob.map(x=>[x.mobType,x.collisionFilter.category,x.collisionFilter.mask,x.isSensor,x.isStatic])})`));
