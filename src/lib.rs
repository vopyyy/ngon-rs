//! Rust port of n-gon. `matter` is bit-exact against the Matter.js build n-gon ships (0.18.0-alpha+0eeceb5).

pub mod game;
pub mod matter;
pub mod wires;

#[cfg(target_arch = "wasm32")]
pub mod web;
