const M=require('/tmp/ngsrc/n-gon-master/lib/matter.min.js');
const sleeping=process.argv[2]==='1';
let seed=987654321; const rnd=()=>{seed=(seed*16807)%2147483647; return seed/2147483647;};
const e=M.Engine.create(); e.enableSleeping=sleeping; e.positionIterations=6; e.velocityIterations=4;
const W=e.world;
const st=[M.Bodies.rectangle(500,780,1100,60,{isStatic:true}),M.Bodies.rectangle(-20,400,40,900,{isStatic:true}),M.Bodies.rectangle(1020,400,40,900,{isStatic:true}),
 M.Bodies.rectangle(300,500,300,20,{isStatic:true,angle:0.3}),M.Bodies.rectangle(700,420,260,20,{isStatic:true,angle:-0.35}),
 M.Bodies.rectangle(500,650,120,30,{isStatic:true,chamfer:{radius:6}})];
M.Composite.add(W,st);
const dyn=[]; 
for(let i=0;i<160;i++){
  const x=60+rnd()*880,y=-200+rnd()*600,k=Math.floor(rnd()*5);
  const o={angle:rnd()*6.28,friction:0.02+rnd()*0.3,restitution:rnd()*0.6,frictionAir:0.005+rnd()*0.03,density:0.0005+rnd()*0.003};
  if(i%7===0) o.collisionFilter={group:-1,category:2,mask:1};
  let b;
  if(k===0)b=M.Bodies.rectangle(x,y,15+rnd()*40,10+rnd()*30,o);
  else if(k===1)b=M.Bodies.circle(x,y,6+rnd()*18,o);
  else if(k===2)b=M.Bodies.polygon(x,y,3+Math.floor(rnd()*5),8+rnd()*14,o);
  else if(k===3)b=M.Bodies.trapezoid(x,y,20+rnd()*30,14+rnd()*14,0.2+rnd()*0.5,o);
  else {o.chamfer={radius:[3,5]}; b=M.Bodies.rectangle(x,y,20+rnd()*25,20+rnd()*25,o);}
  dyn.push(b);
}
M.Composite.add(W,dyn);
let start=0,active=0,end=0;
M.Events.on(e,'collisionStart',ev=>{start+=ev.pairs.length});
M.Events.on(e,'collisionActive',ev=>{active+=ev.pairs.length});
M.Events.on(e,'collisionEnd',ev=>{end+=ev.pairs.length});
const out=[]; const rep=new Set([1,5,30,100,250,500,800,1200,1500]);
for(let f=1;f<=1500;f++){
  if(f===400){M.Composite.remove(W,dyn[3]);M.Composite.remove(W,dyn[40]);}
  if(f===450){M.Body.setPosition(dyn[10],{x:500,y:100});M.Body.setAngle(dyn[11],1.2);M.Body.setVelocity(dyn[12],{x:15,y:-20});M.Body.setAngularVelocity(dyn[13],0.3);}
  if(f===600){ for(let i=0;i<10;i++) M.Body.applyForce(dyn[20+i],dyn[20+i].position,{x:(rnd()-0.5)*0.05,y:-0.08});}
  M.Engine.update(e,1000/60,1);
  if(rep.has(f)){ for(const b of dyn) out.push(`${f} ${b.id} ${b.position.x} ${b.position.y} ${b.angle} ${b.velocity.x} ${b.velocity.y} ${b.isSleeping?1:0}`); out.push(`ev ${f} ${start} ${active} ${end} ${e.pairs.list.length}`);}
}
console.log(out.join('\n'));
