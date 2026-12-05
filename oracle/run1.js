const vm=require('vm'); const {load}=require('./load.js');
const o=load(); o.run();
const ev=(s)=>vm.runInContext(s,o.context,{timeout:15000});
ev("simulation.makeGunHUD=function(){}; simulation.inGameConsole=function(){}; simulation.textLog=function(){}");
try{
 ev("document.getElementById('seed').value='123'");
 ev("simulation.startGame()");
 console.log('started; level', ev("level.levels[level.onLevel]"), 'player', ev("JSON.stringify(player.position)"), 'mobs', ev("mob.length"), 'map', ev("map.length"), 'body', ev("body.length"));
 for(let i=0;i<120;i++){ ev("simulation.cycle++; m.cycle++; simulation.loop()"); }
 console.log('after 120 frames player', ev("JSON.stringify([player.position,player.velocity,m.onGround])"));
}catch(e){console.log('ERR',e.stack.split('\n').slice(0,8).join('\n'))}
