const vm=require('vm'); const {load}=require('./load.js');
const o=load(); o.run();
const ev=(s)=>vm.runInContext(s,o.context,{timeout:5000});
for (const s of ["simulation.clearMap()","m.resetSkin()","m.spawn()","m.look = m.lookDefault","seededShuffle(level.constraint)","level.populateLevels()","tech.resetAllTech()","b.resetAllGuns()","b.zeroBotCount()","b.setFireMethod()","b.setFireCD()","simulation.makeGunHUD()","level.updateDifficulty()","m.definePlayerMass()","m.addHealth(0.25)","m.drop()","m.setField(0)"]) {
  try{ const t=Date.now(); ev(s); console.log('ok',s,Date.now()-t,'ms'); }catch(e){ console.log('FAIL',s,String(e.message).slice(0,100)); }
}
