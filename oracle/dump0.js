const { create } = require('./drive.js');
const d = create(); d.start('123');
console.log(d.ev(`JSON.stringify({
 world: engine.world.bodies.length,
 player: {pos: player.position, parts: player.parts.map(p=>({id:p.id,pos:p.position,sensor:p.isSensor,cat:p.collisionFilter.category,mask:p.collisionFilter.mask,v:p.vertices.length})), mass:player.mass, inertia:player.inertia, fa:player.frictionAir, fr:player.friction, id:player.id},
 mobs: mob.map(m=>({name:m.mobType||m.name, cat:m.collisionFilter.category,mask:m.collisionFilter.mask,sensor:m.isSensor,static:m.isStatic,pos:m.position})),
 map: map.slice(0,4).map(b=>({id:b.id,pos:b.position,cf:b.collisionFilter,fr:b.friction,st:b.isStatic})),
 body: body.map(b=>({id:b.id,pos:b.position,cf:b.collisionFilter,mass:b.mass}))
})`));
