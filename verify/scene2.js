const M=require('/tmp/ngsrc/n-gon-master/lib/matter.min.js');
const e=M.Engine.create();
const b=M.Bodies.rectangle(300,100,34,24,{angle:0.2});
M.Composite.add(e.world,[b]);
const pin=M.Constraint.create({pointA:{x:300,y:40},bodyB:b,pointB:{x:5,y:-3},stiffness:0.9,length:0});
M.Composite.add(e.world,[pin]);
const out=[];
for(let f=1;f<=120;f++){M.Engine.update(e,1000/60,1);out.push(`${f} ${b.id} ${b.position.x} ${b.position.y} ${b.angle} ${b.velocity.x} ${b.velocity.y} 0 ${pin.pointB.x} ${pin.pointB.y} ${pin.angleB}`);}
console.log(out.join('\n'));
