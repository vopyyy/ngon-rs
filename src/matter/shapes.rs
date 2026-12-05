//! Bodies.rectangle / trapezoid / circle / polygon (convex fromVertices only).

use super::body::{Bodies, BodyOptions};
use super::geometry::{vertices, V};

#[derive(Clone, Debug, Default)]
pub struct Chamfer {
    pub radius: Vec<f64>,
    pub quality: f64,
    pub quality_min: f64,
    pub quality_max: f64,
}

fn apply_chamfer(pts: Vec<V>, ch: &Option<Chamfer>) -> Vec<V> {
    match ch {
        None => pts,
        Some(c) => {
            let q = if c.quality == 0.0 { -1.0 } else { c.quality };
            vertices::chamfer(&pts, &c.radius, q, c.quality_min, c.quality_max)
        }
    }
}

pub fn rectangle(b: &mut Bodies, x: f64, y: f64, w: f64, h: f64, opts: &BodyOptions, ch: Option<Chamfer>) -> usize {
    let mut o = opts.clone();
    let pts = vec![V { x: 0.0, y: 0.0 }, V { x: w, y: 0.0 }, V { x: w, y: h }, V { x: 0.0, y: h }];
    let pts = apply_chamfer(pts, &ch);
    if o.label.is_none() {
        o.label = Some("Rectangle Body".to_string());
    }
    if o.position.is_none() {
        o.position = Some(V { x, y });
    }
    if o.vertices.is_none() {
        o.vertices = Some(pts);
    }
    b.create(&o)
}

pub fn trapezoid(b: &mut Bodies, x: f64, y: f64, w: f64, h: f64, slope: f64, opts: &BodyOptions, ch: Option<Chamfer>) -> usize {
    let slope = slope * 0.5;
    let rl = w * slope;
    let d = rl + (1.0 - 2.0 * slope) * w;
    let p = d + rl;
    let pts = if slope < 0.5 {
        vec![V { x: 0.0, y: 0.0 }, V { x: rl, y: -h }, V { x: d, y: -h }, V { x: p, y: 0.0 }]
    } else {
        vec![V { x: 0.0, y: 0.0 }, V { x: d, y: -h }, V { x: p, y: 0.0 }]
    };
    let pts = apply_chamfer(pts, &ch);
    let mut o = opts.clone();
    if o.label.is_none() {
        o.label = Some("Trapezoid Body".to_string());
    }
    if o.position.is_none() {
        o.position = Some(V { x, y });
    }
    if o.vertices.is_none() {
        o.vertices = Some(pts);
    }
    b.create(&o)
}

pub fn circle(b: &mut Bodies, x: f64, y: f64, radius: f64, opts: &BodyOptions, max_sides: Option<f64>, ch: Option<Chamfer>) -> usize {
    let a = max_sides.unwrap_or(25.0);
    let mut sides = (10.0f64.max(a.min(radius))).ceil() as i64;
    if sides % 2 == 1 {
        sides += 1;
    }
    let mut o = opts.clone();
    if o.label.is_none() {
        o.label = Some("Circle Body".to_string());
    }
    if o.circle_radius.is_none() {
        o.circle_radius = Some(radius);
    }
    polygon(b, x, y, sides as usize, radius, &o, ch)
}

pub fn polygon(b: &mut Bodies, x: f64, y: f64, sides: usize, radius: f64, opts: &BodyOptions, ch: Option<Chamfer>) -> usize {
    if sides < 3 {
        return circle(b, x, y, radius, opts, None, ch);
    }
    let theta = 2.0 * std::f64::consts::PI / sides as f64;
    let offset = theta * 0.5;
    let mut pts = Vec::new();
    for i in 0..sides {
        let angle = offset + i as f64 * theta;
        let vx = crate::matter::fmath::cos(angle) * radius;
        let vy = crate::matter::fmath::sin(angle) * radius;
        // JS: v.toFixed(3) then parsed back by Vertices.fromPath
        let px: f64 = format!("{:.3}", vx).parse().unwrap();
        let py: f64 = format!("{:.3}", vy).parse().unwrap();
        pts.push(V { x: px, y: py });
    }
    let pts = apply_chamfer(pts, &ch);
    let mut o = opts.clone();
    if o.label.is_none() {
        o.label = Some("Polygon Body".to_string());
    }
    if o.position.is_none() {
        o.position = Some(V { x, y });
    }
    if o.vertices.is_none() {
        o.vertices = Some(pts);
    }
    b.create(&o)
}

/// Bodies.fromVertices for a single convex polygon (no decomposition).
pub fn from_vertices_convex(b: &mut Bodies, x: f64, y: f64, pts: &[V], opts: &BodyOptions) -> usize {
    let mut p = pts.to_vec();
    let convex = vertices::is_convex(&p);
    if convex == Some(true) {
        vertices::clockwise_sort(&mut p);
    } else {
        p = vertices::hull(&p);
    }
    let mut o = opts.clone();
    o.position = Some(V { x, y });
    o.vertices = Some(p);
    b.create(&o)
}
