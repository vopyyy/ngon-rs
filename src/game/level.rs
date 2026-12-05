//! Level geometry (level.js). Only `initial` so far.

use super::{cat, Game};
use crate::matter::body::BodyOptions;
use crate::matter::shapes;

impl Game {
    /// spawn.mapRect: Bodies.rectangle(x + w/2, y + h/2, w, h, properties) pushed on `map`
    pub fn map_rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> usize {
        let i = shapes::rectangle(&mut self.engine.bodies, x + w / 2.0, y + h / 2.0, w, h, &BodyOptions::default(), None);
        self.s.map.push(i);
        i
    }

    /// spawn.bodyRect (chance = 1, default properties)
    pub fn body_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let mut o = BodyOptions::default();
        o.friction = Some(0.05);
        o.friction_air = Some(0.001);
        let i = shapes::rectangle(&mut self.engine.bodies, x + w / 2.0, y + h / 2.0, w, h, &o, None);
        let b = &mut self.engine.bodies[i];
        b.collision_filter.category = cat::BODY;
        b.collision_filter.mask = cat::PLAYER | cat::MAP | cat::BODY | cat::BULLET | cat::MOB | cat::MOB_BULLET;
        self.engine.add_body(i);
        self.s.body.push(i);
    }

    /// level.initial() geometry, in source order (mobs/power-ups/draw code not ported yet).
    pub fn level_initial(&mut self) {
        use super::player::WireKind;
        for k in [WireKind::Foot, WireKind::FootLeft, WireKind::Knee, WireKind::KneeLeft, WireKind::Head] {
            self.spawn_wire(k);
        }
        self.map_rect(2025.0, 0.0, 150.0, 50.0); // lid to floor hole
        self.set_pos_to_spawn(460.0, -100.0);
        self.map_rect(2800.0, -335.0 + 25.0, 100.0, 100.0); // exit bump
        self.map_rect(-2750.0, -2800.0, 2600.0, 2515.0);
        self.map_rect(-3275.0, -185.0, 3125.0, 1985.0);
        self.map_rect(-3275.0, -2800.0, 400.0, 3250.0);
        for y in [-575.0, -950.0, -1325.0, -1700.0, -2075.0, -2450.0] {
            self.map_rect(-2775.0, y, 50.0, 25.0);
        }
        self.map_rect(3000.0, -2800.0, 2600.0, 4600.0); // right wall
        self.map_rect(-250.0, 0.0, 2300.0, 1800.0); // ground
        self.map_rect(2150.0, 0.0, 1200.0, 1800.0); // ground
        self.map_rect(2025.0, -3.0, 25.0, 15.0);
        self.map_rect(2150.0, -3.0, 25.0, 15.0);
        let i = self.map_rect(-250.0, -2800.0, 2300.0, 1800.0); // split roof
        self.engine.bodies[i].friction = 0.0;
        self.engine.bodies[i].friction_static = 0.0;
        let i = self.map_rect(2150.0, -2800.0, 1200.0, 1800.0);
        self.engine.bodies[i].friction = 0.0;
        self.engine.bodies[i].friction_static = 0.0;
        self.map_rect(2025.0, -1010.0, 25.0, 13.0);
        self.map_rect(2150.0, -1010.0, 25.0, 13.0);
        self.map_rect(2600.0, -300.0, 500.0, 500.0); // exit shelf
        self.map_rect(2600.0, -1200.0, 500.0, 600.0); // exit roof
        self.map_rect(-95.0, -1100.0, 80.0, 110.0); // wire source
        self.map_rect(410.0, -10.0, 90.0, 20.0); // small platform for player
        self.body_rect(2425.0, -120.0, 70.0, 50.0);
        self.body_rect(2400.0, -100.0, 100.0, 60.0);
        self.body_rect(2500.0, -150.0, 100.0, 130.0); // exit step
        self.view.set_zoom(1000.0); // simulation.zoomScale = 1000
        self.view.zoom_transition(1600.0); // level.defaultZoom = 1600
        self.add_map_to_world(); // level.addToWorld
        // simulation.setupCamera(player.position)
        let p = &self.engine.bodies[self.s.player];
        let pos = crate::matter::V { x: p.position.x, y: self.engine.bodies[self.s.player_body].position.y - self.s.m.y_off };
        self.view.setup_camera(pos);
    }
}
