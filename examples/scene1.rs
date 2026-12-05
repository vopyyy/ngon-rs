use ngon_port::matter::*;
use ngon_port::matter::shapes;
use ngon_port::matter::constraint;

fn main() {
    let sleeping = std::env::args().nth(1).as_deref() == Some("1");
    let mut e = Engine::new();
    e.enable_sleeping = sleeping;
    let st = BodyOptions { is_static: Some(true), ..Default::default() };
    let ground = shapes::rectangle(&mut e.bodies, 400.0, 600.0, 900.0, 60.0, &st, None);
    let wl = shapes::rectangle(&mut e.bodies, -10.0, 300.0, 40.0, 700.0, &st, None);
    let wr = shapes::rectangle(&mut e.bodies, 810.0, 300.0, 40.0, 700.0, &st, None);
    for b in [ground, wl, wr] { e.add_body(b); }
    let mut bodies = Vec::new();
    for i in 0..24usize {
        let x = (100 + (i * 53) % 600) as f64;
        let y = (50 + (i / 6) * 70 + (i % 3) * 11) as f64;
        let fi = i as f64;
        let b = match i % 4 {
            0 => {
                let o = BodyOptions { angle: Some(fi * 0.13), restitution: Some(0.2 * (i % 3) as f64), friction: Some(0.05 + 0.02 * (i % 4) as f64), ..Default::default() };
                shapes::rectangle(&mut e.bodies, x, y, (30 + i % 5 * 6) as f64, (20 + i % 3 * 8) as f64, &o, None)
            }
            1 => {
                let o = BodyOptions { friction: Some(0.01), restitution: Some(0.5), ..Default::default() };
                shapes::circle(&mut e.bodies, x, y, (12 + i % 6 * 3) as f64, &o, None, None)
            }
            2 => {
                let o = BodyOptions { angle: Some(fi * 0.07), friction_air: Some(0.02), ..Default::default() };
                shapes::polygon(&mut e.bodies, x, y, 5 + i % 3, (18 + i % 4 * 2) as f64, &o, None)
            }
            _ => {
                let o = BodyOptions { angle: Some(-fi * 0.05), density: Some(0.002), ..Default::default() };
                shapes::trapezoid(&mut e.bodies, x, y, 40.0, 24.0, 0.4, &o, None)
            }
        };
        bodies.push(b);
    }
    for &b in &bodies { e.add_body(b); }
    let pin = constraint::create(&e.bodies, &ConstraintOptions { point_a: Some(V { x: 300.0, y: 40.0 }), body_b: Some(bodies[0]), point_b: Some(V { x: 5.0, y: -3.0 }), stiffness: Some(0.9), length: Some(0.0), ..Default::default() });
    let spring = constraint::create(&e.bodies, &ConstraintOptions { body_a: Some(bodies[1]), body_b: Some(bodies[2]), stiffness: Some(0.05), damping: Some(0.01), ..Default::default() });
    e.add_constraint(pin);
    e.add_constraint(spring);
    let pa = shapes::rectangle(&mut e.bodies, 600.0, 100.0, 60.0, 20.0, &BodyOptions::default(), None);
    let pb = shapes::rectangle(&mut e.bodies, 600.0, 100.0, 20.0, 60.0, &BodyOptions::default(), None);
    let comp = e.bodies.create(&BodyOptions { parts: Some(vec![pa, pb]), friction: Some(0.2), ..Default::default() });
    e.add_body(comp);
    let mut all = bodies.clone();
    all.push(comp);
    let all_frames = std::env::var("ALL").is_ok(); let rep_list = [1, 2, 3, 5, 10, 20, 50, 100, 200, 400, 600, 900];
    let mut out = String::new();
    for f in 1..=900 {
        if f == 300 { e.bodies.set_velocity(bodies[5], V { x: 8.0, y: -12.0 }); }
        if f == 350 { let p = e.bodies.v[bodies[7]].position; e.bodies.apply_force(bodies[7], p, V { x: 0.02, y: -0.03 }); }
        e.update(1000.0 / 60.0, 1.0, &mut NoHandler);
        if let Ok(idv) = std::env::var("ID") {
            let id: u32 = idv.parse().unwrap();
            let fa: i32 = std::env::var("FA").unwrap().parse().unwrap();
            let fb: i32 = std::env::var("FB").unwrap().parse().unwrap();
            if f >= fa && f <= fb {
                for p in &e.pairs.list {
                    let ba = &e.bodies.v[p.collision.body_a]; let bb = &e.bodies.v[p.collision.body_b];
                    if ba.id == id || bb.id == id || e.bodies.v[ba.parent].id == id || e.bodies.v[bb.parent].id == id {
                        let c = &p.collision;
                        let sup: Vec<String> = c.supports.iter().map(|s| format!("{}:{}", e.bodies.v[s.0].id, s.1)).collect();
                        let ac: Vec<String> = p.active_contacts.iter().map(|&k| { let ct = p.contacts[k].unwrap(); format!("{}:{}/{:?}/{:?}", e.bodies.v[ct.body].id, ct.vindex, ct.normal_impulse, ct.tangent_impulse) }).collect();
                        println!("F{} pair A{}B{} act={} sep={:?} depth={:?} n={:?},{:?} sup={} ac={} contacts={}", f, p.id.0, p.id.1, p.is_active, p.separation, c.depth, c.normal.x, c.normal.y, sup.join(","), ac.join(","), p.contacts.len());
                    }
                }
            }
            continue;
        }
        if (all_frames && f <= 130) || (!all_frames && rep_list.contains(&f)) {
            for &b in &all {
                let bd = &e.bodies.v[b];
                out.push_str(&format!("{} {} {:?} {:?} {:?} {:?} {:?} {}\n", f, bd.id, bd.position.x, bd.position.y, bd.angle, bd.velocity.x, bd.velocity.y, if bd.is_sleeping { 1 } else { 0 }));
            }
        }
    }
    out.push_str(&format!("pairs {}", e.pairs.list.len()));
    println!("{}", out);
}
