//! Vector, Vertices, Bounds, Axes (ported 1:1 from the bundled Matter.js).

use super::common;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V {
    pub x: f64,
    pub y: f64,
}

pub fn v(x: f64, y: f64) -> V {
    V { x, y }
}

pub mod vector {
    use super::V;

    pub fn magnitude(a: V) -> f64 {
        (a.x * a.x + a.y * a.y).sqrt()
    }
    pub fn magnitude_squared(a: V) -> f64 {
        a.x * a.x + a.y * a.y
    }
    pub fn rotate(a: V, angle: f64) -> V {
        let c = crate::matter::fmath::cos(angle);
        let s = crate::matter::fmath::sin(angle);
        V { x: a.x * c - a.y * s, y: a.x * s + a.y * c }
    }
    pub fn rotate_about(a: V, angle: f64, point: V) -> V {
        let c = crate::matter::fmath::cos(angle);
        let s = crate::matter::fmath::sin(angle);
        let x = point.x + ((a.x - point.x) * c - (a.y - point.y) * s);
        let y = point.y + ((a.x - point.x) * s + (a.y - point.y) * c);
        V { x, y }
    }
    pub fn normalise(a: V) -> V {
        let m = magnitude(a);
        if m == 0.0 {
            V { x: 0.0, y: 0.0 }
        } else {
            V { x: a.x / m, y: a.y / m }
        }
    }
    pub fn dot(a: V, b: V) -> f64 {
        a.x * b.x + a.y * b.y
    }
    pub fn cross(a: V, b: V) -> f64 {
        a.x * b.y - a.y * b.x
    }
    pub fn cross3(a: V, b: V, c: V) -> f64 {
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    }
    pub fn add(a: V, b: V) -> V {
        V { x: a.x + b.x, y: a.y + b.y }
    }
    pub fn sub(a: V, b: V) -> V {
        V { x: a.x - b.x, y: a.y - b.y }
    }
    pub fn mult(a: V, s: f64) -> V {
        V { x: a.x * s, y: a.y * s }
    }
    pub fn div(a: V, s: f64) -> V {
        V { x: a.x / s, y: a.y / s }
    }
    pub fn perp(a: V, negate: bool) -> V {
        let n = if negate { -1.0 } else { 1.0 };
        V { x: n * -a.y, y: n * a.x }
    }
    pub fn neg(a: V) -> V {
        V { x: -a.x, y: -a.y }
    }
    pub fn angle(a: V, b: V) -> f64 {
        crate::matter::fmath::atan2(b.y - a.y, b.x - a.x)
    }
}

use vector as vec;

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub x: f64,
    pub y: f64,
    pub index: usize,
    /// arena index of the body (part) that owns this vertex
    pub body: usize,
    pub is_internal: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds {
    pub min: V,
    pub max: V,
}

impl Bounds {
    pub fn create(points: &[Vertex]) -> Bounds {
        let mut b = Bounds::default();
        if !points.is_empty() {
            b.update(points, None);
        }
        b
    }

    pub fn from_points(points: &[V]) -> Bounds {
        let mut b = Bounds::default();
        b.min.x = f64::INFINITY;
        b.max.x = f64::NEG_INFINITY;
        b.min.y = f64::INFINITY;
        b.max.y = f64::NEG_INFINITY;
        for p in points {
            if p.x > b.max.x { b.max.x = p.x; }
            if p.x < b.min.x { b.min.x = p.x; }
            if p.y > b.max.y { b.max.y = p.y; }
            if p.y < b.min.y { b.min.y = p.y; }
        }
        b
    }

    /// Bounds.update(bounds, vertices, velocity)
    pub fn update(&mut self, vertices: &[Vertex], velocity: Option<V>) {
        self.min.x = f64::INFINITY;
        self.max.x = f64::NEG_INFINITY;
        self.min.y = f64::INFINITY;
        self.max.y = f64::NEG_INFINITY;
        for p in vertices {
            if p.x > self.max.x { self.max.x = p.x; }
            if p.x < self.min.x { self.min.x = p.x; }
            if p.y > self.max.y { self.max.y = p.y; }
            if p.y < self.min.y { self.min.y = p.y; }
        }
        if let Some(vel) = velocity {
            if vel.x > 0.0 { self.max.x += vel.x; } else { self.min.x += vel.x; }
            if vel.y > 0.0 { self.max.y += vel.y; } else { self.min.y += vel.y; }
        }
    }

    pub fn contains(&self, p: V) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    pub fn overlaps(&self, o: &Bounds) -> bool {
        self.min.x <= o.max.x && self.max.x >= o.min.x && self.max.y >= o.min.y && self.min.y <= o.max.y
    }

    pub fn translate(&mut self, t: V) {
        self.min.x += t.x;
        self.max.x += t.x;
        self.min.y += t.y;
        self.max.y += t.y;
    }

    pub fn shift(&mut self, p: V) {
        let w = self.max.x - self.min.x;
        let h = self.max.y - self.min.y;
        self.min.x = p.x;
        self.max.x = p.x + w;
        self.min.y = p.y;
        self.max.y = p.y + h;
    }
}

pub mod vertices {
    use super::*;

    pub fn create(points: &[V], body: usize) -> Vec<Vertex> {
        points
            .iter()
            .enumerate()
            .map(|(i, p)| Vertex { x: p.x, y: p.y, index: i, body, is_internal: false })
            .collect()
    }

    fn vx(v: &Vertex) -> V {
        V { x: v.x, y: v.y }
    }

    pub fn centre(vs: &[Vertex]) -> V {
        let area = self::area(vs, true);
        let mut c = V { x: 0.0, y: 0.0 };
        for i in 0..vs.len() {
            let j = (i + 1) % vs.len();
            let cross = vec::cross(vx(&vs[i]), vx(&vs[j]));
            let temp = vec::mult(vec::add(vx(&vs[i]), vx(&vs[j])), cross);
            c = vec::add(c, temp);
        }
        vec::div(c, 6.0 * area)
    }

    pub fn centre_pts(vs: &[V]) -> V {
        let vv: Vec<Vertex> = vs.iter().enumerate().map(|(i, p)| Vertex { x: p.x, y: p.y, index: i, body: 0, is_internal: false }).collect();
        centre(&vv)
    }

    pub fn mean(vs: &[Vertex]) -> V {
        let mut a = V { x: 0.0, y: 0.0 };
        for p in vs {
            a.x += p.x;
            a.y += p.y;
        }
        vec::div(a, vs.len() as f64)
    }

    pub fn area(vs: &[Vertex], signed: bool) -> f64 {
        let mut a = 0.0;
        let mut j = vs.len() - 1;
        for i in 0..vs.len() {
            a += (vs[j].x - vs[i].x) * (vs[j].y + vs[i].y);
            j = i;
        }
        if signed {
            a / 2.0
        } else {
            a.abs() / 2.0
        }
    }

    pub fn area_pts(vs: &[V]) -> f64 {
        let mut a = 0.0;
        let mut j = vs.len() - 1;
        for i in 0..vs.len() {
            a += (vs[j].x - vs[i].x) * (vs[j].y + vs[i].y);
            j = i;
        }
        a.abs() / 2.0
    }

    pub fn inertia(vs: &[Vertex], mass: f64) -> f64 {
        let mut numerator = 0.0;
        let mut denominator = 0.0;
        for n in 0..vs.len() {
            let i = (n + 1) % vs.len();
            let cross = vec::cross(vx(&vs[i]), vx(&vs[n])).abs();
            numerator += cross * (vec::dot(vx(&vs[i]), vx(&vs[i])) + vec::dot(vx(&vs[i]), vx(&vs[n])) + vec::dot(vx(&vs[n]), vx(&vs[n])));
            denominator += cross;
        }
        (mass / 6.0) * (numerator / denominator)
    }

    /// Vertices.translate(vertices, vector, scalar)
    pub fn translate(vs: &mut [Vertex], t: V, scalar: f64) {
        let tx = t.x * scalar;
        let ty = t.y * scalar;
        for p in vs.iter_mut() {
            p.x += tx;
            p.y += ty;
        }
    }

    pub fn rotate(vs: &mut [Vertex], angle: f64, point: V) {
        if angle == 0.0 {
            return;
        }
        let c = crate::matter::fmath::cos(angle);
        let s = crate::matter::fmath::sin(angle);
        for p in vs.iter_mut() {
            let dx = p.x - point.x;
            let dy = p.y - point.y;
            p.x = point.x + (dx * c - dy * s);
            p.y = point.y + (dx * s + dy * c);
        }
    }

    pub fn contains(vs: &[Vertex], point: V) -> bool {
        let px = point.x;
        let py = point.y;
        let n = vs.len();
        let mut prev = vs[n - 1];
        for i in 0..n {
            let cur = vs[i];
            if (px - prev.x) * (cur.y - prev.y) + (py - prev.y) * (prev.x - cur.x) > 0.0 {
                return false;
            }
            prev = cur;
        }
        true
    }

    pub fn scale(vs: &mut [Vertex], sx: f64, sy: f64, point: Option<V>) {
        if sx == 1.0 && sy == 1.0 {
            return;
        }
        let point = point.unwrap_or_else(|| centre(vs));
        for p in vs.iter_mut() {
            let d = vec::sub(V { x: p.x, y: p.y }, point);
            p.x = point.x + d.x * sx;
            p.y = point.y + d.y * sy;
        }
    }

    /// Vertices.chamfer. `radius` list, quality -1 = auto.
    pub fn chamfer(vs: &[V], radius: &[f64], quality: f64, quality_min: f64, quality_max: f64) -> Vec<V> {
        let radius: Vec<f64> = if radius.is_empty() { vec![8.0] } else { radius.to_vec() };
        let quality_min = if quality_min == 0.0 { 2.0 } else { quality_min };
        let quality_max = if quality_max == 0.0 { 14.0 } else { quality_max };
        let mut out = Vec::new();
        let n = vs.len();
        for i in 0..n {
            let prev = vs[if i >= 1 { i - 1 } else { n - 1 }];
            let cur = vs[i];
            let next = vs[(i + 1) % n];
            let r = radius[if i < radius.len() { i } else { radius.len() - 1 }];
            if r != 0.0 {
                let prev_normal = vec::normalise(V { x: cur.y - prev.y, y: prev.x - cur.x });
                let next_normal = vec::normalise(V { x: next.y - cur.y, y: cur.x - next.x });
                let diagonal_radius = (2.0 * r.powi(2)).sqrt();
                let radius_vector = vec::mult(prev_normal, r);
                let mid_normal = vec::normalise(vec::mult(vec::add(prev_normal, next_normal), 0.5));
                let scaled_vertex = vec::sub(cur, vec::mult(mid_normal, diagonal_radius));
                let mut precision = quality;
                if quality == -1.0 {
                    precision = 1.75 * crate::matter::fmath::pow(r, 0.32);
                }
                precision = common::clamp(precision, quality_min, quality_max);
                if precision % 2.0 == 1.0 {
                    precision += 1.0;
                }
                let alpha = crate::matter::fmath::acos(vec::dot(prev_normal, next_normal)) / precision;
                let mut j = 0.0;
                while j < precision {
                    out.push(vec::add(vec::rotate(radius_vector, alpha * j), scaled_vertex));
                    j += 1.0;
                }
            } else {
                out.push(cur);
            }
        }
        out
    }

    pub fn clockwise_sort(vs: &mut Vec<V>) {
        let m = mean_pts(vs);
        vs.sort_by(|a, b| {
            let d = vec::angle(m, *a) - vec::angle(m, *b);
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    pub fn mean_pts(vs: &[V]) -> V {
        let mut a = V { x: 0.0, y: 0.0 };
        for p in vs {
            a.x += p.x;
            a.y += p.y;
        }
        vec::div(a, vs.len() as f64)
    }

    /// Returns Some(true/false) for convex/concave, None if fewer than 3 points or degenerate (JS null).
    pub fn is_convex(vs: &[V]) -> Option<bool> {
        let n = vs.len();
        if n < 3 {
            return None;
        }
        let mut flag = 0;
        for i in 0..n {
            let j = (i + 1) % n;
            let k = (i + 2) % n;
            let mut z = (vs[j].x - vs[i].x) * (vs[k].y - vs[j].y);
            z -= (vs[j].y - vs[i].y) * (vs[k].x - vs[j].x);
            if z < 0.0 {
                flag |= 1;
            } else if z > 0.0 {
                flag |= 2;
            }
            if flag == 3 {
                return Some(false);
            }
        }
        if flag != 0 {
            Some(true)
        } else {
            None
        }
    }

    pub fn hull(vs: &[V]) -> Vec<V> {
        let mut sorted = vs.to_vec();
        sorted.sort_by(|a, b| {
            let d = a.x - b.x;
            let d = if d != 0.0 { d } else { a.y - b.y };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut upper: Vec<V> = Vec::new();
        let mut lower: Vec<V> = Vec::new();
        for i in 0..sorted.len() {
            let p = sorted[i];
            while lower.len() >= 2 && vec::cross3(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
                lower.pop();
            }
            lower.push(p);
        }
        for i in (0..sorted.len()).rev() {
            let p = sorted[i];
            while upper.len() >= 2 && vec::cross3(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
                upper.pop();
            }
            upper.push(p);
        }
        upper.pop();
        lower.pop();
        upper.extend(lower);
        upper
    }
}

pub mod axes {
    use super::*;

    /// Axes.fromVertices: keyed by gradient string, insertion ordered (first key position wins, last value wins).
    pub fn from_vertices(vs: &[Vertex]) -> Vec<V> {
        let mut keys: Vec<String> = Vec::new();
        let mut vals: Vec<V> = Vec::new();
        for i in 0..vs.len() {
            let j = (i + 1) % vs.len();
            let normal = vec::normalise(V { x: vs[j].y - vs[i].y, y: vs[i].x - vs[j].x });
            let gradient = if normal.y == 0.0 { f64::INFINITY } else { normal.x / normal.y };
            let key = to_fixed3(gradient);
            if let Some(pos) = keys.iter().position(|k| *k == key) {
                vals[pos] = normal;
            } else {
                keys.push(key);
                vals.push(normal);
            }
        }
        vals
    }

    /// JS Number.prototype.toFixed(3) (only used as a map key).
    fn to_fixed3(x: f64) -> String {
        if x.is_infinite() {
            return if x > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() };
        }
        if x.is_nan() {
            return "NaN".to_string();
        }
        let x = if x == 0.0 { 0.0 } else { x };
        format!("{:.3}", x)
    }

    pub fn rotate(axes: &mut [V], angle: f64) {
        if angle == 0.0 {
            return;
        }
        let c = crate::matter::fmath::cos(angle);
        let s = crate::matter::fmath::sin(angle);
        for a in axes.iter_mut() {
            let xx = a.x * c - a.y * s;
            a.y = a.x * s + a.y * c;
            a.x = xx;
        }
    }
}
