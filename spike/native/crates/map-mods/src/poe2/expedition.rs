//! Expedition: the remnant mods are rated, a Logbook has none (TypeScript's poe2/expedition.ts).
use super::Tip;
use woke_price::maps::poe2::Family;
use woke_price::maps::settings::Rating;

pub const LOGBOOK: &str = "Expedition Logbook";
/// What each does is `woke_price::maps::poe2::saga`'s.
pub const SAGAS: [&str; 5] = ["Medved's Saga", "Vorana's Saga", "Uhtred's Saga", "Olroth's Saga", "Aldur's Saga"];
/// All its lines: two mods can have the same first one.
pub fn key(m: &Family) -> String { m.lines.join("\n") }
pub fn upside(m: &Family) -> bool { m.kind == "S" }
pub fn tip(m: &Family, r: Rating) -> Tip {
    Tip { head: if upside(m) { "Remnant upside" } else { "Remnant downside" }.into(), text: m.lines.clone(), notes: vec![r.title().into()] }
}
