//! Numbers as JavaScript rounds them, and the middle of a list.

/// `Math.round(x)`: halves go up.
pub fn round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}
/// `Math.floor(x + 0.5)`: the same but for the number just under 0.5 and odd
/// ones past 2^52, which go up here. For sizes and prices.
pub fn half_up(x: f64) -> f64 { (x + 0.5).floor() }

/// The middle value, the mean of the two middle ones for an even count.
pub fn median(values: &[f64]) -> Option<f64> {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    if v.is_empty() { None } else if v.len() % 2 == 1 { Some(v[mid]) } else { Some((v[mid - 1] + v[mid]) / 2.) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn halves_go_up() {
        for (x, to) in [(2.5, 3.), (-2.5, -2.), (-0.5, 0.), (1.49, 1.), (-7., -7.)] { assert_eq!((round(x), half_up(x)), (to, to), "{x}") }
        let under = 0.499_999_999_999_999_94;
        assert_eq!((round(under), half_up(under)), (0., 1.));
        assert!(round(f64::NAN).is_nan() && half_up(f64::NAN).is_nan());
    }
    #[test]
    fn the_middle() {
        assert_eq!((median(&[]), median(&[3., 1., 2.]), median(&[4., 1., 2., 3.])), (None, Some(2.), Some(2.5)));
    }
}
