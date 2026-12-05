const { create } = require('./drive.js');
const d = create(); d.start('123');
console.log(d.ev(`JSON.stringify({mc:m.cycle,sc:simulation.cycle,yOff:m.yOff,goal:m.yOffGoal,onGround:m.onGround,crouch:m.crouch,hl:m.hardLandCD,bcd:m.buttonCD_jump,lo:m.lastOnGroundCycle,coy:m.coyoteCycles,imm:m.immuneCycle,hardLanding:m.hardLanding,scale:player.scale,fric:[player.friction,player.frictionStatic,player.frictionAir,player.restitution,player.slop], sleepT:player.sleepThreshold, head: playerHead.position, ppos: player.position})`));
