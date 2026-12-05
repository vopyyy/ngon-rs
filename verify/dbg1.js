// reuse scene1 but print pair info at frame F for a body id
const fs=require('fs'); let src=fs.readFileSync(__dirname+'/scene1.js','utf8');
src=src.replace("if(rep.has(f))","if(f>=FA&&f<=FB){for(const p of e.pairs.list){ if(p.bodyA.id===ID||p.bodyB.id===ID||p.bodyA.parent.id===ID||p.bodyB.parent.id===ID){const c=p.collision;out.push(`F${f} pair ${p.id} act=${p.isActive} sep=${p.separation} depth=${c.depth} n=${c.normal.x},${c.normal.y} sup=${c.supports.map(s=>s.body.id+':'+s.index)} ac=${p.activeContacts.map(k=>k.vertex.body.id+':'+k.vertex.index+'/'+k.normalImpulse+'/'+k.tangentImpulse)} contacts=${p.contacts.length}`)}}}\n  if(false)");
src=src.replace("const sleeping","const FA=+process.env.FA,FB=+process.env.FB,ID=+process.env.ID; const sleeping");
src=src.replace("console.log(out.join('\\n'));","console.log(out.filter(l=>l[0]==='F').join('\\n'));");
fs.writeFileSync('/tmp/dbg1_run.js',src.replace(/require\('\/tmp/,"require('/tmp"));
