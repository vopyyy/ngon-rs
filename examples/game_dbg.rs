use ngon_port::game::{Game, Input};
fn main(){
    let mut g=Game::new(); g.level_initial();
    for f in 1..=97u32 { let mut i=Input::default(); if (61..=120).contains(&f){i.right=true;} g.step(i);}
    let p=g.s.player; let inp=Input{right:true,..Default::default()};
    g.s.input=inp; g.s.cycle+=1; g.s.m.cycle+=1;
    let b=&g.engine.bodies[p]; println!("pre {:?}", (b.position.x,b.velocity.x,b.velocity.y,b.force.x,b.force.y,g.s.m.on_ground,g.s.m.pos.x));
}
