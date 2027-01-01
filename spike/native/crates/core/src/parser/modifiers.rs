//! Mod kinds, and mods summed into the lines the price check shows
//! (TypeScript's modifiers.ts).

use super::mods::{ParsedModifier, apply_incr};
use super::stats::ParsedStat;
use crate::data::{Stat, StatMatcher};
use crate::js;
use serde::{Serialize, Serializer};
use std::sync::Arc;

macro_rules! names {
    ($(#[$doc:meta])* $type:ident { $($name:ident = $text:literal,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $type { $($name,)* }
        impl $type {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$name => $text,)* }
            }
        }
        impl Serialize for $type {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.as_str())
            }
        }
        impl<'de> serde::Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                match &*std::borrow::Cow::<str>::deserialize(d)? {
                    $($text => Ok(Self::$name),)*
                    other => Err(serde::de::Error::custom(format!("no {} is called {other}", stringify!($type)))),
                }
            }
        }
    };
}

names! {
    /// Named as the trade site's stat ids are.
    ModifierType {
        Pseudo = "pseudo",
        Explicit = "explicit",
        Implicit = "implicit",
        Crafted = "crafted",
        Enchant = "enchant",
        Scourge = "scourge",
        Necropolis = "necropolis",
        Veiled = "veiled",
        Fractured = "fractured",
        Imbued = "imbued",
    }
}

names! {
    ModifierMechanic {
        Synthesised = "synthesised",
        Corruption = "corrupted",
        Eldritch = "eldritch",
        Foulborn = "foulborn",
        Vestigial = "vestigial",
        // By a Vaal Cultivation Orb (PoE 2), of a unique: searched as its other mods are.
        Cultivated = "cultivated",
        RareOnly = "explicit-rareonly",
        Shaper = "explicit-shaper",
        Elder = "explicit-elder",
        Crusader = "explicit-crusader",
        Hunter = "explicit-hunter",
        Redeemer = "explicit-redeemer",
        Warlord = "explicit-warlord",
        Delve = "explicit-delve",
        Unveiled = "explicit-veiled",
        Incursion = "explicit-incursion",
        Infamous = "explicit-infamous",
        Essence = "explicit-essence",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct StatRoll {
    #[serde(serialize_with = "js::ser_num")]
    pub value: f64,
    #[serde(serialize_with = "js::ser_num")]
    pub min: f64,
    #[serde(serialize_with = "js::ser_num")]
    pub max: f64,
}

impl StatRoll {
    pub fn same(x: f64) -> StatRoll {
        StatRoll { value: x, min: x, max: x }
    }
    pub(super) fn with(self, other: StatRoll, f: impl Fn(f64, f64) -> f64) -> StatRoll {
        StatRoll {
            value: f(self.value, other.value),
            min: f(self.min, other.min),
            max: f(self.max, other.max),
        }
    }
    pub(super) fn add(&mut self, other: StatRoll) {
        *self = self.with(other, |a, b| a + b);
    }
}

/// One mod's part of a summed line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StatSource {
    pub modifier: Arc<ParsedModifier>,
    pub stat: ParsedStat,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contributes: Option<StatRoll>,
}

/// A stat summed over the item's mods of one kind.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StatCalculated {
    pub stat: Arc<Stat>,
    #[serde(rename = "type")]
    pub kind: ModifierType,
    pub sources: Vec<StatSource>,
}

pub fn sum_stats_by_mod_type(mods: &[Arc<ParsedModifier>]) -> Vec<StatCalculated> {
    let mut out: Vec<StatCalculated> = Vec::new();
    for mod_a in mods {
        let kind = mod_a.info.kind;
        for stat_a in &mod_a.stats {
            // An option stat (every wording is one fixed value) is a choice, not
            // a number: each choice is its own line, never summed.
            let option = is_option_stat(&stat_a.stat);
            let same = |s: &ParsedStat| {
                s.stat.ref_ == stat_a.stat.ref_
                    && (!option || s.translation.string == stat_a.translation.string)
            };
            if out.iter().any(|merged| {
                merged.kind == kind
                    && merged.stat.ref_ == stat_a.stat.ref_
                    && (!option
                        || merged.sources.first().is_some_and(|s| {
                            s.stat.translation.string == stat_a.translation.string
                        }))
            }) {
                continue;
            }
            let sources = mods
                .iter()
                .filter(|mod_b| mod_b.info.kind == kind)
                .filter_map(|mod_b| {
                    let stat = mod_b.stats.iter().find(|s| same(s))?;
                    let raised = apply_incr(&mod_b.info, stat);
                    let roll = raised.as_ref().unwrap_or(stat).roll.as_ref();
                    Some(StatSource {
                        modifier: mod_b.clone(),
                        stat: stat.clone(),
                        contributes: roll.map(|r| StatRoll { value: r.value, min: r.min, max: r.max }),
                    })
                })
                .collect();
            out.push(StatCalculated { stat: stat_a.stat.clone(), kind, sources });
        }
    }
    out
}

pub fn is_option_stat(stat: &Stat) -> bool {
    !stat.matchers.is_empty() && stat.matchers.iter().all(|m| m.value.is_some())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TotalMode {
    Sum,
    Max,
}

pub fn stat_sources_total(sources: &[StatSource], mode: TotalMode) -> Option<StatRoll> {
    if sources.iter().all(|s| s.contributes.is_none()) {
        return None;
    }
    if let [only] = sources {
        return only.contributes;
    }
    let f = match mode {
        TotalMode::Sum => |a, b| a + b,
        TotalMode::Max => js::max,
    };
    Some(sources.iter().fold(StatRoll::default(), |sum, source| {
        // Stats that are only there or not count as 1.
        sum.with(source.contributes.unwrap_or(StatRoll::same(1.0)), f)
    }))
}

/// A wording picked for a roll, and whether it shows decimals.
#[derive(Debug, Clone, PartialEq)]
pub struct RollTranslation {
    pub string: String,
    pub negate: bool,
    pub dp: Option<bool>,
}

/// `None` only for a stat with no wordings, which the data has none of.
pub fn translate_stat_with_roll(calc: &StatCalculated, roll: Option<&StatRoll>) -> Option<RollTranslation> {
    let matchers = &calc.stat.matchers;
    let find = |f: &dyn Fn(&StatMatcher) -> bool| matchers.iter().find(|m| f(m));
    let any = || find(&|m| m.value.is_none()).or(matchers.first());
    let translation = match roll {
        None => any(),
        Some(roll) => find(&|m| m.value == Some(roll.value))
            .or_else(|| {
                let negate = js::sign(roll.min) == js::sign(roll.max) && roll.value < 0.0;
                find(&|m| m.value.is_none() && m.negates() == negate)
            })
            // Some stats have only fixed wordings: a roll none of them fits
            // shows in the first one.
            .or_else(any),
    }?;
    let dp = roll.map(|_| {
        calc.stat.dp.is_some_and(|dp| dp.is_on())
            || calc.sources.iter().any(|s| {
                s.stat.stat.ref_ == calc.stat.ref_ && s.stat.roll.as_ref().is_some_and(|r| r.dp.is_on())
            })
    });
    Some(RollTranslation { string: translation.string.clone(), negate: translation.negates(), dp })
}
