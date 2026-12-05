//! Constraint (ported 1:1 from the bundled Matter.js).

use super::body::Bodies;
use super::common;
use super::geometry::{axes, vector as vec, vertices, V};

pub const WARMING: f64 = 0.4;
pub const TORQUE_DAMPEN: f64 = 1.0;
pub const MIN_LENGTH: f64 = 1e-6;

#[derive(Clone, Debug)]
pub struct Constraint {
    pub id: u32,
    pub label: String,
    pub body_a: Option<usize>,
    pub body_b: Option<usize>,
    pub point_a: V,
    pub point_b: V,
    pub length: f64,
    pub stiffness: f64,
    pub damping: f64,
    pub angular_stiffness: f64,
    pub angle_a: f64,
    pub angle_b: f64,
    pub user: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ConstraintOptions {
    pub label: Option<String>,
    pub body_a: Option<usize>,
    pub body_b: Option<usize>,
    pub point_a: Option<V>,
    pub point_b: Option<V>,
    pub length: Option<f64>,
    pub stiffness: Option<f64>,
    pub damping: Option<f64>,
    pub angular_stiffness: Option<f64>,
    pub user: Option<u64>,
}

pub fn create(bodies: &Bodies, o: &ConstraintOptions) -> Constraint {
    let mut point_a = o.point_a;
    let mut point_b = o.point_b;
    if o.body_a.is_some() && point_a.is_none() {
        point_a = Some(V { x: 0.0, y: 0.0 });
    }
    if o.body_b.is_some() && point_b.is_none() {
        point_b = Some(V { x: 0.0, y: 0.0 });
    }
    let point_a = point_a.unwrap_or(V { x: 0.0, y: 0.0 });
    let point_b = point_b.unwrap_or(V { x: 0.0, y: 0.0 });
    let n = match o.body_a {
        Some(b) => vec::add(bodies.v[b].position, point_a),
        None => point_a,
    };
    let i = match o.body_b {
        Some(b) => vec::add(bodies.v[b].position, point_b),
        None => point_b,
    };
    let o_len = vec::magnitude(vec::sub(n, i));
    let length = o.length.unwrap_or(o_len);
    let stiffness = match o.stiffness {
        Some(s) if s != 0.0 && !s.is_nan() => s,
        _ => {
            if length > 0.0 {
                1.0
            } else {
                0.7
            }
        }
    };
    Constraint {
        id: common::next_id(),
        label: o.label.clone().unwrap_or_else(|| "Constraint".to_string()),
        body_a: o.body_a,
        body_b: o.body_b,
        point_a,
        point_b,
        length,
        stiffness,
        damping: o.damping.unwrap_or(0.0),
        angular_stiffness: o.angular_stiffness.unwrap_or(0.0),
        angle_a: o.body_a.map(|b| bodies.v[b].angle).unwrap_or(0.0),
        angle_b: o.body_b.map(|b| bodies.v[b].angle).unwrap_or(0.0),
        user: o.user.unwrap_or(0),
    }
}

pub fn pre_solve_all(bodies: &mut Bodies, list: &[usize]) {
    for &bi in list {
        let n = &mut bodies.v[bi];
        let i = n.constraint_impulse;
        if !(n.is_static || (i.x == 0.0 && i.y == 0.0 && i.angle == 0.0)) {
            n.position.x += i.x;
            n.position.y += i.y;
            n.angle += i.angle;
        }
    }
}

pub fn solve_all(bodies: &mut Bodies, cons: &mut [Constraint], time_scale: f64) {
    let is_static = |bodies: &Bodies, b: Option<usize>| match b {
        None => true,
        Some(i) => bodies.v[i].is_static,
    };
    for n in 0..cons.len() {
        let r = is_static(bodies, cons[n].body_a);
        let a = is_static(bodies, cons[n].body_b);
        if r || a {
            solve(bodies, &mut cons[n], time_scale);
        }
    }
    for n in 0..cons.len() {
        let r = is_static(bodies, cons[n].body_a);
        let a = is_static(bodies, cons[n].body_b);
        if !(r || a) {
            solve(bodies, &mut cons[n], time_scale);
        }
    }
}

pub fn solve(bodies: &mut Bodies, e: &mut Constraint, t: f64) {
    let n = e.body_a;
    let o = e.body_b;
    if n.is_none() && o.is_none() {
        return;
    }
    if let Some(ni) = n {
        if !bodies.v[ni].is_static {
            e.point_a = vec::rotate(e.point_a, bodies.v[ni].angle - e.angle_a);
            e.angle_a = bodies.v[ni].angle;
        }
    }
    if let Some(oi) = o {
        if !bodies.v[oi].is_static {
            e.point_b = vec::rotate(e.point_b, bodies.v[oi].angle - e.angle_b);
            e.angle_b = bodies.v[oi].angle;
        }
    }
    let a = e.point_a;
    let s = e.point_b;
    let l = match n {
        Some(ni) => vec::add(bodies.v[ni].position, a),
        None => a,
    };
    let c = match o {
        Some(oi) => vec::add(bodies.v[oi].position, s),
        None => s,
    };
    let u = vec::sub(l, c);
    let mut d = vec::magnitude(u);
    if d < MIN_LENGTH {
        d = MIN_LENGTH;
    }
    let g = (d - e.length) / d;
    let x = if e.stiffness < 1.0 { e.stiffness * t } else { e.stiffness };
    let h = vec::mult(u, g * x);
    let inv_mass_a = n.map(|i| bodies.v[i].inverse_mass).unwrap_or(0.0);
    let inv_mass_b = o.map(|i| bodies.v[i].inverse_mass).unwrap_or(0.0);
    let b = inv_mass_a + inv_mass_b;
    let inv_in_a = n.map(|i| bodies.v[i].inverse_inertia).unwrap_or(0.0);
    let inv_in_b = o.map(|i| bodies.v[i].inverse_inertia).unwrap_or(0.0);
    let sum = b + (inv_in_a + inv_in_b);
    let (mut v, mut y) = (V { x: 0.0, y: 0.0 }, 0.0);
    if e.damping != 0.0 {
        let w = V { x: 0.0, y: 0.0 };
        v = vec::div(u, d);
        let vb = match o {
            Some(oi) => vec::sub(bodies.v[oi].position, bodies.v[oi].position_prev),
            None => w,
        };
        let va = match n {
            Some(ni) => vec::sub(bodies.v[ni].position, bodies.v[ni].position_prev),
            None => w,
        };
        let m = vec::sub(vb, va);
        y = vec::dot(v, m);
    }
    if let Some(ni) = n {
        let nb = &mut bodies.v[ni];
        if !nb.is_static {
            let f = nb.inverse_mass / b;
            nb.constraint_impulse.x -= h.x * f;
            nb.constraint_impulse.y -= h.y * f;
            nb.position.x -= h.x * f;
            nb.position.y -= h.y * f;
            if e.damping != 0.0 {
                nb.position_prev.x -= e.damping * v.x * y * f;
                nb.position_prev.y -= e.damping * v.y * y * f;
            }
            let p = vec::cross(a, h) / sum * TORQUE_DAMPEN * nb.inverse_inertia * (1.0 - e.angular_stiffness);
            nb.constraint_impulse.angle -= p;
            nb.angle -= p;
        }
    }
    if let Some(oi) = o {
        let ob = &mut bodies.v[oi];
        if !ob.is_static {
            let f = ob.inverse_mass / b;
            ob.constraint_impulse.x += h.x * f;
            ob.constraint_impulse.y += h.y * f;
            ob.position.x += h.x * f;
            ob.position.y += h.y * f;
            if e.damping != 0.0 {
                ob.position_prev.x += e.damping * v.x * y * f;
                ob.position_prev.y += e.damping * v.y * y * f;
            }
            let p = vec::cross(s, h) / sum * TORQUE_DAMPEN * ob.inverse_inertia * (1.0 - e.angular_stiffness);
            ob.constraint_impulse.angle += p;
            ob.angle += p;
        }
    }
}

pub fn post_solve_all(bodies: &mut Bodies, list: &[usize]) {
    for &bi in list {
        let c = bodies.v[bi].constraint_impulse;
        if bodies.v[bi].is_static || (c.x == 0.0 && c.y == 0.0 && c.angle == 0.0) {
            continue;
        }
        super::body::sleeping_set(&mut bodies.v[bi], false);
        let parts = bodies.v[bi].parts.clone();
        let vel = bodies.v[bi].velocity;
        let pos = bodies.v[bi].position;
        for (u, &pi) in parts.iter().enumerate() {
            let d = &mut bodies.v[pi];
            vertices::translate(&mut d.vertices, V { x: c.x, y: c.y }, 1.0);
            if u > 0 {
                d.position.x += c.x;
                d.position.y += c.y;
            }
            if c.angle != 0.0 {
                vertices::rotate(&mut d.vertices, c.angle, pos);
                axes::rotate(&mut d.axes, c.angle);
                if u > 0 {
                    d.position = vec::rotate_about(d.position, c.angle, pos);
                }
            }
            let verts = d.vertices.clone();
            d.bounds.update(&verts, Some(vel));
        }
        let ci = &mut bodies.v[bi].constraint_impulse;
        ci.angle *= WARMING;
        ci.x *= WARMING;
        ci.y *= WARMING;
    }
}
