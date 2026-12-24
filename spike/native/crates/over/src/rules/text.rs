//! How alike two texts are, for the reader's near misses.

/// 1 for the same text, 0 for nothing alike: the edits from one to the other
/// against the longer one's length.
pub fn similarity(a: &[u8], b: &[u8]) -> f64 {
    if a.is_empty() && b.is_empty() { return 1. }
    1. - edits(a, b) as f64 / a.len().max(b.len()) as f64
}
fn edits<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    if a == b { return 0 }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let next = (corner + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], next);
        }
    }
    row[b.len()]
}
/// Small letters and single spaces only.
pub fn simplify(s: &str) -> String {
    let small: String = s.to_lowercase().chars().map(|c| if c.is_ascii_lowercase() { c } else { ' ' }).collect();
    small.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}

/// Words of letters only, small, one space between: "Nothin' to drink..." is "nothin to drink".
pub fn words(s: &str) -> String {
    s.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}
/// Letters and digits only, small.
pub fn compact(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }
/// The edits from one to the other; None when more than `most`.
pub fn apart(a: &str, b: &str, most: usize) -> Option<usize> {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > most { return None }
    Some(edits(&a, &b)).filter(|n| *n <= most)
}
