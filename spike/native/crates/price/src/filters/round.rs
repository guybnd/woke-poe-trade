//! Rounding of a roll and of the range searched around it (TypeScript's util.ts).

use woke_core::data::Decimals;
use woke_core::js;

fn rounding(value: f64, dp: Decimals) -> f64 {
    let places = match dp {
        Decimals::Places(n) => i32::from(n),
        Decimals::Flag(false) => 0,
        Decimals::Flag(true) if value.abs() >= 10.0 => 0,
        Decimals::Flag(true) => if value.abs() < 2.3 { 2 } else { 1 },
    };
    10f64.powi(places)
}

pub fn round_roll(value: f64, dp: Decimals) -> f64 {
    let rounding = rounding(value, dp);
    // 1.15 * 100 is 114.999...: a nudge away from zero keeps the float error out.
    let scaled = value * rounding;
    (scaled + js::sign(scaled) * 1e-9).trunc() / rounding
}

/// The value `percent` up or down, rounded with `method` (floor or ceil).
pub fn percent_roll(value: f64, percent: f64, method: fn(f64) -> f64, dp: Decimals) -> f64 {
    percent_roll_delta(value, value.abs(), percent, method, dp)
}

/// The value moved by `percent` of `delta`.
pub fn percent_roll_delta(value: f64, delta: f64, percent: f64, method: fn(f64) -> f64, dp: Decimals) -> f64 {
    let moved = value + delta * percent / 100.0;
    let rounding = rounding(value, dp);
    method((moved + f64::EPSILON) * rounding) / rounding
}
