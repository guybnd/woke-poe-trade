//! The one "per hour", and which time it counts. Ported from
//! shared/per-hour.ts and shared/rate-time.ts.
use serde_json::Value;

pub const HOUR: f64 = 3_600_000.;
/// Less time than this gives no rate. Net worth's windows and runs.
pub const MIN_RUN: f64 = 10. * 60_000.;
/// A session's tiles.
pub const MIN_NIGHT: f64 = 15. * 60_000.;
/// One stash read.
pub const MIN_READ: f64 = 5. * 60_000.;
/// Farming's sessions: more than a minute.
pub const MIN_FARMING: f64 = 60_001.;

pub fn per_hour(amount: f64, ms: f64, least: f64) -> Option<f64> { (ms >= least).then(|| amount / (ms / HOUR)) }

/// Settings, Game & league, Per hour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RateTime {
    /// Maps and other areas only.
    #[default]
    Play,
    /// Hideout and town too.
    Hub,
    /// Every minute, AFK and the game closed too.
    All,
}
impl RateTime {
    /// From the settings. Unset, Net worth's old box carries over.
    pub fn of(settings: &Value) -> RateTime {
        match settings["woke"]["rateTime"].as_str() {
            Some("play") => RateTime::Play,
            Some("hub") => RateTime::Hub,
            Some("all") => RateTime::All,
            _ => {
                let worth = settings["widgets"].as_array().and_then(|w| w.iter().find(|w| w["wmType"] == "woke-net-worth"));
                if worth.is_some_and(|w| w["rateWithHub"] == true) { RateTime::Hub } else { RateTime::Play }
            }
        }
    }
    /// As the settings have it.
    pub fn id(self) -> &'static str { match self { RateTime::Play => "play", RateTime::Hub => "hub", RateTime::All => "all" } }
    pub fn left_out(self) -> &'static str {
        match self { RateTime::Play => "hideout, town, AFK and game closed left out", RateTime::Hub => "AFK and game closed left out", RateTime::All => "all time counted" }
    }
}
