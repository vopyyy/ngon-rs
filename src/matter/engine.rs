//! Engine + world (flat composite) — ported from the bundled Matter.js.

use super::body::{self, Bodies, BodyOptions};
use super::collision::{self, Detector, Pair, Pairs};
use super::constraint::{self, Constraint};

#[derive(Clone, Copy, Debug)]
pub struct Gravity {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Timing {
    pub timestamp: f64,
    pub time_scale: f64,
    pub last_delta: f64,
}

/// Engine events (Matter.Events equivalents). All default to no-ops.
pub trait Handler {
    fn before_update(&mut self, _e: &mut Engine) {}
    fn after_update(&mut self, _e: &mut Engine) {}
    fn collision_start(&mut self, _e: &mut Engine, _pairs: &[Pair]) {}
    fn collision_active(&mut self, _e: &mut Engine, _pairs: &[Pair]) {}
    fn collision_end(&mut self, _e: &mut Engine, _pairs: &[Pair]) {}
}

pub struct NoHandler;
impl Handler for NoHandler {}

pub struct Engine {
    pub bodies: Bodies,
    pub world: Vec<usize>,
    pub constraints: Vec<Constraint>,
    pub is_modified: bool,
    pub detector: Detector,
    pub pairs: Pairs,
    pub gravity: Gravity,
    pub timing: Timing,
    pub position_iterations: usize,
    pub velocity_iterations: usize,
    pub constraint_iterations: usize,
    pub enable_sleeping: bool,
}

impl Engine {
    pub fn new() -> Engine {
        super::common::next_id(); // world composite consumes an id, as in Engine.create
        Engine {
            bodies: Bodies::new(),
            world: Vec::new(),
            constraints: Vec::new(),
            is_modified: false,
            detector: Detector::default(),
            pairs: Pairs::new(),
            gravity: Gravity { x: 0.0, y: 1.0, scale: 0.001 },
            timing: Timing { timestamp: 0.0, time_scale: 1.0, last_delta: 0.0 },
            position_iterations: 6,
            velocity_iterations: 4,
            constraint_iterations: 2,
            enable_sleeping: false,
        }
    }

    pub fn create_body(&mut self, o: &BodyOptions) -> usize {
        self.bodies.create(o)
    }

    pub fn add_body(&mut self, b: usize) {
        self.world.push(b);
        self.is_modified = true;
    }

    pub fn remove_body(&mut self, b: usize) {
        if let Some(pos) = self.world.iter().position(|&x| x == b) {
            self.world.remove(pos);
            self.is_modified = true;
            self.bodies.v[b].is_sleeping = false;
            self.bodies.v[b].sleep_counter = 0.0;
        }
    }

    pub fn add_constraint(&mut self, c: Constraint) -> u32 {
        let id = c.id;
        self.constraints.push(c);
        self.is_modified = true;
        id
    }

    pub fn remove_constraint(&mut self, id: u32) {
        if let Some(pos) = self.constraints.iter().position(|c| c.id == id) {
            self.constraints.remove(pos);
            self.is_modified = true;
        }
    }

    pub fn clear_world(&mut self, keep_static: bool) {
        if keep_static {
            let b = &self.bodies;
            self.world.retain(|&i| b.v[i].is_static);
        } else {
            self.world.clear();
        }
        self.constraints.clear();
        self.is_modified = true;
    }

    pub fn clear_engine(&mut self) {
        self.pairs.clear();
        self.detector.clear();
    }

    fn bodies_clear_forces(&mut self) {
        for &i in &self.world {
            let n = &mut self.bodies.v[i];
            n.force.x = 0.0;
            n.force.y = 0.0;
            n.torque = 0.0;
        }
    }

    fn bodies_apply_gravity(&mut self) {
        let g = self.gravity;
        let n = g.scale;
        if (g.x != 0.0 || g.y != 0.0) && n != 0.0 {
            for &i in &self.world {
                let o = &mut self.bodies.v[i];
                if !(o.is_static || o.is_sleeping) {
                    o.force.y += o.mass * g.y * n;
                    o.force.x += o.mass * g.x * n;
                }
            }
        }
    }

    pub fn update(&mut self, delta: f64, correction: f64, h: &mut dyn Handler) {
        let t = if delta == 0.0 { 1000.0 / 60.0 } else { delta };
        let n = if correction == 0.0 { 1.0 } else { correction };
        let x = self.timing.timestamp;
        let ts = self.timing.time_scale;
        self.timing.timestamp += t * ts;
        self.timing.last_delta = t * ts;
        h.before_update(self);
        let list: Vec<usize> = self.world.clone();
        if self.is_modified {
            self.detector.set_bodies(&list);
            self.is_modified = false;
        }
        if self.enable_sleeping {
            body::sleeping_update(&mut self.bodies, &list, ts);
        }
        self.bodies_apply_gravity();
        for &i in &list {
            let a = &self.bodies.v[i];
            if !(a.is_static || a.is_sleeping) {
                self.bodies.update(i, t, ts, n);
            }
        }
        constraint::pre_solve_all(&mut self.bodies, &list);
        for _ in 0..self.constraint_iterations {
            constraint::solve_all(&mut self.bodies, &mut self.constraints, ts);
        }
        constraint::post_solve_all(&mut self.bodies, &list);
        let w = self.detector.collisions(&self.bodies, &self.pairs);
        self.pairs.update(&self.bodies, w, x);
        if self.enable_sleeping {
            let pl = self.pairs.list.clone();
            collision::sleeping_after_collisions(&mut self.bodies, &pl, ts);
        }
        if !self.pairs.collision_start.is_empty() {
            let ps: Vec<Pair> = self.pairs.collision_start.iter().filter_map(|k| self.pairs.get(k).cloned()).collect();
            h.collision_start(self, &ps);
        }
        collision::pre_solve_position(&mut self.bodies, &self.pairs.list);
        for _ in 0..self.position_iterations {
            collision::solve_position(&mut self.bodies, &mut self.pairs.list, ts);
        }
        collision::post_solve_position(&mut self.bodies, &list);
        constraint::pre_solve_all(&mut self.bodies, &list);
        for _ in 0..self.constraint_iterations {
            constraint::solve_all(&mut self.bodies, &mut self.constraints, ts);
        }
        constraint::post_solve_all(&mut self.bodies, &list);
        collision::pre_solve_velocity(&mut self.bodies, &mut self.pairs.list);
        for _ in 0..self.velocity_iterations {
            collision::solve_velocity(&mut self.bodies, &mut self.pairs.list, ts);
        }
        if !self.pairs.collision_active.is_empty() {
            let ps: Vec<Pair> = self.pairs.collision_active.iter().filter_map(|k| self.pairs.get(k).cloned()).collect();
            h.collision_active(self, &ps);
        }
        if !self.pairs.collision_end.is_empty() {
            let ps = self.pairs.collision_end.clone();
            h.collision_end(self, &ps);
        }
        self.bodies_clear_forces();
        h.after_update(self);
    }
}
