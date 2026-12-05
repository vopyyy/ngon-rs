//! Browser front end: input, the frame loop (index.js cycle()) and Canvas2D drawing, for wasm32 builds.
//! Draw calls and their order follow simulation.normalLoop / level.custom / m.draw in the original.

use crate::game::Game;
use crate::game::Input;
use std::cell::RefCell;
use std::f64::consts::PI;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Path2d};

struct App {
    game: Game,
    ctx: CanvasRenderingContext2d,
    canvas: HtmlCanvasElement,
    map_path: Path2d,
    input: Input,
    then: f64,
    fps_interval: f64,
    exit_count: f64,
}

thread_local! {
    static APP: RefCell<Option<App>> = RefCell::new(None);
}

fn window() -> web_sys::Window {
    web_sys::window().unwrap()
}

fn now() -> f64 {
    js_sys::Date::now()
}

fn set_fill(ctx: &CanvasRenderingContext2d, s: &str) {
    ctx.set_fill_style_str(s);
}
fn set_stroke(ctx: &CanvasRenderingContext2d, s: &str) {
    ctx.set_stroke_style_str(s);
}

fn build_map_path(game: &Game) -> Path2d {
    // simulation.draw.setPaths
    let p = Path2d::new().unwrap();
    for &i in &game.s.map {
        let v = &game.engine.bodies[i].vertices;
        p.move_to(v[0].x, v[0].y);
        for j in 1..v.len() {
            p.line_to(v[j].x, v[j].y);
        }
        p.line_to(v[0].x, v[0].y);
    }
    p
}

fn el(id: &str) -> web_sys::HtmlElement {
    window().document().unwrap().get_element_by_id(id).unwrap().dyn_into().unwrap()
}

/// DOM HUD (m.displayHealth, field name, defense/damage bars, level console line)
fn setup_hud(app: &App) {
    let m = &app.game.s.m;
    for id in ["guns", "field", "health", "health-bg", "right-HUD", "defense-bar", "damage-bar"] {
        let _ = el(id).style().set_property("display", "inline");
    }
    let hp = el("health");
    let w = (300.0 * m.max_health * (m.health.max(0.0) / m.max_health).powf(1.4)).floor();
    let _ = hp.style().set_property("width", &format!("{}px", w));
    let color = if m.health < 0.0 { "#f00" } else if m.health == m.max_health { "rgb(9, 245, 166)" } else { "rgb(51, 162, 125)" };
    let _ = hp.style().set_property("border-right-color", color);
    let _ = el("health-bg").style().set_property("width", "300px");
    el("field").set_inner_html("field emitter");
    let _ = el("defense-bar").style().set_property("width", "0px");
    update_damage_bar(app);
    el("text-log").set_inner_html("<span class=\"color-var\">level</span>.onLevel <span class=\"color-symbol\">=</span> \"<span class=\"color-text\">initial</span>\"");
}

fn update_damage_bar(app: &App) {
    // tech.damageAdjustments() = 1 at the start of a run
    let damage = 1.0f64;
    let h = ((0.25 * damage - 0.25).atan() + 0.25) * 0.63 * app.game.view.height;
    let _ = el("damage-bar").style().set_property("height", &format!("{}px", h.floor()));
}

fn setup_canvas(app: &mut App) {
    let w = window().inner_width().unwrap().as_f64().unwrap();
    let h = window().inner_height().unwrap().as_f64().unwrap();
    app.canvas.set_width(w as u32);
    app.canvas.set_height(h as u32);
    app.ctx.set_font("25px Arial");
    app.ctx.set_line_join("round");
    app.ctx.set_line_cap("round");
    app.game.view.resize(w, h);
    update_damage_bar(app);
}

fn draw_leg(ctx: &CanvasRenderingContext2d, hip: (f64, f64), knee: (f64, f64), foot: (f64, f64), flip: f64, on_ground: bool, stroke: &str) {
    ctx.save();
    let _ = ctx.scale(flip, 1.0);
    ctx.begin_path();
    ctx.move_to(hip.0, hip.1);
    ctx.line_to(knee.0, knee.1);
    ctx.line_to(foot.0, foot.1);
    set_stroke(ctx, stroke);
    ctx.set_line_width(5.0);
    ctx.stroke();
    // toe lines
    ctx.begin_path();
    ctx.move_to(foot.0, foot.1);
    if on_ground {
        ctx.line_to(foot.0 - 14.0, foot.1 + 5.0);
        ctx.move_to(foot.0, foot.1);
        ctx.line_to(foot.0 + 14.0, foot.1 + 5.0);
    } else {
        ctx.line_to(foot.0 - 12.0, foot.1 + 8.0);
        ctx.move_to(foot.0, foot.1);
        ctx.line_to(foot.0 + 12.0, foot.1 + 8.0);
    }
    ctx.set_line_width(4.0);
    ctx.stroke();
    // hip, knee, foot joints
    ctx.begin_path();
    let _ = ctx.arc(hip.0, hip.1, 9.0, 0.0, 2.0 * PI);
    ctx.move_to(knee.0 + 5.0, knee.1);
    let _ = ctx.arc(knee.0, knee.1, 5.0, 0.0, 2.0 * PI);
    ctx.move_to(foot.0 + 4.0, foot.1 + 1.0);
    let _ = ctx.arc(foot.0, foot.1 + 1.0, 4.0, 0.0, 2.0 * PI);
    set_fill(ctx, "hsl(0,0%,100%)");
    ctx.fill();
    ctx.set_line_width(2.0);
    ctx.stroke();
    ctx.restore();
}

fn draw_wire(ctx: &CanvasRenderingContext2d, wire_x: f64, pos: (f64, f64), width: f64, color: &str) {
    ctx.begin_path();
    ctx.move_to(wire_x, -1000.0);
    ctx.quadratic_curve_to(wire_x, 0.0, pos.0, pos.1);
    let _ = (width, color);
}

fn render(app: &mut App) {
    use crate::game::player::WireKind;
    let g = &app.game;
    let v = &g.view;
    let ctx = &app.ctx;
    let (w, h) = (v.width, v.height);
    // simulation.wipe
    ctx.clear_rect(0.0, 0.0, w, h);
    // simulation.camera
    ctx.save();
    let _ = ctx.translate(v.width2, v.height2);
    let z = v.zoom / v.edge_zoom_out_smooth;
    let _ = ctx.scale(z, z);
    let _ = ctx.translate(-v.width2 + v.trans_x, -v.height2 + v.trans_y);

    // level.custom (level.initial)
    // binary number of localSettings.runCount (a fresh install is 0)
    {
        let (height, width, y_off) = (20.0, 8.0, -40.0);
        let mut x_off = -130.0;
        set_stroke(ctx, "#bff");
        ctx.set_line_width(1.5);
        ctx.begin_path();
        // "0"
        ctx.move_to(x_off, y_off);
        ctx.line_to(x_off, y_off + height);
        ctx.line_to(x_off + width, y_off + height);
        ctx.line_to(x_off + width, y_off);
        ctx.line_to(x_off, y_off);
        x_off += 10.0 + width;
        let _ = x_off;
        ctx.stroke();
    }
    ctx.begin_path();
    set_stroke(ctx, "#ccc");
    ctx.set_line_width(5.0);
    for (op, x, y) in crate::wires::WIRES.iter() {
        if *op == 0 {
            ctx.move_to(*x, *y);
        } else {
            ctx.line_to(*x, *y);
        }
    }
    ctx.stroke();
    // squares that look like they keep the wires in place
    ctx.begin_path();
    ctx.rect(1600.0, -500.0, 90.0, 100.0);
    ctx.rect(-55.0, -285.0, 12.0, 100.0);
    ctx.rect(1100.0, -497.0, 8.0, 54.0);
    ctx.rect(2285.0, -200.0, 80.0, 10.0);
    ctx.rect(1110.0, -70.0, 100.0, 10.0);
    set_fill(ctx, "#ccc");
    ctx.fill();
    // exit room
    set_fill(ctx, "#f2f2f2");
    ctx.fill_rect(2600.0, -600.0, 400.0, 300.0);
    // level.exit.drawAndCheck (door)
    {
        let (ex, ey) = (2800.0, -335.0);
        ctx.begin_path();
        ctx.move_to(ex, ey + 30.0);
        ctx.line_to(ex, ey - 80.0);
        ctx.bezier_curve_to(ex, ey - 170.0, ex + 100.0, ey - 170.0, ex + 100.0, ey - 80.0);
        ctx.line_to(ex + 100.0, ey + 30.0);
        ctx.line_to(ex, ey + 30.0);
        set_fill(ctx, "#0ff");
        ctx.fill();
        let _ = app.exit_count;
    }

    // simulation.draw.body (blocks)
    ctx.begin_path();
    for &i in &g.s.body {
        let vs = &g.engine.bodies[i].vertices;
        ctx.move_to(vs[0].x, vs[0].y);
        for j in 1..vs.len() {
            ctx.line_to(vs[j].x, vs[j].y);
        }
        ctx.line_to(vs[0].x, vs[0].y);
    }
    ctx.set_line_width(2.0);
    set_fill(ctx, "rgba(140,140,140,0.85)");
    ctx.fill();
    set_stroke(ctx, "#222");
    ctx.stroke();

    // mobs.loop: the five wires, last mob first
    for wi in (0..g.s.wires.len()).rev() {
        let wm = &g.s.wires[wi];
        let p = g.engine.bodies[wm.body].position;
        let (wire_x, lw, color) = match wm.kind {
            WireKind::Head => (-50.0, 15.0, "#000"),
            WireKind::KneeLeft => (-50.0 - 35.0, 5.0, "#333"),
            WireKind::Knee => (-50.0 - 20.0, 5.0, "#222"),
            WireKind::FootLeft => (-50.0 + 26.0, 5.0, "#222"),
            WireKind::Foot => (-50.0 + 16.0, 5.0, "#111"),
        };
        ctx.begin_path();
        ctx.move_to(wire_x, -1000.0);
        ctx.quadratic_curve_to(wire_x, 0.0, p.x, p.y);
        if wm.kind == WireKind::Head && !wm.free {
            let mp = g.s.m.pos;
            ctx.line_to(mp.x + 30.0 * crate::matter::fmath::cos(v.angle + PI), mp.y + 30.0 * crate::matter::fmath::sin(v.angle + PI));
        }
        ctx.set_line_cap("butt");
        ctx.set_line_width(lw);
        set_stroke(ctx, color);
        ctx.stroke();
        ctx.set_line_cap("round");
    }

    // m.draw (defaultDraw)
    {
        let mp = g.s.m.pos;
        set_fill(ctx, "hsl(0,0%,100%)");
        ctx.save();
        ctx.set_global_alpha(1.0);
        let _ = ctx.translate(mp.x, mp.y);
        let og = g.s.m.on_ground;
        let (hb, kb, fb) = v.leg_back;
        draw_leg(ctx, (hb.x, hb.y), (kb.x, kb.y), (fb.x, fb.y), v.flip_legs, og, "#4a4a4a");
        draw_leg(ctx, (v.hip.x, v.hip.y), (v.knee.x, v.knee.y), (v.foot.x, v.foot.y), v.flip_legs, og, "#333");
        let _ = ctx.rotate(v.angle);
        ctx.begin_path();
        let _ = ctx.arc(0.0, 0.0, 30.0, 0.0, 2.0 * PI);
        let grd = ctx.create_linear_gradient(-30.0, 0.0, 30.0, 0.0);
        let _ = grd.add_color_stop(0.0, "hsl(0,0%,75%)");
        let _ = grd.add_color_stop(1.0, "hsl(0,0%,100%)");
        ctx.set_fill_style_canvas_gradient(&grd);
        ctx.fill();
        let _ = ctx.arc(15.0, 0.0, 4.0, 0.0, 2.0 * PI);
        set_stroke(ctx, "#333");
        ctx.set_line_width(2.0);
        ctx.stroke();
        ctx.restore();
    }

    // m.hold -> m.drawRegenEnergy (field emitter, nothing held)
    {
        let m = &g.s.m;
        let (y_off, height, range) = (m.pos.y - 50.0, 10.0, 60.0);
        if m.energy > m.max_energy {
            let width = range * ((m.energy + 1.0 - m.max_energy).ln() + m.max_energy);
            set_fill(ctx, "#0cf");
            ctx.fill_rect(m.pos.x - width / 2.0, y_off, width, height);
        } else {
            let x_off = m.pos.x - range * m.max_energy / 2.0;
            set_fill(ctx, "rgba(0, 0, 0, 0.4)");
            ctx.fill_rect(x_off, y_off, range * m.max_energy, height);
            set_fill(ctx, "#0cf");
            ctx.fill_rect(x_off, y_off, range * m.energy, height);
        }
    }

    // level.customTopLayer
    set_fill(ctx, "rgba(0,255,255,0.05)");
    ctx.fill_rect(2600.0, -600.0, 400.0, 300.0);
    set_fill(ctx, "rgba(68, 68, 68,0.95)");
    ctx.fill_rect(2030.0, -2800.0, 150.0, 1800.0);
    ctx.fill_rect(2030.0, 0.0, 150.0, 1800.0);
    set_fill(ctx, "rgba(68, 68, 68,0.98)");
    ctx.fill_rect(-2925.0, -2800.0, 2775.0, 2650.0);

    // simulation.draw.drawMapPathDefault
    set_fill(ctx, "#444");
    ctx.fill_with_path_2d(&app.map_path);

    ctx.restore();
    // simulation.drawCursor
    let m = v.mouse;
    ctx.begin_path();
    ctx.move_to(m.x - 10.0, m.y);
    ctx.line_to(m.x + 10.0, m.y);
    ctx.move_to(m.x, m.y - 10.0);
    ctx.line_to(m.x, m.y + 10.0);
    ctx.set_line_width(2.0);
    set_stroke(ctx, "#000");
    ctx.stroke();
}

fn frame(_t: f64) {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        let app = match a.as_mut() {
            Some(x) => x,
            None => return,
        };
        let n = now();
        let elapsed = n - app.then;
        if elapsed > app.fps_interval {
            app.then = n - (elapsed % app.fps_interval);
            let input = app.input;
            app.game.step(input);
            render(app);
        }
    });
    request_frame();
}

fn request_frame() {
    thread_local! {
        static CB: RefCell<Option<Closure<dyn FnMut(f64)>>> = RefCell::new(None);
    }
    CB.with(|cb| {
        if cb.borrow().is_none() {
            *cb.borrow_mut() = Some(Closure::wrap(Box::new(frame) as Box<dyn FnMut(f64)>));
        }
        let c = cb.borrow();
        let _ = window().request_animation_frame(c.as_ref().unwrap().as_ref().unchecked_ref());
    });
}

fn key_set(code: &str, down: bool) {
    APP.with(|a| {
        if let Some(app) = a.borrow_mut().as_mut() {
            match code {
                "KeyW" | "ArrowUp" => app.input.up = down,
                "KeyS" | "ArrowDown" => app.input.down = down,
                "KeyA" | "ArrowLeft" => app.input.left = down,
                "KeyD" | "ArrowRight" => app.input.right = down,
                _ => {}
            }
        }
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    let doc = window().document().unwrap();
    let canvas: HtmlCanvasElement = doc.get_element_by_id("canvas").unwrap().dyn_into().unwrap();
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d").unwrap().unwrap().dyn_into().unwrap();
    let w = window().inner_width().unwrap().as_f64().unwrap();
    let h = window().inner_height().unwrap().as_f64().unwrap();
    let mut game = Game::with_size(w, h);
    game.level_initial();
    let map_path = build_map_path(&game);
    let mut app = App { game, ctx, canvas, map_path, input: Input::default(), then: now(), fps_interval: 1000.0 / 72.0, exit_count: 0.0 };
    setup_canvas(&mut app);
    // simulation.setZoom after the canvas size is known
    let zs = app.game.view.zoom_scale;
    app.game.view.set_zoom(zs);
    setup_hud(&app);
    APP.with(|a| *a.borrow_mut() = Some(app));

    let kd = Closure::wrap(Box::new(|e: web_sys::KeyboardEvent| key_set(&e.code(), true)) as Box<dyn FnMut(_)>);
    let ku = Closure::wrap(Box::new(|e: web_sys::KeyboardEvent| key_set(&e.code(), false)) as Box<dyn FnMut(_)>);
    let mm = Closure::wrap(Box::new(|e: web_sys::MouseEvent| {
        APP.with(|a| {
            if let Some(app) = a.borrow_mut().as_mut() {
                app.game.view.mouse = crate::matter::V { x: e.client_x() as f64, y: e.client_y() as f64 };
            }
        });
    }) as Box<dyn FnMut(_)>);
    let rs = Closure::wrap(Box::new(|_e: web_sys::Event| {
        APP.with(|a| {
            if let Some(app) = a.borrow_mut().as_mut() {
                setup_canvas(app);
            }
        });
    }) as Box<dyn FnMut(_)>);
    let win = window();
    let _ = win.add_event_listener_with_callback("keydown", kd.as_ref().unchecked_ref());
    let _ = win.add_event_listener_with_callback("keyup", ku.as_ref().unchecked_ref());
    let _ = win.add_event_listener_with_callback("resize", rs.as_ref().unchecked_ref());
    let _ = doc.body().unwrap().add_event_listener_with_callback("mousemove", mm.as_ref().unchecked_ref());
    kd.forget();
    ku.forget();
    mm.forget();
    rs.forget();
    request_frame();
}
