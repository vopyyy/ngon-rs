use ngon_port::game::{Game, Input};
use ngon_port::matter::V;
fn main(){ let mut g=Game::new(); g.level_initial();
 for f in 1..=51u32 { g.view.mouse = if f>=50 {V{x:900.0,y:200.0}} else {V{x:640.0,y:360.0}};
  if f==51 { println!("pre51 {:?}", (g.view.mouse_in_game.x,g.view.mouse_in_game.y,g.s.m.pos.x,g.s.m.pos.y)); }
  g.step(Input::default()); }
 println!("post51 {:?}", (g.view.mouse_in_game.x,g.view.mouse_in_game.y,g.s.m.pos.x,g.s.m.pos.y,g.view.angle)); }
