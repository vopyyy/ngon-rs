use ngon_port::matter::*;
use ngon_port::matter::shapes::{self, Chamfer};
use std::cell::Cell;

struct Counter { start: usize, active: usize, end: usize }
impl Handler for Counter {
    fn collision_start(&mut self, _e: &mut Engine, p: &[Pair]) { self.start += p.len(); }
    fn collision_active(&mut self, _e: &mut Engine, p: &[Pair]) { self.active += p.len(); }
    fn collision_end(&mut self, _e: &mut Engine, p: &[Pair]) { self.end += p.len(); }
}

fn main() {
    let sleeping = std::env::args().nth(1).as_deref() == Some("1");
    let seed = Cell::new(987654321u64);
    let rnd = || { let s = (seed.get() * 16807) % 2147483647; seed.set(s); s as f64 / 2147483647.0 };
    let mut e = Engine::new();
    e.enable_sleeping = sleeping;
    let sto = |a: Option<f64>| BodyOptions { is_static: Some(true), angle: a, ..Default::default() };
    let mut st = Vec::new();
    st.push(shapes::rectangle(&mut e.bodies, 500.0, 780.0, 1100.0, 60.0, &sto(None), None));
    st.push(shapes::rectangle(&mut e.bodies, -20.0, 400.0, 40.0, 900.0, &sto(None), None));
    st.push(shapes::rectangle(&mut e.bodies, 1020.0, 400.0, 40.0, 900.0, &sto(None), None));
    st.push(shapes::rectangle(&mut e.bodies, 300.0, 500.0, 300.0, 20.0, &sto(Some(0.3)), None));
    st.push(shapes::rectangle(&mut e.bodies, 700.0, 420.0, 260.0, 20.0, &sto(Some(-0.35)), None));
    st.push(shapes::rectangle(&mut e.bodies, 500.0, 650.0, 120.0, 30.0, &sto(None), Some(Chamfer { radius: vec![6.0], ..Default::default() })));
    for &b in &st { e.add_body(b); }
    let mut dyn_: Vec<usize> = Vec::new();
    for i in 0..160usize {
        let x = 60.0 + rnd() * 880.0;
        let y = -200.0 + rnd() * 600.0;
        let k = (rnd() * 5.0).floor() as i32;
        let angle = rnd() * 6.28;
        let friction = 0.02 + rnd() * 0.3;
        let restitution = rnd() * 0.6;
        let friction_air = 0.005 + rnd() * 0.03;
        let density = 0.0005 + rnd() * 0.003;
        let mut o = BodyOptions { angle: Some(angle), friction: Some(friction), restitution: Some(restitution), friction_air: Some(friction_air), density: Some(density), ..Default::default() };
        if i % 7 == 0 { o.collision_filter = Some(CollisionFilter { category: 2, mask: 1, group: -1 }); }
        let b = match k {
            0 => { let w = 15.0 + rnd() * 40.0; let h = 10.0 + rnd() * 30.0; shapes::rectangle(&mut e.bodies, x, y, w, h, &o, None) }
            1 => { let r = 6.0 + rnd() * 18.0; shapes::circle(&mut e.bodies, x, y, r, &o, None, None) }
            2 => { let sides = 3 + (rnd() * 5.0).floor() as usize; let r = 8.0 + rnd() * 14.0; shapes::polygon(&mut e.bodies, x, y, sides, r, &o, None) }
            3 => { let w = 20.0 + rnd() * 30.0; let h = 14.0 + rnd() * 14.0; let s = 0.2 + rnd() * 0.5; shapes::trapezoid(&mut e.bodies, x, y, w, h, s, &o, None) }
            _ => { let w = 20.0 + rnd() * 25.0; let h = 20.0 + rnd() * 25.0; shapes::rectangle(&mut e.bodies, x, y, w, h, &o, Some(Chamfer { radius: vec![3.0, 5.0], ..Default::default() })) }
        };
        dyn_.push(b);
    }
    for &b in &dyn_ { e.add_body(b); }
    if std::env::var("DBG").is_ok() { let b = &e.bodies.v[dyn_[7]]; println!("{} {:?} {:?} {:?} {:?} {:?} {:?}", b.label, b.mass, b.inertia, b.area, b.density, b.circle_radius, b.vertices.iter().map(|v| (v.x, v.y)).collect::<Vec<_>>()); return; }
    let mut h = Counter { start: 0, active: 0, end: 0 };
    let rep = [1, 5, 30, 100, 250, 500, 800, 1200, 1500];
    let mut out = String::new();
    for f in 1..=1500 {
        if f == 400 { e.remove_body(dyn_[3]); e.remove_body(dyn_[40]); }
        if f == 450 {
            e.bodies.set_position(dyn_[10], V { x: 500.0, y: 100.0 });
            e.bodies.set_angle(dyn_[11], 1.2);
            e.bodies.set_velocity(dyn_[12], V { x: 15.0, y: -20.0 });
            e.bodies.set_angular_velocity(dyn_[13], 0.3);
        }
        if f == 600 {
            for i in 0..10 {
                let b = dyn_[20 + i];
                let p = e.bodies.v[b].position;
                let fx = (rnd() - 0.5) * 0.05;
                e.bodies.apply_force(b, p, V { x: fx, y: -0.08 });
            }
        }
        e.update(1000.0 / 60.0, 1.0, &mut h);
        if rep.contains(&f) {
            for &b in &dyn_ {
                let bd = &e.bodies.v[b];
                out.push_str(&format!("{} {} {:?} {:?} {:?} {:?} {:?} {}\n", f, bd.id, bd.position.x, bd.position.y, bd.angle, bd.velocity.x, bd.velocity.y, if bd.is_sleeping { 1 } else { 0 }));
            }
            out.push_str(&format!("ev {} {} {} {} {}\n", f, h.start, h.active, h.end, e.pairs.list.len()));
        }
    }
    print!("{}", out);
}
