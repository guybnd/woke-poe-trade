//! The message shelf: one strip beside the row that holds every icon's lines,
//! so the icons never move. Ported from dock/shelf.ts.
use super::row::Place;

#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    /// One line per key: a new one replaces the old.
    pub key: String,
    pub text: String,
    pub at: f64,
    /// Infinity: until its icon takes it down.
    pub until: f64,
    pub ms: f64,
}
/// The one line of an icon that has only one.
pub const MAIN: &str = "main";

/// The same text keeps its place and its full time, so the bar never fills up again while the seconds fall.
pub fn put(list: &mut Vec<Message>, key: &str, text: &str, now: f64, ms: f64) {
    let old = list.iter().position(|m| m.key == key).map(|i| list.remove(i)).filter(|m| m.text == text);
    let (at, full) = old.map_or((now, ms), |o| (o.at, if o.ms.is_finite() { o.ms.max(ms) } else { ms }));
    list.push(Message { key: key.into(), text: text.into(), at, until: now + ms, ms: full });
}

pub const SHOWN: usize = 2;
/// Newest first; how many more fold away.
pub fn lines<T: Clone>(owners: &[(T, &[Message])], now: f64, open: bool) -> (Vec<(T, Message)>, usize) {
    let mut all: Vec<(T, Message)> = owners.iter().flat_map(|(o, l)| l.iter().filter(|m| m.until > now).map(|m| (o.clone(), m.clone()))).collect();
    // Put up together (offers read back at a start), the last one is the newest.
    all.reverse();
    all.sort_by(|a, b| b.1.at.total_cmp(&a.1.at));
    let more = if open { 0 } else { all.len().saturating_sub(SHOWN) };
    all.truncate(all.len() - more);
    (all, more)
}

/// "28s", or "4:59" past a minute; nothing past an hour.
pub fn countdown(m: &Message, now: f64) -> Option<String> {
    if !m.until.is_finite() { return None }
    let s = ((m.until - now) / 1000.).ceil().max(0.) as u64;
    match s { 0..60 => Some(format!("{s}s")), 60..3600 => Some(format!("{}:{:02}", s / 60, s % 60)), _ => None }
}
/// A closed line stays down when it's put up again as it was; a tool's one main line comes back.
pub fn stays_closed(closed: &[(String, String)], key: &str, text: &str) -> bool { key != MAIN && closed.iter().any(|c| c.0 == key && c.1 == text) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side { Below, Above, Right, Left }
pub fn side(p: Place) -> Side {
    if p.vertical { if p.x > 60. { Side::Left } else { Side::Right } } else if p.y > 50. { Side::Above } else { Side::Below }
}
/// A row far right lines up with the shelf's right end, so it stays on screen.
pub fn align_end(p: Place) -> bool { !p.vertical && p.x > 55. }
