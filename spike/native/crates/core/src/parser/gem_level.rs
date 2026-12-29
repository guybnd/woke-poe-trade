//! What a PoE 2 gem says corruption did to its level.

/// "+1 Level from Corruption (augmented)". Below 0 where it took one.
pub fn from_corruption(line: &str) -> Option<f64> {
    let text = line.trim();
    let (sign, rest) = text.strip_prefix('+').map(|r| (1., r)).or_else(|| text.strip_prefix(['-', '\u{2212}']).map(|r| (-1., r)))?;
    let digits = rest.find(|c: char| !c.is_ascii_digit())?;
    let said = rest[digits..].trim_end_matches(" (augmented)");
    matches!(said, " Level from Corruption" | " Levels from Corruption").then(|| rest[..digits].parse::<f64>().ok().map(|n| sign * n))?
}
