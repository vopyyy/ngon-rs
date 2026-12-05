use ngon_port::game::{Game, Input};

pub fn script(f: u32) -> Input {
    let mut i = Input::default();
    if std::env::var("SCRIPT").ok().as_deref() == Some("2") {
        if f >= 61 && f <= 700 { i.right = true; }
        if f % 50 < 8 && f > 100 { i.up = true; }
        if f > 700 && f <= 760 { i.left = true; }
        return i;
    }
    match f {
        61..=120 => i.right = true,
        121..=130 => { i.right = true; i.up = true; }
        131..=180 => i.left = true,
        181..=210 => i.down = true,
        211..=240 => { i.left = true; i.up = true; }
        _ => {}
    }
    i
}

fn main() {
    let n: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(300);
    let mut g = Game::new();
    g.level_initial();
    for f in 1..=n {
        g.step(script(f));
        let p = &g.engine.bodies[g.s.player];
        println!("{} {:?} {:?} {:?} {:?} {} {} {:?} {:?}", f, p.position.x, p.position.y, p.velocity.x, p.velocity.y,
            g.s.m.on_ground as u8, g.s.m.crouch as u8, g.s.m.y_off, g.s.m.hard_land_cd);
    }
}
