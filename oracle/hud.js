const { create } = require('./drive.js');
const d = create(); d.start('123');
for (let f=1; f<=5; f++) d.step({});
console.log(d.ev(`JSON.stringify({energy:m.energy,maxEnergy:m.maxEnergy,regen:m.fieldRegen,health:m.health,maxHealth:m.maxHealth,fcd:m.fieldCDcycle,mc:m.cycle,lowheal:level.isReducedRegen,fieldMode:m.fieldMode,fname:m.fieldUpgrades[m.fieldMode].name,meter:m.fieldMeterColor, drawRegen: String(m.drawRegenEnergy).length, hold:String(m.hold).slice(0,120)})`));
