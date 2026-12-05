//! Camera, aim and leg animation state (simulation.camera/zoom, m.look, m.calcLeg). No drawing calls in here,
//! so it can be unit-checked natively; src/web.rs does the Canvas2D work.

use crate::matter::V;

pub struct View {
    pub width: f64,
    pub height: f64,
    pub width2: f64,
    pub height2: f64,
    pub inner_width: f64,
    pub inner_height: f64,
    pub mouse: V,
    pub mouse_in_game: V,
    pub zoom_scale: f64,
    pub zoom: f64,
    pub edge_zoom_out_smooth: f64,
    pub trans_x: f64,
    pub trans_y: f64,
    pub trans_smooth_x: f64,
    pub trans_smooth_y: f64,
    pub look_smoothing: f64,
    pub angle: f64,
    // legs (player.js)
    pub walk_cycle: f64,
    pub step_size: f64,
    pub flip_legs: f64,
    pub hip: V,
    pub knee: V,
    pub foot: V,
    pub height_m: f64,
    pub leg_length1: f64,
    pub leg_length2: f64,
    /// simulation.ephemera "zoom" transition: (target, count)
    pub zoom_fx: Option<(f64, f64)>,
    /// snapshot of the back leg (hip, knee, foot) as computed by calcLeg(PI, -3), for drawing
    pub leg_back: (V, V, V),
}

impl View {
    pub fn new(w: f64, h: f64) -> View {
        let mut v = View {
            width: w,
            height: h,
            width2: w / 2.0,
            height2: h / 2.0,
            inner_width: w,
            inner_height: h,
            mouse: V { x: w / 2.0, y: h / 2.0 },
            mouse_in_game: V { x: 0.0, y: 0.0 },
            zoom_scale: 1000.0,
            zoom: 0.0,
            edge_zoom_out_smooth: 1.0,
            trans_x: 0.0,
            trans_y: 0.0,
            trans_smooth_x: 0.0,
            trans_smooth_y: 0.0,
            look_smoothing: 0.07,
            angle: 0.0,
            walk_cycle: 0.0,
            step_size: 0.0,
            flip_legs: -1.0,
            hip: V { x: 12.0, y: 24.0 },
            knee: V { x: 0.0, y: 0.0 },
            foot: V { x: 0.0, y: 0.0 },
            height_m: 42.0,
            leg_length1: 55.0,
            leg_length2: 45.0,
            zoom_fx: None,
            leg_back: (V { x: 0.0, y: 0.0 }, V { x: 0.0, y: 0.0 }, V { x: 0.0, y: 0.0 }),
        };
        v.set_zoom(1000.0);
        v
    }

    pub fn resize(&mut self, w: f64, h: f64) {
        self.width = w;
        self.height = h;
        self.width2 = w / 2.0;
        self.height2 = h / 2.0;
        self.inner_width = w;
        self.inner_height = h;
        self.set_zoom(self.zoom_scale);
    }

    pub fn set_zoom(&mut self, zoom_scale: f64) {
        self.zoom_scale = zoom_scale;
        self.zoom = self.height / zoom_scale;
    }

    /// simulation.zoomTransition(newZoomScale) with the 120 cycle ephemera
    pub fn zoom_transition(&mut self, target: f64) {
        self.zoom_fx = Some((target, 120.0));
    }

    /// ephemera "zoom" do() (runs at the end of the frame, in simulation.runEphemera)
    pub fn run_zoom_ephemera(&mut self) {
        if let Some((target, mut count)) = self.zoom_fx {
            count -= 1.0;
            let step = (target - self.zoom_scale) / count;
            self.zoom_scale += step;
            if count < 1.0 {
                self.zoom_scale = target;
                self.zoom_fx = None;
            } else {
                self.zoom_fx = Some((target, count));
            }
            self.set_zoom(self.zoom_scale);
        }
    }

    /// level.setPosToSpawn camera part
    pub fn set_pos_to_spawn(&mut self, x: f64, y: f64) {
        self.trans_x = self.width2 - x;
        self.trans_smooth_x = self.trans_x;
        self.trans_y = self.height2 - y;
        self.trans_smooth_y = self.trans_y;
    }

    /// simulation.setupCamera(): jump the camera to the player without smoothing
    pub fn setup_camera(&mut self, pos: V) {
        let scale = 0.8;
        self.trans_smooth_x = self.width2 - pos.x - (self.mouse.x - self.width2) * scale;
        self.trans_smooth_y = self.height2 - pos.y - (self.mouse.y - self.height2) * scale;
        self.trans_x += self.trans_smooth_x - self.trans_x;
        self.trans_y += self.trans_smooth_y - self.trans_y;
    }

    /// m.lookDefault()
    pub fn look(&mut self, pos: V) {
        self.angle = crate::matter::fmath::atan2(self.mouse_in_game.y - pos.y, self.mouse_in_game.x - pos.x);
        let scale = 0.8;
        self.trans_smooth_x = self.width2 - pos.x - (self.mouse.x - self.width2) * scale;
        self.trans_smooth_y = self.height2 - pos.y - (self.mouse.y - self.height2) * scale;
        self.trans_x += (self.trans_smooth_x - self.trans_x) * self.look_smoothing;
        self.trans_y += (self.trans_smooth_y - self.trans_y) * self.look_smoothing;
    }

    /// simulation.camera() numbers (the ctx.translate/scale are applied by the renderer)
    pub fn camera(&mut self) {
        let dx = self.mouse.x / self.inner_width - 0.5;
        let dy = self.mouse.y / self.inner_height - 0.5;
        let d = (dx * dx).max(dy * dy);
        self.edge_zoom_out_smooth = (1.0 + 4.0 * d * d) * 0.04 + self.edge_zoom_out_smooth * 0.96;
        let z = self.zoom / self.edge_zoom_out_smooth;
        self.mouse_in_game.x = (self.mouse.x - self.width2) / self.zoom * self.edge_zoom_out_smooth + self.width2 - self.trans_x;
        self.mouse_in_game.y = (self.mouse.y - self.height2) / self.zoom * self.edge_zoom_out_smooth + self.height2 - self.trans_y;
        let _ = z;
    }

    /// m.calcLeg(cycle_offset, offset)
    pub fn calc_leg(&mut self, cycle_offset: f64, offset: f64, vx: f64, on_ground: bool, y_off: f64) {
        use crate::matter::fmath::{cos, sin};
        self.hip.x = 12.0 + offset;
        self.hip.y = 24.0 + offset;
        let og = if on_ground { 1.0 } else { 0.0 };
        self.step_size = 0.8 * self.step_size + 0.2 * (7.0 * (9.0f64).min(vx.abs()).sqrt() * og);
        let step_angle = 0.034 * self.walk_cycle + cycle_offset;
        self.foot.x = 2.2 * self.step_size * cos(step_angle) + offset;
        self.foot.y = offset + 1.2 * self.step_size * sin(step_angle) + y_off + self.height_m;
        let ymax = y_off + self.height_m;
        if self.foot.y > ymax {
            self.foot.y = ymax;
        }
        let d = ((self.hip.x - self.foot.x) * (self.hip.x - self.foot.x) + (self.hip.y - self.foot.y) * (self.hip.y - self.foot.y)).sqrt();
        let l = (self.leg_length1 * self.leg_length1 - self.leg_length2 * self.leg_length2 + d * d) / (2.0 * d);
        let h = (self.leg_length1 * self.leg_length1 - l * l).sqrt();
        self.knee.x = (l / d) * (self.foot.x - self.hip.x) - (h / d) * (self.foot.y - self.hip.y) + self.hip.x + offset;
        self.knee.y = (l / d) * (self.foot.y - self.hip.y) + (h / d) * (self.foot.x - self.hip.x) + self.hip.y;
    }
}
