const M=require('/tmp/ngsrc/n-gon-master/lib/matter.min.js');
const sleeping = process.argv[2]==='1';
const e=M.Engine.create();
e.enableSleeping=sleeping;
const W=e.world;
const ground=M.Bodies.rectangle(400,600,900,60,{isStatic:true});
const wallL=M.Bodies.rectangle(-10,300,40,700,{isStatic:true});
const wallR=M.Bodies.rectangle(810,300,40,700,{isStatic:true});
M.Composite.add(W,[ground,wallL,wallR]);
const bodies=[];
for(let i=0;i<24;i++){
  const x=100+(i*53)%600, y=50+Math.floor(i/6)*70+ (i%3)*11;
  let b;
  if(i%4===0) b=M.Bodies.rectangle(x,y,30+i%5*6,20+i%3*8,{angle:i*0.13,restitution:0.2*(i%3),friction:0.05+0.02*(i%4)});
  else if(i%4===1) b=M.Bodies.circle(x,y,12+i%6*3,{friction:0.01,restitution:0.5});
  else if(i%4===2) b=M.Bodies.polygon(x,y,5+i%3,18+i%4*2,{angle:i*0.07,frictionAir:0.02});
  else b=M.Bodies.trapezoid(x,y,40,24,0.4,{angle:-i*0.05,density:0.002});
  bodies.push(b);
}
M.Composite.add(W,bodies);
// pin + spring constraints
const pin=M.Constraint.create({pointA:{x:300,y:40},bodyB:bodies[0],pointB:{x:5,y:-3},stiffness:0.9,length:0});
const spring=M.Constraint.create({bodyA:bodies[1],bodyB:bodies[2],stiffness:0.05,damping:0.01});
M.Composite.add(W,[pin,spring]);
// compound body
const partA=M.Bodies.rectangle(600,100,60,20), partB=M.Bodies.rectangle(600,100,20,60);
const comp=M.Body.create({parts:[partA,partB],friction:0.2});
M.Composite.add(W,comp);
const all=[...bodies,comp];
const out=[];
const rep=process.env.ALL?{has:f=>f<=130}:new Set([1,2,3,5,10,20,50,100,200,400,600,900]);
for(let f=1;f<=900;f++){
  if(f===300) M.Body.setVelocity(bodies[5],{x:8,y:-12});
  if(f===350) M.Body.applyForce(bodies[7],bodies[7].position,{x:0.02,y:-0.03});
  M.Engine.update(e,1000/60,1);
  if(rep.has(f)) for(const b of all) out.push(`${f} ${b.id} ${b.position.x} ${b.position.y} ${b.angle} ${b.velocity.x} ${b.velocity.y} ${b.isSleeping?1:0}`);
}
out.push('pairs '+e.pairs.list.length);
console.log(out.join('\n'));
