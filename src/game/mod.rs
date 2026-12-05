//! Game layer: player, input, level geometry, and the per-frame loop (mirrors simulation.normalLoop).
//! Only physics-relevant state is ported at this stage (no drawing yet).

pub mod level;
pub mod player;
pub mod view;

pub use player::{Game, Input};

/// Collision categories (index.js `cat`).
pub mod cat {
    pub const PLAYER: u32 = 0x1;
    pub const MAP: u32 = 0x10;
    pub const BODY: u32 = 0x100;
    pub const BULLET: u32 = 0x1000;
    pub const POWER_UP: u32 = 0x10000;
    pub const MOB: u32 = 0x100000;
    pub const MOB_BULLET: u32 = 0x1000000;
    pub const MOB_SHIELD: u32 = 0x10000000;
}

/// Vertices.fromPath: pulls numbers pairwise out of the string (same as the JS regex `L?\s*([-\d.e]+)[\s,]*([-\d.e]+)*`).
pub fn from_path(path: &str) -> Vec<crate::matter::V> {
    let mut nums: Vec<f64> = Vec::new();
    let mut cur = String::new();
    let flush = |cur: &mut String, nums: &mut Vec<f64>| {
        if !cur.is_empty() {
            if let Ok(v) = cur.parse::<f64>() {
                nums.push(v);
            }
            cur.clear();
        }
    };
    for ch in path.chars() {
        if ch.is_ascii_digit() || ch == '-' || ch == '.' || ch == 'e' {
            cur.push(ch);
        } else {
            flush(&mut cur, &mut nums);
        }
    }
    flush(&mut cur, &mut nums);
    nums.chunks(2).filter(|c| c.len() == 2).map(|c| crate::matter::V { x: c[0], y: c[1] }).collect()
}
