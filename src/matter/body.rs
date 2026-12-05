//! Body + Sleeping (ported from the bundled Matter.js). Bodies live in an arena (`Vec<Body>`), referenced by index.

use super::common;
use super::geometry::{axes, vector as vec, vertices, Bounds, Vertex, V};

pub const INERTIA_SCALE: f64 = 4.0;

#[derive(Clone, Copy, Debug)]
pub struct CollisionFilter {
    pub category: u32,
    pub mask: u32,
    pub group: i32,
}

impl Default for CollisionFilter {
    fn default() -> Self {
        CollisionFilter { category: 1, mask: 0xFFFF_FFFF, group: 0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Original {
    pub restitution: f64,
    pub friction: f64,
    pub mass: f64,
    pub inertia: f64,
    pub density: f64,
    pub inverse_mass: f64,
    pub inverse_inertia: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintImpulse {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}

#[derive(Clone, Debug)]
pub struct Body {
    pub id: u32,
    pub label: String,
    pub parts: Vec<usize>,
    pub angle: f64,
    pub vertices: Vec<Vertex>,
    pub position: V,
    pub force: V,
    pub torque: f64,
    pub position_impulse: V,
    pub constraint_impulse: ConstraintImpulse,
    pub total_contacts: i32,
    pub speed: f64,
    pub angular_speed: f64,
    pub velocity: V,
    pub angular_velocity: f64,
    pub is_sensor: bool,
    pub is_static: bool,
    pub is_sleeping: bool,
    pub motion: f64,
    pub sleep_threshold: f64,
    pub sleep_counter: f64,
    pub density: f64,
    pub restitution: f64,
    pub friction: f64,
    pub friction_static: f64,
    pub friction_air: f64,
    pub collision_filter: CollisionFilter,
    pub slop: f64,
    pub time_scale: f64,
    pub bounds: Bounds,
    pub circle_radius: f64,
    pub position_prev: V,
    pub angle_prev: f64,
    pub parent: usize,
    pub axes: Vec<V>,
    pub area: f64,
    pub mass: f64,
    pub inertia: f64,
    pub inverse_mass: f64,
    pub inverse_inertia: f64,
    pub original: Option<Original>,
    /// game-side payload (n-gon attaches its own data to bodies)
    pub user: u64,
}

/// Options accepted by Body.create (every field optional, like the JS options object).
#[derive(Clone, Debug, Default)]
pub struct BodyOptions {
    pub label: Option<String>,
    pub position: Option<V>,
    pub angle: Option<f64>,
    pub vertices: Option<Vec<V>>,
    pub parts: Option<Vec<usize>>,
    pub is_static: Option<bool>,
    pub is_sensor: Option<bool>,
    pub is_sleeping: Option<bool>,
    pub density: Option<f64>,
    pub restitution: Option<f64>,
    pub friction: Option<f64>,
    pub friction_static: Option<f64>,
    pub friction_air: Option<f64>,
    pub slop: Option<f64>,
    pub time_scale: Option<f64>,
    pub sleep_threshold: Option<f64>,
    pub circle_radius: Option<f64>,
    pub collision_filter: Option<CollisionFilter>,
    pub force: Option<V>,
    pub velocity: Option<V>,
    pub mass: Option<f64>,
    pub inertia: Option<f64>,
    pub area: Option<f64>,
    pub axes: Option<Vec<V>>,
    pub user: Option<u64>,
}

pub struct Bodies {
    pub v: Vec<Body>,
}

impl Default for Bodies {
    fn default() -> Self {
        Bodies { v: Vec::new() }
    }
}

impl std::ops::Index<usize> for Bodies {
    type Output = Body;
    fn index(&self, i: usize) -> &Body {
        &self.v[i]
    }
}
impl std::ops::IndexMut<usize> for Bodies {
    fn index_mut(&mut self, i: usize) -> &mut Body {
        &mut self.v[i]
    }
}

const DEFAULT_VERTS: [V; 4] = [V { x: 0.0, y: 0.0 }, V { x: 40.0, y: 0.0 }, V { x: 40.0, y: 40.0 }, V { x: 0.0, y: 40.0 }];

impl Bodies {
    pub fn new() -> Self {
        Self::default()
    }

    /// Body.create(options). Returns the arena index.
    pub fn create(&mut self, o: &BodyOptions) -> usize {
        let idx = self.v.len();
        let position = o.position.unwrap_or(V { x: 0.0, y: 0.0 });
        let verts_in: Vec<V> = o.vertices.clone().unwrap_or_else(|| DEFAULT_VERTS.to_vec());
        let mut b = Body {
            id: common::next_id(),
            label: o.label.clone().unwrap_or_else(|| "Body".to_string()),
            parts: Vec::new(),
            angle: o.angle.unwrap_or(0.0),
            vertices: Vec::new(),
            position,
            force: o.force.unwrap_or(V { x: 0.0, y: 0.0 }),
            torque: 0.0,
            position_impulse: V { x: 0.0, y: 0.0 },
            constraint_impulse: ConstraintImpulse::default(),
            total_contacts: 0,
            speed: 0.0,
            angular_speed: 0.0,
            velocity: o.velocity.unwrap_or(V { x: 0.0, y: 0.0 }),
            angular_velocity: 0.0,
            is_sensor: o.is_sensor.unwrap_or(false),
            is_static: o.is_static.unwrap_or(false),
            is_sleeping: o.is_sleeping.unwrap_or(false),
            motion: 0.0,
            sleep_threshold: o.sleep_threshold.unwrap_or(60.0),
            sleep_counter: 0.0,
            density: o.density.unwrap_or(0.001),
            restitution: o.restitution.unwrap_or(0.0),
            friction: o.friction.unwrap_or(0.1),
            friction_static: o.friction_static.unwrap_or(0.5),
            friction_air: o.friction_air.unwrap_or(0.01),
            collision_filter: o.collision_filter.unwrap_or_default(),
            slop: o.slop.unwrap_or(0.05),
            time_scale: o.time_scale.unwrap_or(1.0),
            bounds: Bounds::default(),
            circle_radius: o.circle_radius.unwrap_or(0.0),
            position_prev: position,
            angle_prev: 0.0,
            parent: idx,
            axes: Vec::new(),
            area: 0.0,
            mass: 0.0,
            inertia: 0.0,
            inverse_mass: 0.0,
            inverse_inertia: 0.0,
            original: None,
            user: o.user.unwrap_or(0),
        };
        // JS: vertices option is stored raw first; `Body.set` below recreates with body ref.
        b.vertices = vertices::create(&verts_in, idx);
        b.bounds = Bounds::create(&b.vertices);
        b.angle_prev = b.angle; // anglePrev: e.anglePrev || e.angle
        self.v.push(b);

        // Body.set(e, { bounds, positionPrev, anglePrev, vertices, parts, isStatic, isSleeping, parent })
        self.set_vertices_from_points(idx, &verts_in);
        self.set_parts_initial(idx, o.parts.as_deref());
        let is_static = self.v[idx].is_static;
        // JS Body.set(isStatic) runs setStatic even for false (no-op when no _original)
        self.set_static(idx, is_static);
        let sleeping = self.v[idx].is_sleeping;
        sleeping_set(&mut self.v[idx], sleeping);
        self.v[idx].parent = idx;

        // e.vertices rotated by angle about position; axes rotated; bounds updated
        let (angle, position, velocity) = {
            let b = &self.v[idx];
            (b.angle, b.position, b.velocity)
        };
        {
            let b = &mut self.v[idx];
            vertices::rotate(&mut b.vertices, angle, position);
            axes::rotate(&mut b.axes, angle);
            let verts = b.vertices.clone();
            b.bounds.update(&verts, Some(velocity));
        }
        // Body.set(e, { axes: t.axes||e.axes, area: t.area||e.area, mass: t.mass||e.mass, inertia: t.inertia||e.inertia })
        // NOTE: the object literal is evaluated BEFORE the sets run (setMass clobbers inertia, setInertia restores it).
        let axes_v = o.axes.clone().unwrap_or_else(|| self.v[idx].axes.clone());
        let area_v = match o.area {
            Some(a) if a != 0.0 && !a.is_nan() => a,
            _ => self.v[idx].area,
        };
        let mass_v = match o.mass {
            Some(m) if m != 0.0 && !m.is_nan() => m,
            _ => self.v[idx].mass,
        };
        let inertia_v = match o.inertia {
            Some(i) if i != 0.0 && !i.is_nan() => i,
            _ => self.v[idx].inertia,
        };
        self.v[idx].axes = axes_v;
        self.v[idx].area = area_v;
        self.set_mass(idx, mass_v);
        self.set_inertia(idx, inertia_v);
        // render side-effects in JS (sprite offsets, Common.choose for fill) – the seeded random is consumed
        let is_static_now = self.v[idx].is_static;
        if !is_static_now {
            common::choose_index(5);
        }
        idx
    }

    fn set_vertices_from_points(&mut self, idx: usize, pts: &[V]) {
        let verts = vertices::create(pts, idx);
        self.set_vertices_raw(idx, verts);
    }

    /// Body.setVertices when given vertices that already belong to the body (or freshly created)
    fn set_vertices_raw(&mut self, idx: usize, verts: Vec<Vertex>) {
        {
            let b = &mut self.v[idx];
            b.vertices = verts;
            b.axes = axes::from_vertices(&b.vertices);
            b.area = vertices::area(&b.vertices, false);
        }
        let (density, area) = (self.v[idx].density, self.v[idx].area);
        self.set_mass(idx, density * area);
        let n = vertices::centre(&self.v[idx].vertices);
        vertices::translate(&mut self.v[idx].vertices, n, -1.0);
        let mass = self.v[idx].mass;
        let inertia = INERTIA_SCALE * vertices::inertia(&self.v[idx].vertices, mass);
        self.set_inertia(idx, inertia);
        let pos = self.v[idx].position;
        vertices::translate(&mut self.v[idx].vertices, pos, 1.0);
        let b = &mut self.v[idx];
        let verts = b.vertices.clone();
        b.bounds.update(&verts, Some(b.velocity));
    }

    pub fn set_vertices(&mut self, idx: usize, pts: &[V]) {
        let verts = vertices::create(pts, idx);
        self.set_vertices_raw(idx, verts);
    }

    fn set_parts_initial(&mut self, idx: usize, parts: Option<&[usize]>) {
        match parts {
            None => {
                self.v[idx].parts = vec![idx];
            }
            Some(p) => {
                let p: Vec<usize> = p.to_vec();
                self.set_parts(idx, &p, true);
            }
        }
    }

    pub fn set_static(&mut self, idx: usize, is_static: bool) {
        let parts = self.v[idx].parts.clone();
        for pi in parts {
            let p = &mut self.v[pi];
            p.is_static = is_static;
            if is_static {
                p.original = Some(Original {
                    restitution: p.restitution,
                    friction: p.friction,
                    mass: p.mass,
                    inertia: p.inertia,
                    density: p.density,
                    inverse_mass: p.inverse_mass,
                    inverse_inertia: p.inverse_inertia,
                });
                p.restitution = 0.0;
                p.friction = 1.0;
                p.mass = f64::INFINITY;
                p.inertia = f64::INFINITY;
                p.density = f64::INFINITY;
                p.inverse_mass = 0.0;
                p.inverse_inertia = 0.0;
                p.position_prev.x = p.position.x;
                p.position_prev.y = p.position.y;
                p.angle_prev = p.angle;
                p.angular_velocity = 0.0;
                p.speed = 0.0;
                p.angular_speed = 0.0;
                p.motion = 0.0;
            } else if let Some(o) = p.original.take() {
                p.restitution = o.restitution;
                p.friction = o.friction;
                p.mass = o.mass;
                p.inertia = o.inertia;
                p.density = o.density;
                p.inverse_mass = o.inverse_mass;
                p.inverse_inertia = o.inverse_inertia;
            }
        }
    }

    pub fn set_mass(&mut self, idx: usize, mass: f64) {
        let b = &mut self.v[idx];
        let moment = b.inertia / (b.mass / 6.0);
        b.inertia = moment * (mass / 6.0);
        b.inverse_inertia = 1.0 / b.inertia;
        b.mass = mass;
        b.inverse_mass = 1.0 / b.mass;
        b.density = b.mass / b.area;
    }

    pub fn set_density(&mut self, idx: usize, density: f64) {
        let area = self.v[idx].area;
        self.set_mass(idx, density * area);
        self.v[idx].density = density;
    }

    pub fn set_inertia(&mut self, idx: usize, inertia: f64) {
        let b = &mut self.v[idx];
        b.inertia = inertia;
        b.inverse_inertia = 1.0 / b.inertia;
    }

    /// Body.setParts(body, bodies, autoHull)
    pub fn set_parts(&mut self, idx: usize, parts_in: &[usize], auto_hull: bool) {
        let parts_in: Vec<usize> = parts_in.to_vec();
        self.v[idx].parts.clear();
        self.v[idx].parts.push(idx);
        self.v[idx].parent = idx;
        for &p in &parts_in {
            if p != idx {
                self.v[p].parent = idx;
                self.v[idx].parts.push(p);
            }
        }
        if self.v[idx].parts.len() == 1 {
            return;
        }
        if auto_hull {
            let mut all: Vec<V> = Vec::new();
            for &p in &parts_in {
                for vx in &self.v[p].vertices {
                    all.push(V { x: vx.x, y: vx.y });
                }
            }
            vertices::clockwise_sort(&mut all);
            let hull = vertices::hull(&all);
            let hull_centre = vertices::centre_pts(&hull);
            self.set_vertices(idx, &hull);
            vertices::translate(&mut self.v[idx].vertices, hull_centre, 1.0);
        }
        let total = self.total_properties(idx);
        {
            let b = &mut self.v[idx];
            b.area = total.1;
            b.parent = idx;
            b.position.x = total.3.x;
            b.position.y = total.3.y;
            b.position_prev.x = total.3.x;
            b.position_prev.y = total.3.y;
        }
        self.set_mass(idx, total.0);
        self.set_inertia(idx, total.2);
        self.set_position(idx, total.3);
    }

    /// returns (mass, area, inertia, centre)
    fn total_properties(&self, idx: usize) -> (f64, f64, f64, V) {
        let b = &self.v[idx];
        let mut mass = 0.0;
        let mut area = 0.0;
        let mut inertia = 0.0;
        let mut centre = V { x: 0.0, y: 0.0 };
        let start = if b.parts.len() == 1 { 0 } else { 1 };
        for i in start..b.parts.len() {
            let p = &self.v[b.parts[i]];
            let m = if p.mass != f64::INFINITY { p.mass } else { 1.0 };
            mass += m;
            area += p.area;
            inertia += p.inertia;
            centre = vec::add(centre, vec::mult(p.position, m));
        }
        centre = vec::div(centre, mass);
        (mass, area, inertia, centre)
    }

    pub fn set_centre(&mut self, idx: usize, centre: V, relative: bool) {
        let b = &mut self.v[idx];
        if relative {
            b.position_prev.x += centre.x;
            b.position_prev.y += centre.y;
            b.position.x += centre.x;
            b.position.y += centre.y;
        } else {
            b.position_prev.x = centre.x - (b.position.x - b.position_prev.x);
            b.position_prev.y = centre.y - (b.position.y - b.position_prev.y);
            b.position.x = centre.x;
            b.position.y = centre.y;
        }
    }

    pub fn set_position(&mut self, idx: usize, position: V) {
        let n = vec::sub(position, self.v[idx].position);
        self.v[idx].position_prev.x += n.x;
        self.v[idx].position_prev.y += n.y;
        let parts = self.v[idx].parts.clone();
        let vel = self.v[idx].velocity;
        for pi in parts {
            let p = &mut self.v[pi];
            p.position.x += n.x;
            p.position.y += n.y;
            vertices::translate(&mut p.vertices, n, 1.0);
            let verts = p.vertices.clone();
            p.bounds.update(&verts, Some(vel));
        }
    }

    pub fn set_angle(&mut self, idx: usize, angle: f64) {
        let n = angle - self.v[idx].angle;
        self.v[idx].angle_prev += n;
        let parts = self.v[idx].parts.clone();
        let vel = self.v[idx].velocity;
        let pos = self.v[idx].position;
        for (i, pi) in parts.iter().enumerate() {
            let p = &mut self.v[*pi];
            p.angle += n;
            vertices::rotate(&mut p.vertices, n, pos);
            axes::rotate(&mut p.axes, n);
            let verts = p.vertices.clone();
            p.bounds.update(&verts, Some(vel));
            if i > 0 {
                p.position = vec::rotate_about(p.position, n, pos);
            }
        }
    }

    pub fn set_velocity(&mut self, idx: usize, velocity: V) {
        let b = &mut self.v[idx];
        b.position_prev.x = b.position.x - velocity.x;
        b.position_prev.y = b.position.y - velocity.y;
        b.velocity.x = velocity.x;
        b.velocity.y = velocity.y;
        b.speed = vec::magnitude(b.velocity);
    }

    pub fn set_angular_velocity(&mut self, idx: usize, velocity: f64) {
        let b = &mut self.v[idx];
        b.angle_prev = b.angle - velocity;
        b.angular_velocity = velocity;
        b.angular_speed = b.angular_velocity.abs();
    }

    pub fn translate(&mut self, idx: usize, t: V) {
        let p = vec::add(self.v[idx].position, t);
        self.set_position(idx, p);
    }

    pub fn rotate(&mut self, idx: usize, rotation: f64, point: Option<V>) {
        if let Some(pt) = point {
            let c = crate::matter::fmath::cos(rotation);
            let s = crate::matter::fmath::sin(rotation);
            let dx = self.v[idx].position.x - pt.x;
            let dy = self.v[idx].position.y - pt.y;
            self.set_position(idx, V { x: pt.x + (dx * c - dy * s), y: pt.y + (dx * s + dy * c) });
            let a = self.v[idx].angle + rotation;
            self.set_angle(idx, a);
        } else {
            let a = self.v[idx].angle + rotation;
            self.set_angle(idx, a);
        }
    }

    pub fn scale(&mut self, idx: usize, sx: f64, sy: f64, point: Option<V>) {
        let point = point.unwrap_or(self.v[idx].position);
        let mut total_area = 0.0;
        let mut total_inertia = 0.0;
        let parts = self.v[idx].parts.clone();
        let density = self.v[idx].density;
        let vel = self.v[idx].velocity;
        for (i, &pi) in parts.iter().enumerate() {
            {
                let p = &mut self.v[pi];
                vertices::scale(&mut p.vertices, sx, sy, Some(point));
                p.axes = axes::from_vertices(&p.vertices);
                p.area = vertices::area(&p.vertices, false);
            }
            let area = self.v[pi].area;
            self.set_mass(pi, density * area);
            let ppos = self.v[pi].position;
            vertices::translate(&mut self.v[pi].vertices, V { x: -ppos.x, y: -ppos.y }, 1.0);
            let mass = self.v[pi].mass;
            let inertia = INERTIA_SCALE * vertices::inertia(&self.v[pi].vertices, mass);
            self.set_inertia(pi, inertia);
            vertices::translate(&mut self.v[pi].vertices, V { x: ppos.x, y: ppos.y }, 1.0);
            if i > 0 {
                total_area += self.v[pi].area;
                total_inertia += self.v[pi].inertia;
            }
            let p = &mut self.v[pi];
            p.position.x = point.x + (p.position.x - point.x) * sx;
            p.position.y = point.y + (p.position.y - point.y) * sy;
            let verts = p.vertices.clone();
            p.bounds.update(&verts, Some(vel));
        }
        if self.v[idx].parts.len() > 1 {
            self.v[idx].area = total_area;
            if !self.v[idx].is_static {
                self.set_mass(idx, density * total_area);
                self.set_inertia(idx, total_inertia);
            }
        }
        let b = &mut self.v[idx];
        if b.circle_radius != 0.0 {
            if sx == sy {
                b.circle_radius *= sx;
            } else {
                b.circle_radius = 0.0; // JS sets null
            }
        }
    }

    /// Body.update(body, deltaTime, timeScale, correction)
    pub fn update(&mut self, idx: usize, delta_time: f64, time_scale: f64, correction: f64) {
        let (angular_velocity, vel, pos) = {
            let b = &mut self.v[idx];
            let dt_sq = (delta_time * time_scale * b.time_scale).powi(2);
            let friction_air = 1.0 - b.friction_air * time_scale * b.time_scale;
            let vx = b.position.x - b.position_prev.x;
            let vy = b.position.y - b.position_prev.y;
            b.velocity.x = vx * friction_air * correction + b.force.x / b.mass * dt_sq;
            b.velocity.y = vy * friction_air * correction + b.force.y / b.mass * dt_sq;
            b.position_prev.x = b.position.x;
            b.position_prev.y = b.position.y;
            b.position.x += b.velocity.x;
            b.position.y += b.velocity.y;
            b.angular_velocity = (b.angle - b.angle_prev) * friction_air * correction + b.torque / b.inertia * dt_sq;
            b.angle_prev = b.angle;
            b.angle += b.angular_velocity;
            b.speed = vec::magnitude(b.velocity);
            b.angular_speed = b.angular_velocity.abs();
            (b.angular_velocity, b.velocity, b.position)
        };
        let parts = self.v[idx].parts.clone();
        for (i, &pi) in parts.iter().enumerate() {
            let p = &mut self.v[pi];
            vertices::translate(&mut p.vertices, vel, 1.0);
            if i > 0 {
                p.position.x += vel.x;
                p.position.y += vel.y;
            }
            if angular_velocity != 0.0 {
                vertices::rotate(&mut p.vertices, angular_velocity, pos);
                axes::rotate(&mut p.axes, angular_velocity);
                if i > 0 {
                    p.position = vec::rotate_about(p.position, angular_velocity, pos);
                }
            }
            let verts = p.vertices.clone();
            p.bounds.update(&verts, Some(vel));
        }
    }

    pub fn apply_force(&mut self, idx: usize, position: V, force: V) {
        let b = &mut self.v[idx];
        b.force.x += force.x;
        b.force.y += force.y;
        let ox = position.x - b.position.x;
        let oy = position.y - b.position.y;
        b.torque += ox * force.y - oy * force.x;
    }
}

/// Sleeping.set(body, isSleeping)
pub fn sleeping_set(b: &mut Body, is_sleeping: bool) {
    if is_sleeping {
        b.is_sleeping = true;
        b.sleep_counter = b.sleep_threshold;
        b.position_impulse.x = 0.0;
        b.position_impulse.y = 0.0;
        b.position_prev.x = b.position.x;
        b.position_prev.y = b.position.y;
        b.angle_prev = b.angle;
        b.speed = 0.0;
        b.angular_speed = 0.0;
        b.motion = 0.0;
    } else {
        b.is_sleeping = false;
        b.sleep_counter = 0.0;
    }
}

pub const MOTION_WAKE_THRESHOLD: f64 = 0.18;
pub const MOTION_SLEEP_THRESHOLD: f64 = 0.08;
pub const MIN_BIAS: f64 = 0.9;

/// Sleeping.update(bodies, timeScale)
pub fn sleeping_update(bodies: &mut Bodies, list: &[usize], time_scale: f64) {
    let ts3 = time_scale * time_scale * time_scale;
    for &i in list {
        let b = &mut bodies.v[i];
        let motion = b.speed * b.speed + b.angular_speed * b.angular_speed;
        if b.force.x == 0.0 && b.force.y == 0.0 {
            let min_motion = b.motion.min(motion);
            let max_motion = b.motion.max(motion);
            b.motion = MIN_BIAS * min_motion + (1.0 - MIN_BIAS) * max_motion;
            if b.sleep_threshold > 0.0 && b.motion < MOTION_SLEEP_THRESHOLD * ts3 {
                b.sleep_counter += 1.0;
                if b.sleep_counter >= b.sleep_threshold {
                    sleeping_set(b, true);
                }
            } else if b.sleep_counter > 0.0 {
                b.sleep_counter -= 1.0;
            }
        } else {
            sleeping_set(b, false);
        }
    }
}
