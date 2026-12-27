//! Which mechanic is where you are, by the game's log: the place's own, or the
//! one whose character spoke here. Characters speak once, so what they told is
//! kept for coming back through a portal.
use crate::table::Table;
use woke_feature::zone::Said;

/// What spoke in one instance.
#[derive(Clone, Debug, Default, PartialEq)]
struct Heard { mechanic: Option<String>, vendor: Option<String> }
/// Towns and hideouts all have this seed, so it names no one place.
const SHARED: &str = "1";
const KEPT: usize = 16;

#[derive(Clone, Debug, Default)]
pub struct Zone {
    pub mechanic: Option<String>,
    /// The Expedition vendor who spoke here.
    pub vendor: Option<String>,
    /// By area and seed, the last one in last.
    been: Vec<(String, Heard)>,
    /// The place you're in is the last of `been`.
    known: bool,
    /// The area's own id says which mechanic it is. Its name may speak of another: PoE 2's castle
    /// "Menacing Ritual Site" is the league's, no Ritual.
    sure: bool,
}
/// Who says a line: `] Name: `. Players in chat have a sign before their name, `#Name`.
pub fn speaker(line: &str) -> Option<&str> {
    let mut rest = line;
    while let Some(at) = rest.find("] ") {
        rest = &rest[at + 2..];
        let end = rest.find([':', ']']).unwrap_or(rest.len());
        let name = &rest[..end];
        // The first letter may be anything but a chat's sign.
        if name.chars().next().is_some_and(|c| !"#$&%@".contains(c)) && rest[end..].starts_with(": ") { return Some(name) }
    }
    None
}
impl Zone {
    /// You're nowhere: the game is shut, or just started. What was told in a place counts again on coming back to it.
    pub fn away(&mut self) { *self = Zone { been: std::mem::take(&mut self.been), ..Zone::default() } }
    fn here(&mut self) -> Option<&mut Heard> { if self.known { self.been.last_mut().map(|b| &mut b.1) } else { None } }
    /// Hears a line of the log. The mechanic it speaks for, when it does.
    pub fn hear(&mut self, t: &Table, line: &str, said: Option<&Said>) -> Option<&str> {
        let who = speaker(line);
        if let Some(v) = who.and_then(|w| t.vendors.get(w)) {
            self.vendor = Some(v.clone());
            if let Some(h) = self.here() { h.vendor = Some(v.clone()) }
        }
        if let Some(m) = who.and_then(|w| t.speakers.get(w)) {
            self.mechanic = Some(m.clone());
            if let Some(h) = self.here() { h.mechanic = Some(m.clone()) }
            return self.mechanic.as_deref();
        }
        match said? {
            Said::Area { id, seed, .. } => {
                self.known = !seed.is_empty() && seed != SHARED;
                let mut here = Heard::default();
                if self.known {
                    let key = format!("{id}:{seed}");
                    if let Some(i) = self.been.iter().position(|b| b.0 == key) { here = self.been.remove(i).1 }
                    self.been.push((key, here.clone()));
                    if self.been.len() > KEPT { self.been.remove(0); }
                }
                self.vendor = here.vendor;
                let own = t.at(id);
                self.sure = own.is_some();
                self.mechanic = own.map(|m| m.id.clone()).or(here.mechanic);
                self.mechanic.as_deref()
            }
            Said::Zone(name) if !self.sure => {
                let m = t.at(name)?;
                self.mechanic = Some(m.id.clone());
                self.mechanic.as_deref()
            }
            _ => None,
        }
    }
}
