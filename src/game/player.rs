//! Player (player.js `m`), input, ground/air control and the engine event handlers (engine.js).

use super::{cat, from_path};
use crate::matter::body::{Bodies, BodyOptions, CollisionFilter};
use crate::matter::collision::{self, Pair};
use crate::matter::engine::{Engine, Handler};
use crate::matter::geometry::{Bounds, V};
use crate::matter::{shapes, vector};
use super::view::View;

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

pub struct YOffWhen {
    pub crouch: f64,
    pub stand: f64,
    pub jump: f64,
}

/// The physics-relevant part of `m` (player.js).
pub struct M {
    pub cycle: u32,
    pub on_ground: bool,
    pub last_on_ground_cycle: u32,
    pub crouch: bool,
    pub y_off: f64,
    pub y_off_goal: f64,
    pub y_off_when: YOffWhen,
    pub hard_land_cd: f64,
    pub hard_land_cd_scale: f64,
    pub hard_landing: f64,
    pub standing_on: usize,
    pub num_touching: i32,
    pub button_cd_jump: f64,
    pub coyote_cycles: f64,
    pub fx: f64,
    pub fx_air: f64,
    pub jump_force: f64,
    pub air_speed_limit: f64,
    pub mover_x: f64,
    pub vx: f64,
    pub vy: f64,
    pub pos: V,
    pub immune_cycle: f64,
    pub mass: f64,
    pub health: f64,
    pub max_health: f64,
    pub energy: f64,
    pub max_energy: f64,
    pub field_regen: f64,
    pub field_cd_cycle: f64,
    pub is_reduced_regen: f64,
}

pub struct State {
    pub m: M,
    pub input: Input,
    pub cycle: u32, // simulation.cycle
    pub g: f64,     // simulation.g
    pub map: Vec<usize>,
    pub body: Vec<usize>,
    pub player: usize,
    pub player_body: usize,
    pub player_head: usize,
    pub jump_sensor: usize,
    pub head_sensor: usize,
    /// level 1 wire mobs (spawn.wireFoot ...), in creation order
    pub wires: Vec<WireMob>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WireKind {
    Foot,
    FootLeft,
    Knee,
    KneeLeft,
    Head,
}

/// The five level 1 "wire" mobs: not really enemies, but real bodies that follow the player's limbs until they break free.
pub struct WireMob {
    pub kind: WireKind,
    pub body: usize,
    pub breaking_point: f64,
    pub free: bool,
    pub g: f64,
}

pub struct Game {
    pub engine: Engine,
    pub s: State,
    pub view: View,
}

fn bo() -> BodyOptions {
    BodyOptions::default()
}

impl Game {
    /// engine.js setup + m.spawn()
    pub fn new() -> Game {
        Game::with_size(1280.0, 720.0)
    }

    pub fn with_size(w: f64, h: f64) -> Game {
        let mut engine = Engine::new();
        engine.gravity.scale = 0.0;
        engine.constraint_iterations = 1;

        // m.spawn
        let b = &mut engine.bodies;
        let v = from_path("0,40, 50,40, 50,115, 30,130, 20,130, 0,115, 0,40");
        let player_body = shapes::from_vertices_convex(b, 0.0, 0.0, &v, &bo());
        let mut o = bo();
        o.sleep_threshold = Some(99999999999.0);
        o.is_sensor = Some(true);
        let jump_sensor = shapes::rectangle(b, 0.0, 46.0, 36.0, 6.0, &o, None);
        let v = from_path("16 -82  2 -66  2 -37  43 -37  43 -66  30 -82");
        let player_head = shapes::from_vertices_convex(b, 0.0, -55.0, &v, &bo());
        let mut o = bo();
        o.sleep_threshold = Some(99999999999.0);
        o.is_sensor = Some(true);
        let head_sensor = shapes::rectangle(b, 0.0, -57.0, 48.0, 45.0, &o, None);
        let mut o = bo();
        o.parts = Some(vec![player_body, player_head, jump_sensor, head_sensor]);
        o.inertia = Some(f64::INFINITY);
        o.friction = Some(0.002);
        o.friction_air = Some(0.001);
        o.restitution = Some(0.0);
        o.sleep_threshold = Some(f64::INFINITY);
        o.collision_filter = Some(CollisionFilter {
            group: 0,
            category: cat::PLAYER,
            mask: cat::BODY | cat::MAP | cat::MOB | cat::MOB_BULLET | cat::MOB_SHIELD,
        });
        let player = b.create(&o);
        b.set_mass(player, 5.0);
        engine.add_body(player);

        let m = M {
            cycle: 600,
            on_ground: false,
            last_on_ground_cycle: 0,
            crouch: false,
            y_off: 70.0,
            y_off_goal: 70.0,
            y_off_when: YOffWhen { crouch: 22.0, stand: 49.0, jump: 70.0 },
            hard_land_cd: 0.0,
            hard_land_cd_scale: 1.0,
            hard_landing: 130.0,
            standing_on: 0,
            num_touching: 0,
            button_cd_jump: 0.0,
            coyote_cycles: 5.0,
            fx: 0.08 * 1.0 * 1.0 * 1.0 / 5.0,
            fx_air: 0.016,
            jump_force: 10.5 * 1.0 * 1.0 * 1.0 / 5.0 / 5.0,
            air_speed_limit: 125.0,
            mover_x: 0.0,
            vx: 0.0,
            vy: 0.0,
            pos: V { x: 0.0, y: 0.0 },
            immune_cycle: 0.0,
            mass: 5.0,
            health: 0.25,
            max_health: 1.0,
            energy: 1.0,
            max_energy: 1.0,
            field_regen: 0.001,
            field_cd_cycle: 616.0,
            is_reduced_regen: 1.0,
        };
        let s = State {
            m,
            input: Input::default(),
            cycle: 600,
            g: 0.0024,
            map: Vec::new(),
            body: Vec::new(),
            player,
            player_body,
            player_head,
            jump_sensor,
            head_sensor,
            wires: Vec::new(),
        };
        Game { engine, s, view: View::new(w, h) }
    }

    /// level.setPosToSpawn
    pub fn set_pos_to_spawn(&mut self, x: f64, y: f64) {
        let s = &mut self.s;
        s.m.pos = V { x, y };
        s.m.vx = 0.0;
        s.m.vy = 0.0;
        let b = &mut self.engine.bodies;
        b[s.player].force = V { x: 0.0, y: 0.0 };
        b.set_position(s.player, V { x, y });
        b.set_velocity(s.player, V { x: 0.0, y: 0.0 });
        self.view.set_pos_to_spawn(x, y);
    }

    /// level.addToWorld
    pub fn add_map_to_world(&mut self) {
        for &i in &self.s.map.clone() {
            let b = &mut self.engine.bodies;
            b[i].collision_filter.category = cat::MAP;
            b[i].collision_filter.mask = cat::PLAYER | cat::MAP | cat::BODY | cat::BULLET | cat::POWER_UP | cat::MOB | cat::MOB_BULLET;
            b.set_static(i, true);
            self.engine.add_body(i);
        }
    }

    /// One browser frame: index.js cycle() bookkeeping + simulation.normalLoop (physics parts only).
    pub fn step(&mut self, input: Input) {
        self.s.input = input;
        self.s.cycle += 1;
        self.s.m.cycle += 1;
        // simulation.gravity
        let g = self.s.g;
        for &i in &self.s.body {
            let b = &mut self.engine.bodies[i];
            b.force.y += b.mass * g;
        }
        {
            let p = &mut self.engine.bodies[self.s.player];
            p.force.y += p.mass * g;
        }
        let delta = 1000.0 / 60.0;
        self.engine.update(delta, 1.0, &mut self.s);
        if self.s.m.on_ground {
            self.s.ground_control(&mut self.engine);
        } else {
            self.s.air_control(&mut self.engine);
        }
        self.s.move_(&self.engine);
        // m.look, simulation.camera
        self.view.look(self.s.m.pos);
        self.view.camera();
        self.wires_loop();
        // m.draw (defaultDraw): walk cycle, legs, leg height
        let m = &mut self.s.m;
        self.view.walk_cycle += self.view.flip_legs * m.vx;
        self.view.calc_leg(std::f64::consts::PI, -3.0, m.vx, m.on_ground, m.y_off);
        self.view.leg_back = (self.view.hip, self.view.knee, self.view.foot);
        self.view.flip_legs = if self.view.angle > -std::f64::consts::PI / 2.0 && self.view.angle < std::f64::consts::PI / 2.0 { 1.0 } else { -1.0 };
        self.view.calc_leg(0.0, 0.0, m.vx, m.on_ground, m.y_off);
        m.y_off = m.y_off * 0.85 + m.y_off_goal * 0.15;
        // m.hold (field emitter, no input): drawRegenEnergy -> regenEnergy
        if m.energy <= m.max_energy {
            if m.immune_cycle < m.cycle as f64 && m.field_cd_cycle < m.cycle as f64 {
                m.energy += m.field_regen * m.is_reduced_regen;
            }
            if m.energy < 0.0 {
                m.energy = 0.0;
            }
        }
        // simulation.runEphemera (zoom transition)
        self.view.run_zoom_ephemera();
    }
}

impl Game {
    /// spawn.wireFoot/FootLeft/Knee/KneeLeft/Head: mobs.spawn(...) + the property writes of each function.
    pub fn spawn_wire(&mut self, kind: WireKind) {
        let (bp, radius, g) = match kind {
            WireKind::Foot => (1350.0, 2.0, 0.0003),
            WireKind::FootLeft => (1325.0, 2.0, 0.0003),
            WireKind::Knee => (1425.0, 2.0, 0.0003),
            WireKind::KneeLeft => (1400.0, 2.0, 0.0003),
            WireKind::Head => (1300.0, 7.5, 0.0004),
        };
        // mobs.spawn(x, y, sides = 0, radius, color)
        let mut o = BodyOptions::default();
        o.density = Some(0.001);
        o.friction_air = Some(0.005);
        o.restitution = Some(0.5);
        o.collision_filter = Some(CollisionFilter { group: 0, category: cat::MOB, mask: cat::PLAYER | cat::MAP | cat::BODY | cat::BULLET | cat::MOB });
        let b = &mut self.engine.bodies;
        let i = shapes::polygon(b, bp, -100.0, 0, radius, &o, None);
        self.engine.add_body(i);
        let b = &mut self.engine.bodies[i];
        b.collision_filter.category = cat::BODY;
        b.collision_filter.mask = cat::MAP;
        b.restitution = 0.0;
        b.friction_air = 0.01;
        if matches!(kind, WireKind::Knee | WireKind::KneeLeft | WireKind::Head) {
            b.friction_static = 1.0;
            b.friction = 1.0;
        }
        self.s.wires.push(WireMob { kind, body: i, breaking_point: bp, free: false, g });
    }

    /// mobs.loop(): runs the wire mobs' do() from the last mob to the first.
    pub fn wires_loop(&mut self) {
        let pi = std::f64::consts::PI;
        for wi in (0..self.s.wires.len()).rev() {
            let (kind, body, bp, free, g) = {
                let w = &self.s.wires[wi];
                (w.kind, w.body, w.breaking_point, w.free, w.g)
            };
            let b = &mut self.engine.bodies;
            if free {
                let mass = b[body].mass;
                b[body].force.y += mass * g;
                continue;
            }
            let m_pos = self.s.m.pos;
            if m_pos.x > bp {
                self.s.wires[wi].free = true;
                match kind {
                    WireKind::Foot => b[body].force.x += -0.0006,
                    WireKind::FootLeft => b[body].force.x += -0.0005,
                    WireKind::Knee => b[body].force.x -= 0.0004,
                    WireKind::KneeLeft => b[body].force.x += -0.0003,
                    WireKind::Head => {
                        b[body].force.x += -0.003;
                        let p = self.s.player;
                        b[p].force.x += 0.06;
                    }
                }
            }
            let vx = self.s.m.vx;
            let og = self.s.m.on_ground;
            let yo = self.s.m.y_off;
            match kind {
                WireKind::Head => {
                    // player is extra heavy from wires
                    let p = self.s.player;
                    let v = b[p].velocity;
                    b.set_velocity(p, V { x: v.x, y: v.y + 0.3 });
                    if m_pos.x > 700.0 && b[p].velocity.x > -2.0 {
                        let mut wf = 0.75 * (0.6f64).min((0.0f64).max(100.0 / (bp - m_pos.x)));
                        if !self.s.m.on_ground {
                            wf *= 3.0;
                        }
                        let v = b[p].velocity;
                        b.set_velocity(p, V { x: v.x - wf, y: v.y });
                    }
                    // move to player
                    let a = self.view.angle;
                    let pos = V { x: m_pos.x + 42.0 * crate::matter::fmath::cos(a + pi), y: m_pos.y + 42.0 * crate::matter::fmath::sin(a + pi) };
                    b.set_position(body, pos);
                }
                WireKind::Foot | WireKind::FootLeft | WireKind::Knee | WireKind::KneeLeft => {
                    let (co, off) = if matches!(kind, WireKind::FootLeft | WireKind::KneeLeft) { (pi, -3.0) } else { (0.0, 0.0) };
                    self.view.calc_leg(co, off, vx, og, yo);
                    let v = &self.view;
                    let pos = match kind {
                        WireKind::Foot | WireKind::FootLeft => V { x: m_pos.x + v.flip_legs * v.foot.x - 5.0, y: m_pos.y + v.foot.y - 1.0 },
                        _ => V { x: m_pos.x + v.flip_legs * v.knee.x - 5.0, y: m_pos.y + v.knee.y },
                    };
                    b.set_position(body, pos);
                }
            }
        }
    }
}

impl State {
    /// m.move
    pub fn move_(&mut self, e: &Engine) {
        let p = &e.bodies[self.player];
        self.m.pos.x = p.position.x;
        self.m.pos.y = e.bodies[self.player_body].position.y - self.m.y_off;
        self.m.vx = p.velocity.x;
        self.m.vy = p.velocity.y;
    }

    /// m.checkHeadClear: Query.collides(headSensor, map).length === 0
    pub fn check_head_clear(&self, e: &Engine) -> bool {
        let bodies = &e.bodies;
        let sensor = self.head_sensor;
        let sb: Bounds = bodies[sensor].bounds;
        for &mi in &self.map {
            let u = &bodies[mi];
            let d = u.parts.len();
            let p = if d == 1 { 0 } else { 1 };
            if Bounds::overlaps(&u.bounds, &sb) {
                for f in p..d {
                    let part = u.parts[f];
                    if Bounds::overlaps(&bodies[part].bounds, &sb) {
                        if collision::collides(bodies, part, sensor, None).is_some() {
                            return false;
                        }
                        break;
                    }
                }
            }
        }
        true
    }

    pub fn do_crouch(&mut self, e: &mut Engine) {
        if !self.m.crouch {
            self.m.crouch = true;
            self.m.y_off_goal = self.m.y_off_when.crouch;
            let b = &mut e.bodies;
            if b[self.player_head].position.y - b[self.player].position.y < 0.0 {
                let pos = V { x: b[self.player].position.x, y: b[self.player].position.y + 9.1740767 * 1.0 };
                b.set_position(self.player_head, pos);
            }
        }
    }

    pub fn undo_crouch(&mut self, e: &mut Engine) {
        if self.m.crouch {
            self.m.crouch = false;
            self.m.y_off_goal = self.m.y_off_when.stand;
            let b = &mut e.bodies;
            if b[self.player_head].position.y - b[self.player].position.y > 0.0 {
                let pos = V { x: b[self.player].position.x, y: b[self.player].position.y - 30.28592321 * 1.0 };
                b.set_position(self.player_head, pos);
            }
        }
    }

    pub fn jump(&mut self, e: &mut Engine) {
        self.m.button_cd_jump = self.m.cycle as f64;
        if (self.m.cycle - self.m.last_on_ground_cycle) < 6 {
            let so = self.m.standing_on;
            let f = self.m.jump_force * 0.12 * e.bodies[so].mass.min(5.0);
            e.bodies.apply_force(so, self.m.pos, V { x: 0.0, y: f });
        }
        let p = self.player;
        e.bodies[p].force.y = -self.m.jump_force;
        let vx = e.bodies[p].velocity.x;
        let vy = (-10.0f64).max(e.bodies[self.m.standing_on].velocity.y.min(10.0));
        e.bodies.set_velocity(p, V { x: vx, y: vy });
    }

    pub fn ground_control(&mut self, e: &mut Engine) {
        let p = self.player;
        let move_x = e.bodies[p].velocity.x - self.m.mover_x;
        let input = self.input;
        let cycle = self.m.cycle as f64;
        if self.m.crouch {
            if !input.down && self.check_head_clear(e) && self.m.hard_land_cd < cycle {
                self.undo_crouch(e);
            }
        } else if input.down || self.m.hard_land_cd > cycle {
            self.do_crouch(e);
        } else if input.up && self.m.button_cd_jump + 20.0 < cycle {
            self.jump(e);
        }
        if input.left && !input.right {
            if move_x > -2.0 {
                e.bodies[p].force.x -= self.m.fx * 1.5;
            } else {
                e.bodies[p].force.x -= self.m.fx;
            }
        } else if input.right && !input.left {
            if move_x < 2.0 {
                e.bodies[p].force.x += self.m.fx * 1.5;
            } else {
                e.bodies[p].force.x += self.m.fx;
            }
        } else {
            let stopping = 0.92;
            let v = e.bodies[p].velocity;
            e.bodies.set_velocity(p, V { x: self.m.mover_x * 0.08 + v.x * stopping, y: v.y * stopping });
        }
        if move_x.abs() > 4.0 {
            let stopping = if self.m.crouch && (input.down || !self.check_head_clear(e)) { 0.65 } else { 0.89 };
            let v = e.bodies[p].velocity;
            e.bodies.set_velocity(p, V { x: self.m.mover_x * (1.0 - stopping) + v.x * stopping, y: v.y * stopping });
        }
        self.m.mover_x = 0.0;
    }

    pub fn air_control(&mut self, e: &mut Engine) {
        let p = self.player;
        let input = self.input;
        let cycle = self.m.cycle as f64;
        if input.up && self.m.button_cd_jump + 20.0 < cycle && self.m.last_on_ground_cycle as f64 + self.m.coyote_cycles > cycle {
            self.jump(e);
        }
        if self.m.button_cd_jump + 60.0 > cycle && !input.up && self.m.vy < 0.0 {
            let v = e.bodies[p].velocity;
            e.bodies.set_velocity(p, V { x: v.x, y: v.y * 0.94 });
        }
        let mass = e.bodies[p].mass;
        if input.left && e.bodies[p].velocity.x > -self.m.air_speed_limit / mass / mass {
            e.bodies[p].force.x -= self.m.fx_air;
        }
        if input.right && e.bodies[p].velocity.x < self.m.air_speed_limit / mass / mass {
            e.bodies[p].force.x += self.m.fx_air;
        }
    }

    // ---- engine.js event handlers ----
    fn on_ground_check(&mut self, e: &mut Engine, pairs: &[Pair]) {
        for pr in pairs {
            if pr.body_a == self.jump_sensor {
                self.m.standing_on = pr.body_b;
                // `m.standingOn.alive !== true || m.immuneCycle > m.cycle` : map/blocks have no `alive`
                self.enter(e);
            }
        }
        self.m.num_touching = 0;
    }

    fn enter(&mut self, e: &mut Engine) {
        self.m.num_touching += 1;
        if !self.m.on_ground {
            self.m.on_ground = true;
            if self.m.crouch {
                if self.check_head_clear(e) {
                    self.undo_crouch(e);
                } else {
                    self.m.y_off_goal = self.m.y_off_when.crouch;
                }
            } else {
                let p = &e.bodies[self.player];
                let momentum = p.velocity.y * p.mass;
                let vx = p.velocity.x;
                if momentum > self.m.hard_landing && !(self.input.up && vx.abs() > 7.5) {
                    self.do_crouch(e);
                    self.m.y_off = self.m.y_off_when.jump;
                    self.m.hard_land_cd = self.m.cycle as f64 + self.m.hard_land_cd_scale * (momentum / 6.5 - 6.0).min(40.0);
                } else {
                    self.m.y_off_goal = self.m.y_off_when.stand;
                }
            }
        }
    }

    fn off_ground_check(&mut self, e: &mut Engine, pairs: &[Pair]) {
        for pr in pairs {
            if pr.body_a == self.jump_sensor && self.m.on_ground && self.m.num_touching == 0 {
                self.m.on_ground = false;
                self.m.last_on_ground_cycle = self.m.cycle;
                self.m.hard_land_cd = 0.0;
                if self.check_head_clear(e) {
                    if self.m.crouch {
                        self.undo_crouch(e);
                    }
                    self.m.y_off_goal = self.m.y_off_when.jump;
                }
            }
        }
    }
}

impl Handler for State {
    fn collision_start(&mut self, e: &mut Engine, pairs: &[Pair]) {
        self.on_ground_check(e, pairs);
    }
    fn collision_active(&mut self, e: &mut Engine, pairs: &[Pair]) {
        self.on_ground_check(e, pairs);
    }
    fn collision_end(&mut self, e: &mut Engine, pairs: &[Pair]) {
        self.off_ground_check(e, pairs);
    }
}

#[allow(dead_code)]
fn _unused() {
    let _ = vector::magnitude;
    let _ = collision::pair_key;
    let _: Option<&Bodies> = None;
}
