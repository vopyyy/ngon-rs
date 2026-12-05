use ngon_port::game::{Game, Input};
use ngon_port::matter::V;

fn script(f: u32) -> Input {
    let mut i = Input::default();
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
fn mouse(f: u32) -> V {
    if f >= 150 { V { x: 300.0, y: 500.0 } } else if f >= 50 { V { x: 900.0, y: 200.0 } } else { V { x: 640.0, y: 360.0 } }
}

fn main() {
    let n: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(300);
    let mut g = Game::new();
    g.level_initial();
    for f in 1..=n {
        g.view.mouse = mouse(f);
        g.step(script(f));
        let v = &g.view;
        println!("{} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", f, v.trans_x, v.trans_y, v.zoom_scale, v.edge_zoom_out_smooth, v.angle,
            v.walk_cycle, v.step_size, v.foot.x, v.foot.y, v.knee.x, v.knee.y);
    }
}
