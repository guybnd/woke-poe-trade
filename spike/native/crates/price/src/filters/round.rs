//! Rounding of a roll and of the range searched around it (TypeScript's util.ts).

use woke_core::data::Decimals;

/// `Decimals::round`, by the name its callers know.
pub fn round_roll(value: f64, dp: Decimals) -> f64 { dp.round(value) }

/// The value `percent` up or down, rounded with `method` (floor or ceil).
pub fn percent_roll(value: f64, percent: f64, method: fn(f64) -> f64, dp: Decimals) -> f64 {
    percent_roll_delta(value, value.abs(), percent, method, dp)
}

/// The value moved by `percent` of `delta`.
pub fn percent_roll_delta(value: f64, delta: f64, percent: f64, method: fn(f64) -> f64, dp: Decimals) -> f64 {
    let moved = value + delta * percent / 100.0;
    let rounding = dp.rounding(value);
    method((moved + f64::EPSILON) * rounding) / rounding
}
