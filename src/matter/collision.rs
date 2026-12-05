//! Collision (SAT), Contact, Pair, Pairs, Detector, Resolver (ported 1:1 from the bundled Matter.js).

use super::body::{sleeping_set, Bodies, CollisionFilter, MOTION_WAKE_THRESHOLD};
use super::geometry::{vertices, Vertex, V};
use std::collections::HashMap;

pub type PairKey = (u32, u32);

pub fn pair_key(a: u32, b: u32) -> PairKey {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Support vertex reference: (owner body arena index, vertex index)
pub type Support = (usize, usize);

#[derive(Clone, Debug)]
pub struct Collision {
    pub pair: Option<PairKey>,
    pub collided: bool,
    pub body_a: usize,
    pub body_b: usize,
    pub parent_a: usize,
    pub parent_b: usize,
    pub depth: f64,
    pub normal: V,
    pub tangent: V,
    pub penetration: V,
    pub supports: Vec<Support>,
}

struct Overlap {
    overlap: f64,
    axis: V,
}

fn overlap_axes(verts_a: &[Vertex], verts_b: &[Vertex], axes: &[V]) -> Overlap {
    let len_a = verts_a.len();
    let len_b = verts_b.len();
    let a0x = verts_a[0].x;
    let a0y = verts_a[0].y;
    let b0x = verts_b[0].x;
    let b0y = verts_b[0].y;
    let mut min_overlap = f64::MAX;
    let mut min_axis_x = 0usize;
    for l in 0..axes.len() {
        let ax = axes[l].x;
        let ay = axes[l].y;
        let mut min_a = a0x * ax + a0y * ay;
        let mut min_b = b0x * ax + b0y * ay;
        let mut max_a = min_a;
        let mut max_b = min_b;
        for c in 1..len_a {
            let s = verts_a[c].x * ax + verts_a[c].y * ay;
            if s > max_a {
                max_a = s;
            } else if s < min_a {
                min_a = s;
            }
        }
        for c in 1..len_b {
            let s = verts_b[c].x * ax + verts_b[c].y * ay;
            if s > max_b {
                max_b = s;
            } else if s < min_b {
                min_b = s;
            }
        }
        let r = max_a - min_b;
        let a = max_b - min_a;
        let o = if r < a { r } else { a };
        if o < min_overlap {
            min_overlap = o;
            min_axis_x = l;
            if o <= 0.0 {
                break;
            }
        }
    }
    Overlap { overlap: min_overlap, axis: axes[min_axis_x] }
}

fn find_supports(bodies: &Bodies, body_a: usize, body_b: usize, normal: V, direction: f64) -> [Vertex; 2] {
    let a = &bodies.v[body_a];
    let verts = &bodies.v[body_b].vertices;
    let d = verts.len();
    let px = a.position.x;
    let py = a.position.y;
    let nx = normal.x * direction;
    let ny = normal.y * direction;
    let mut nearest = f64::MAX;
    let mut vertex_a = verts[0];
    for c in 0..d {
        let v = verts[c];
        let dist = nx * (px - v.x) + ny * (py - v.y);
        if dist < nearest {
            nearest = dist;
            vertex_a = v;
        }
    }
    let prev = verts[(d + vertex_a.index - 1) % d];
    let nearest2 = nx * (px - prev.x) + ny * (py - prev.y);
    let next = verts[(vertex_a.index + 1) % d];
    if nx * (px - next.x) + ny * (py - next.y) < nearest2 {
        [vertex_a, next]
    } else {
        [vertex_a, prev]
    }
}

/// Collision.collides(bodyA, bodyB, pairs). `existing` = whether the pair table already holds this pair.
pub fn collides(bodies: &Bodies, e: usize, t: usize, pairs: Option<&Pairs>) -> Option<Collision> {
    let (ea, ta) = (&bodies.v[e], &bodies.v[t]);
    let r = overlap_axes(&ea.vertices, &ta.vertices, &ea.axes);
    if r.overlap <= 0.0 {
        return None;
    }
    let a = overlap_axes(&ta.vertices, &ea.vertices, &ta.axes);
    if a.overlap <= 0.0 {
        return None;
    }
    let key = pair_key(ea.id, ta.id);
    let has_pair = pairs.map(|p| p.table.contains_key(&key)).unwrap_or(false);
    let (body_a, body_b) = if ea.id < ta.id { (e, t) } else { (t, e) };
    let mut o = Collision {
        pair: if has_pair { Some(key) } else { None },
        collided: true,
        body_a,
        body_b,
        parent_a: bodies.v[body_a].parent,
        parent_b: bodies.v[body_b].parent,
        depth: 0.0,
        normal: V { x: 0.0, y: 0.0 },
        tangent: V { x: 0.0, y: 0.0 },
        penetration: V { x: 0.0, y: 0.0 },
        supports: Vec::new(),
    };
    let ea = &bodies.v[body_a];
    let ta = &bodies.v[body_b];
    let c = if r.overlap < a.overlap { &r } else { &a };
    let f = c.axis;
    let vx = f.x;
    let vy = f.y;
    if vx * (ta.position.x - ea.position.x) + vy * (ta.position.y - ea.position.y) < 0.0 {
        o.normal.x = vx;
        o.normal.y = vy;
    } else {
        o.normal.x = -vx;
        o.normal.y = -vy;
    }
    o.tangent.x = -o.normal.y;
    o.tangent.y = o.normal.x;
    o.depth = c.overlap;
    o.penetration.x = o.normal.x * o.depth;
    o.penetration.y = o.normal.y * o.depth;
    let m = find_supports(bodies, body_a, body_b, o.normal, 1.0);
    let mut sup: Vec<Vertex> = Vec::new();
    if vertices::contains(&ea.vertices, V { x: m[0].x, y: m[0].y }) {
        sup.push(m[0]);
    }
    if vertices::contains(&ea.vertices, V { x: m[1].x, y: m[1].y }) {
        sup.push(m[1]);
    }
    // NOTE: Matter's _findSupports returns a shared module-level array, so after the second call `m` aliases `x`;
    // the final `p[g++] = m[0]` fallback therefore yields x[0] (a vertex of body A), not the first call's m[0].
    let mut aliased: Option<Vertex> = None;
    if sup.len() < 2 {
        let x = find_supports(bodies, body_b, body_a, o.normal, -1.0);
        aliased = Some(x[0]);
        if vertices::contains(&ta.vertices, V { x: x[0].x, y: x[0].y }) {
            sup.push(x[0]);
        }
        if sup.len() < 2 && vertices::contains(&ta.vertices, V { x: x[1].x, y: x[1].y }) {
            sup.push(x[1]);
        }
    }
    if sup.is_empty() {
        sup.push(aliased.unwrap_or(m[0]));
    }
    o.supports = sup.iter().map(|v| (v.body, v.index)).collect();
    Some(o)
}

// ---------------------------------------------------------------- Pair / Contact

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub body: usize,
    pub vindex: usize,
    pub normal_impulse: f64,
    pub tangent_impulse: f64,
}

#[derive(Clone, Debug)]
pub struct Pair {
    pub id: PairKey,
    pub body_a: usize,
    pub body_b: usize,
    pub collision: Collision,
    /// sparse JS array: slot -> contact
    pub contacts: Vec<Option<Contact>>,
    pub active_contacts: Vec<usize>,
    pub separation: f64,
    pub is_active: bool,
    pub confirmed_active: bool,
    pub is_sensor: bool,
    pub time_created: f64,
    pub time_updated: f64,
    pub inverse_mass: f64,
    pub friction: f64,
    pub friction_static: f64,
    pub restitution: f64,
    pub slop: f64,
}

impl Pair {
    pub fn create(bodies: &Bodies, c: Collision, timestamp: f64) -> Pair {
        let a = &bodies.v[c.body_a];
        let b = &bodies.v[c.body_b];
        let id = pair_key(a.id, b.id);
        let mut p = Pair {
            id,
            body_a: c.body_a,
            body_b: c.body_b,
            collision: c.clone(),
            contacts: Vec::new(),
            active_contacts: Vec::new(),
            separation: 0.0,
            is_active: true,
            confirmed_active: true,
            is_sensor: a.is_sensor || b.is_sensor,
            time_created: timestamp,
            time_updated: timestamp,
            inverse_mass: 0.0,
            friction: 0.0,
            friction_static: 0.0,
            restitution: 0.0,
            slop: 0.0,
        };
        p.update(bodies, c, timestamp);
        p
    }

    pub fn update(&mut self, bodies: &Bodies, mut c: Collision, timestamp: f64) {
        let s = &bodies.v[c.parent_a];
        let l = &bodies.v[c.parent_b];
        let n = s.vertices.len();
        self.is_active = true;
        self.time_updated = timestamp;
        self.separation = c.depth;
        self.inverse_mass = s.inverse_mass + l.inverse_mass;
        self.friction = if s.friction < l.friction { s.friction } else { l.friction };
        self.friction_static = if s.friction_static > l.friction_static { s.friction_static } else { l.friction_static };
        self.restitution = if s.restitution > l.restitution { s.restitution } else { l.restitution };
        self.slop = if s.slop > l.slop { s.slop } else { l.slop };
        c.pair = Some(self.id);
        self.active_contacts.clear();
        let parent_a_idx = c.parent_a;
        for &(vb, vi) in &c.supports {
            let slot = if vb == parent_a_idx { vi } else { n + vi };
            if slot >= self.contacts.len() {
                self.contacts.resize(slot + 1, None);
            }
            if self.contacts[slot].is_none() {
                self.contacts[slot] = Some(Contact { body: vb, vindex: vi, normal_impulse: 0.0, tangent_impulse: 0.0 });
            }
            self.active_contacts.push(slot);
        }
        self.collision = c;
    }

    pub fn set_active(&mut self, active: bool, timestamp: f64) {
        if active {
            self.is_active = true;
            self.time_updated = timestamp;
        } else {
            self.is_active = false;
            self.active_contacts.clear();
        }
    }
}

#[derive(Default)]
pub struct Pairs {
    pub table: HashMap<PairKey, usize>,
    pub list: Vec<Pair>,
    pub collision_start: Vec<PairKey>,
    pub collision_active: Vec<PairKey>,
    pub collision_end: Vec<Pair>,
}

impl Pairs {
    pub fn new() -> Self {
        Self::default()
    }

    fn reindex(&mut self) {
        self.table.clear();
        for (i, p) in self.list.iter().enumerate() {
            self.table.insert(p.id, i);
        }
    }

    /// Pairs.update(pairs, collisions, timestamp)
    pub fn update(&mut self, bodies: &Bodies, collisions: Vec<Collision>, timestamp: f64) {
        self.collision_start.clear();
        self.collision_end.clear();
        self.collision_active.clear();
        for p in self.list.iter_mut() {
            p.confirmed_active = false;
        }
        for c in collisions {
            if let Some(key) = c.pair {
                let idx = *self.table.get(&key).expect("pair in table");
                if self.list[idx].is_active {
                    self.collision_active.push(key);
                } else {
                    self.collision_start.push(key);
                }
                self.list[idx].update(bodies, c, timestamp);
                self.list[idx].confirmed_active = true;
            } else {
                let p = Pair::create(bodies, c, timestamp);
                let key = p.id;
                self.table.insert(key, self.list.len());
                self.collision_start.push(key);
                self.list.push(p);
            }
        }
        let mut remove: Vec<usize> = Vec::new();
        for i in 0..self.list.len() {
            if !self.list[i].confirmed_active {
                let ra = &bodies.v[self.list[i].collision.body_a];
                let rb = &bodies.v[self.list[i].collision.body_b];
                if (!ra.is_sleeping && !ra.is_static) || (!rb.is_sleeping && !rb.is_static) || (ra.is_static && rb.is_static) {
                    self.list[i].set_active(false, timestamp);
                    self.collision_end.push(self.list[i].clone());
                    remove.push(i);
                }
            }
        }
        if !remove.is_empty() {
            for (c, &orig) in remove.iter().enumerate() {
                let s = orig - c;
                self.list.remove(s);
            }
            self.reindex();
        }
    }

    pub fn clear(&mut self) {
        self.table.clear();
        self.list.clear();
        self.collision_start.clear();
        self.collision_active.clear();
        self.collision_end.clear();
    }

    pub fn get(&self, key: &PairKey) -> Option<&Pair> {
        self.table.get(key).map(|&i| &self.list[i])
    }
}

/// Sleeping.afterCollisions
pub fn sleeping_after_collisions(bodies: &mut Bodies, pairs: &[Pair], time_scale: f64) {
    let ts3 = time_scale * time_scale * time_scale;
    for r in pairs {
        if r.is_active {
            let s = r.collision.body_a;
            let l = r.collision.body_b;
            let s = bodies.v[s].parent;
            let l = bodies.v[l].parent;
            let (sb, lb) = (&bodies.v[s], &bodies.v[l]);
            if !(sb.is_sleeping && lb.is_sleeping || sb.is_static || lb.is_static) && (sb.is_sleeping || lb.is_sleeping) {
                let c = if sb.is_sleeping && !sb.is_static { s } else { l };
                let u = if c == s { l } else { s };
                let (cs, us) = (bodies.v[c].is_static, bodies.v[u].motion);
                if !cs && us > MOTION_WAKE_THRESHOLD * ts3 {
                    sleeping_set(&mut bodies.v[c], false);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- Detector

#[derive(Default)]
pub struct Detector {
    pub bodies: Vec<usize>,
}

pub fn can_collide(a: &CollisionFilter, b: &CollisionFilter) -> bool {
    if a.group == b.group && a.group != 0 {
        a.group > 0
    } else {
        (a.mask & b.category) != 0 && (b.mask & a.category) != 0
    }
}

impl Detector {
    pub fn set_bodies(&mut self, list: &[usize]) {
        self.bodies = list.to_vec();
    }

    pub fn clear(&mut self) {
        self.bodies.clear();
    }

    pub fn collisions(&mut self, bodies: &Bodies, pairs: &Pairs) -> Vec<Collision> {
        let mut out = Vec::new();
        // stable sort by bounds.min.x (V8 sort is stable)
        self.bodies.sort_by(|&a, &b| {
            let d = bodies.v[a].bounds.min.x - bodies.v[b].bounds.min.x;
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        let s = &self.bodies;
        let l = s.len();
        for t in 0..l {
            let d = &bodies.v[s[t]];
            let f = d.bounds.max.x;
            let v = d.bounds.max.y;
            let y = d.bounds.min.y;
            let m = d.is_static || d.is_sleeping;
            let g = d.parts.len();
            let x = g == 1;
            for n in (t + 1)..l {
                let h = &bodies.v[s[n]];
                if h.bounds.min.x > f {
                    break;
                }
                if !(v < h.bounds.min.y || y > h.bounds.max.y)
                    && (!m || (!h.is_static && !h.is_sleeping))
                    && can_collide(&d.collision_filter, &h.collision_filter)
                {
                    let b = h.parts.len();
                    if x && b == 1 {
                        if let Some(c) = collides(bodies, s[t], s[n], Some(pairs)) {
                            out.push(c);
                        }
                    } else {
                        let sp = if b > 1 { 1 } else { 0 };
                        let w0 = if g > 1 { 1 } else { 0 };
                        for w in w0..g {
                            let ai = d.parts[w];
                            let pb = bodies.v[ai].bounds;
                            for pp in sp..b {
                                let bi = h.parts[pp];
                                let mb = bodies.v[bi].bounds;
                                if pb.min.x > mb.max.x || pb.max.x < mb.min.x || pb.max.y < mb.min.y || pb.min.y > mb.max.y {
                                    continue;
                                }
                                if let Some(c) = collides(bodies, ai, bi, Some(pairs)) {
                                    out.push(c);
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- Resolver

pub const RESTING_THRESH: f64 = 4.0;
pub const RESTING_THRESH_TANGENT: f64 = 6.0;
pub const POSITION_DAMPEN: f64 = 0.9;
pub const POSITION_WARMING: f64 = 0.8;
pub const FRICTION_NORMAL_MULTIPLIER: f64 = 5.0;

pub fn pre_solve_position(bodies: &mut Bodies, list: &[Pair]) {
    for n in list {
        if n.is_active {
            let i = n.active_contacts.len() as i32;
            bodies.v[n.collision.parent_a].total_contacts += i;
            bodies.v[n.collision.parent_b].total_contacts += i;
        }
    }
}

pub fn solve_position(bodies: &mut Bodies, list: &mut [Pair], time_scale: f64) {
    let d = POSITION_DAMPEN;
    for o in list.iter_mut() {
        if o.is_active && !o.is_sensor {
            let r = &o.collision;
            let a = &bodies.v[r.parent_a];
            let s = &bodies.v[r.parent_b];
            let l = r.normal;
            o.separation = l.x * (s.position_impulse.x + r.penetration.x - a.position_impulse.x)
                + l.y * (s.position_impulse.y + r.penetration.y - a.position_impulse.y);
        }
    }
    for o in list.iter() {
        if o.is_active && !o.is_sensor {
            let r = &o.collision;
            let (pa, pb) = (r.parent_a, r.parent_b);
            let l = r.normal;
            let mut u = (o.separation - o.slop) * time_scale;
            if bodies.v[pa].is_static || bodies.v[pb].is_static {
                u *= 2.0;
            }
            if !(bodies.v[pa].is_static || bodies.v[pa].is_sleeping) {
                let c = d / bodies.v[pa].total_contacts as f64;
                bodies.v[pa].position_impulse.x += l.x * u * c;
                bodies.v[pa].position_impulse.y += l.y * u * c;
            }
            if !(bodies.v[pb].is_static || bodies.v[pb].is_sleeping) {
                let c = d / bodies.v[pb].total_contacts as f64;
                bodies.v[pb].position_impulse.x -= l.x * u * c;
                bodies.v[pb].position_impulse.y -= l.y * u * c;
            }
        }
    }
}

pub fn post_solve_position(bodies: &mut Bodies, list: &[usize]) {
    let t = POSITION_WARMING;
    for &bi in list {
        let (d, p, f, parts) = {
            let c = &mut bodies.v[bi];
            c.total_contacts = 0;
            (c.position_impulse.x, c.position_impulse.y, c.velocity, c.parts.clone())
        };
        if d != 0.0 || p != 0.0 {
            let u = bodies.v[bi].position_impulse;
            for pi in parts {
                let y = &mut bodies.v[pi];
                vertices::translate(&mut y.vertices, u, 1.0);
                let verts = y.vertices.clone();
                y.bounds.update(&verts, Some(f));
                y.position.x += d;
                y.position.y += p;
            }
            let c = &mut bodies.v[bi];
            c.position_prev.x += d;
            c.position_prev.y += p;
            if d * f.x + p * f.y < 0.0 {
                c.position_impulse.x = 0.0;
                c.position_impulse.y = 0.0;
            } else {
                c.position_impulse.x *= t;
                c.position_impulse.y *= t;
            }
        }
    }
}

pub fn pre_solve_velocity(bodies: &mut Bodies, list: &mut [Pair]) {
    for o in list.iter_mut() {
        if o.is_active && !o.is_sensor {
            let (pa, pb) = (o.collision.parent_a, o.collision.parent_b);
            let u = o.collision.normal;
            let d = o.collision.tangent;
            for &slot in &o.active_contacts {
                let p = o.contacts[slot].unwrap();
                let f = bodies.v[p.body].vertices[p.vindex];
                let v = p.normal_impulse;
                let y = p.tangent_impulse;
                if v != 0.0 || y != 0.0 {
                    let m = u.x * v + d.x * y;
                    let g = u.y * v + d.y * y;
                    {
                        let l = &mut bodies.v[pa];
                        if !(l.is_static || l.is_sleeping) {
                            l.position_prev.x += m * l.inverse_mass;
                            l.position_prev.y += g * l.inverse_mass;
                            l.angle_prev += l.inverse_inertia * ((f.x - l.position.x) * g - (f.y - l.position.y) * m);
                        }
                    }
                    {
                        let c = &mut bodies.v[pb];
                        if !(c.is_static || c.is_sleeping) {
                            c.position_prev.x -= m * c.inverse_mass;
                            c.position_prev.y -= g * c.inverse_mass;
                            c.angle_prev -= c.inverse_inertia * ((f.x - c.position.x) * g - (f.y - c.position.y) * m);
                        }
                    }
                }
            }
        }
    }
}

pub fn solve_velocity(bodies: &mut Bodies, list: &mut [Pair], time_scale: f64) {
    let s = time_scale * time_scale;
    let l = RESTING_THRESH * s;
    let c = FRICTION_NORMAL_MULTIPLIER;
    let u = RESTING_THRESH_TANGENT * s;
    let d = f64::MAX;
    for f in list.iter_mut() {
        if f.is_active && !f.is_sensor {
            let (pa, pb) = (f.collision.parent_a, f.collision.parent_b);
            let h = f.collision.normal.x;
            let b = f.collision.normal.y;
            let sx = f.collision.tangent.x;
            let w = f.collision.tangent.y;
            let pcount = f.active_contacts.len();
            let cc = 1.0 / pcount as f64;
            let bsum = bodies.v[pa].inverse_mass + bodies.v[pb].inverse_mass;
            let m = f.friction * f.friction_static * c * s;
            {
                let y = &mut bodies.v[pa];
                y.velocity.x = y.position.x - y.position_prev.x;
                y.velocity.y = y.position.y - y.position_prev.y;
                y.angular_velocity = y.angle - y.angle_prev;
            }
            {
                let mm = &mut bodies.v[pb];
                mm.velocity.x = mm.position.x - mm.position_prev.x;
                mm.velocity.y = mm.position.y - mm.position_prev.y;
                mm.angular_velocity = mm.angle - mm.angle_prev;
            }
            for ai in 0..pcount {
                let slot = f.active_contacts[ai];
                let mut k = f.contacts[slot].unwrap();
                let vtx = bodies.v[k.body].vertices[k.vindex];
                let (y_pos, y_vel, y_av, y_ii, y_im) = {
                    let y = &bodies.v[pa];
                    (y.position, y.velocity, y.angular_velocity, y.inverse_inertia, y.inverse_mass)
                };
                let (m_pos, m_vel, m_av, m_ii, m_im) = {
                    let mm = &bodies.v[pb];
                    (mm.position, mm.velocity, mm.angular_velocity, mm.inverse_inertia, mm.inverse_mass)
                };
                let i_ = vtx.x - y_pos.x;
                let t_ = vtx.y - y_pos.y;
                let r_ = vtx.x - m_pos.x;
                let e_ = vtx.y - m_pos.y;
                let v_ = y_vel.x - t_ * y_av;
                let l_ = y_vel.y + i_ * y_av;
                let o_ = v_ - (m_vel.x - e_ * m_av);
                let d_ = l_ - (m_vel.y + r_ * m_av);
                let ff = h * o_ + b * d_;
                let hh = sx * o_ + w * d_;
                let j = f.separation + ff;
                let mut q = if j < 1.0 { j } else { 1.0 };
                q = if j < 0.0 { 0.0 } else { q };
                let ww = q * m;
                let mut n: f64;
                let o: f64;
                if hh > ww || -hh > ww {
                    o = if hh > 0.0 { hh } else { -hh };
                    n = f.friction * (if hh > 0.0 { 1.0 } else { -1.0 }) * s;
                    if n < -o {
                        n = -o;
                    } else if n > o {
                        n = o;
                    }
                } else {
                    n = hh;
                    o = d;
                }
                let g_ = i_ * b - t_ * h;
                let n_ = r_ * b - e_ * h;
                let uu = cc / (bsum + y_ii * g_ * g_ + m_ii * n_ * n_);
                let mut z = (1.0 + f.restitution) * ff * uu;
                n *= uu;
                if ff * ff > l && ff < 0.0 {
                    k.normal_impulse = 0.0;
                } else {
                    let xx = k.normal_impulse;
                    k.normal_impulse += z;
                    k.normal_impulse = k.normal_impulse.min(0.0);
                    z = k.normal_impulse - xx;
                }
                if hh * hh > u {
                    k.tangent_impulse = 0.0;
                } else {
                    let qq = k.tangent_impulse;
                    k.tangent_impulse += n;
                    if k.tangent_impulse < -o {
                        k.tangent_impulse = -o;
                    }
                    if k.tangent_impulse > o {
                        k.tangent_impulse = o;
                    }
                    n = k.tangent_impulse - qq;
                }
                f.contacts[slot] = Some(k);
                let yy = h * z + sx * n;
                let zz = b * z + w * n;
                {
                    let y = &mut bodies.v[pa];
                    if !(y.is_static || y.is_sleeping) {
                        y.position_prev.x += yy * y_im;
                        y.position_prev.y += zz * y_im;
                        y.angle_prev += (i_ * zz - t_ * yy) * y_ii;
                    }
                }
                {
                    let mm = &mut bodies.v[pb];
                    if !(mm.is_static || mm.is_sleeping) {
                        mm.position_prev.x -= yy * m_im;
                        mm.position_prev.y -= zz * m_im;
                        mm.angle_prev -= (r_ * zz - e_ * yy) * m_ii;
                    }
                }
            }
        }
    }
}
