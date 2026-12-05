use std::cell::Cell;

thread_local! {
    static NEXT_ID: Cell<u32> = const { Cell::new(0) };
    static SEED: Cell<f64> = const { Cell::new(0.0) };
}

/// Common.nextId
pub fn next_id() -> u32 {
    NEXT_ID.with(|c| {
        let v = c.get();
        c.set(v + 1);
        v
    })
}

pub fn set_next_id(v: u32) {
    NEXT_ID.with(|c| c.set(v));
}

/// Common.random() with the default [0,1) range, using the seeded LCG.
/// Body.create calls Common.choose which consumes one value per body, so this must advance.
pub fn random() -> f64 {
    SEED.with(|s| {
        let v = (9301.0 * s.get() + 49297.0) % 233280.0;
        s.set(v);
        v / 233280.0
    })
}

pub fn random_range(min: f64, max: f64) -> f64 {
    min + random() * (max - min)
}

pub fn seed() -> f64 {
    SEED.with(|s| s.get())
}

pub fn set_seed(v: f64) {
    SEED.with(|s| s.set(v));
}

/// Common.choose: picks an element using the seeded random.
pub fn choose_index(len: usize) -> usize {
    (random() * len as f64).floor() as usize
}

pub fn clamp(v: f64, min: f64, max: f64) -> f64 {
    if v < min {
        min
    } else if v > max {
        max
    } else {
        v
    }
}

pub fn sign(v: f64) -> f64 {
    if v < 0.0 {
        -1.0
    } else {
        1.0
    }
}
