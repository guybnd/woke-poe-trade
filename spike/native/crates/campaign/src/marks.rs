//! What a player chose to keep on screen beside the guide's icon while levelling.
use crate::acts::{Band, Pill};
use crate::runs::{Rules, Run};
use crate::words::{clock, delta, gap};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pin { Run, Act, Delta, Boss, Zone, Level, Step, Hint }
/// In the order they show: its saved name, and what Settings calls it.
pub const PINS: [(Pin, &str, &str); 8] = [
    (Pin::Run, "run", "Run time"),
    (Pin::Act, "act", "Act time"),
    (Pin::Delta, "delta", "Ahead or behind your best"),
    (Pin::Boss, "boss", "Time to next boss, against your best"),
    (Pin::Zone, "zone", "Time in this zone"),
    (Pin::Level, "level", "Level and XP penalty"),
    (Pin::Step, "step", "Current step"),
    (Pin::Hint, "hint", "Area hint for the current step (\"Go ↗\")"),
];
impl Pin {
    pub fn of(id: &str) -> Option<Pin> { PINS.iter().find(|p| p.1 == id).map(|p| p.0) }
    /// It's a time: the clock has to go on for it.
    pub fn ticks(self) -> bool { matches!(self, Pin::Run | Pin::Act | Pin::Delta | Pin::Boss | Pin::Zone) }
    /// The widest it gets in normal play, so a time that ticks doesn't move the icons after it.
    fn room(self) -> f32 { match self { Pin::Run => 7., Pin::Act => 11., Pin::Delta | Pin::Level => 8., Pin::Zone => 9., _ => 0. } }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone { Plain, Up, Down, Dim }
#[derive(Clone, PartialEq, Debug)]
pub struct Readout { pub pin: Pin, pub text: String, pub tone: Tone, pub room: f32 }

/// The run as shown, with what goes beside it.
pub struct Racing<'a> { pub rules: Rules, pub run: &'a Run, pub cmp: Option<&'a Run>, /** Times of bosses are kept. */ pub bosses: bool, pub act: Option<i64>, pub delta: Option<i64>, /** Its difference still has time in that was to be left out. */ pub rough: bool }

/// The next boss of the act, and how long your best run still had until it: negative past that time.
fn next_boss(r: &Racing, now: i64) -> Option<(&'static str, Option<i64>)> {
    let b = r.rules.bosses().iter().find(|b| b.act == r.run.act && r.run.mark(b.id).is_none())?;
    Some((b.label, r.cmp.and_then(|c| c.mark(b.id)).map(|m| m.total_ms - r.run.elapsed(now))))
}

pub fn readouts(pins: &[Pin], racing: Option<&Racing>, level: Option<i64>, pill: Option<&Pill>, now: i64) -> Vec<Readout> {
    let racing = racing.filter(|r| !r.run.finished);
    let about = if racing.is_some_and(|r| r.rough) { "~" } else { "" };
    PINS.iter().map(|p| p.0).filter(|p| pins.contains(p)).filter_map(|pin| {
        let (text, tone) = match pin {
            Pin::Run => (clock(racing?.run.elapsed(now)), Tone::Plain),
            Pin::Act => (format!("act {}", clock(racing?.act?)), Tone::Dim),
            Pin::Delta => { let d = racing?.delta?; (format!("{about}{}", delta(d)), if d <= 0 { Tone::Up } else { Tone::Down }) }
            Pin::Boss => match next_boss(racing.filter(|r| r.bosses)?, now)? {
                (name, None) => (name.into(), Tone::Dim),
                (name, Some(left)) if left >= 0 => (format!("{name} {about}{}", clock(left)), Tone::Dim),
                (name, Some(left)) => (format!("{name} {about}+{}", clock(-left)), Tone::Down),
            },
            Pin::Zone => { let r = racing?.run; (format!("zone {}", clock(r.elapsed(now) - r.zone_since_ms)), Tone::Dim) }
            Pin::Level => (format!("Lv {}{}", level?, pill.map(|p| format!(" {}", gap(p.diff))).unwrap_or_default()), if pill.is_some_and(|p| p.band == Band::Penalty) { Tone::Down } else { Tone::Plain }),
            // They go in the shelf under the icons.
            Pin::Step | Pin::Hint => return None,
        };
        Some(Readout { pin, text, tone, room: pin.room() })
    }).collect()
}
