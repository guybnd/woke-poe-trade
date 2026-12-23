//! Shapes of the constant tables in tables_gen.rs.

use crate::Str;
use crate::doc::Cond;

pub struct SCond {
    pub key: Str,
    pub op: Str,
    pub count: Option<i64>,
    pub values: &'static [Str],
}
impl SCond {
    pub fn cond(&self) -> Cond {
        Cond { key: self.key.clone(), op: self.op.clone(), count: self.count, values: self.values.to_vec(), bare: None, assume_met: false }
    }
}
pub fn conds(list: &[SCond]) -> Vec<Cond> {
    list.iter().map(SCond::cond).collect()
}

pub struct CatLook {
    pub text: [f64; 3],
    pub color: Str,
    pub shape: Str,
}

pub struct MapBand {
    pub from: i64,
    pub text: &'static [f64],
    pub border: &'static [f64],
    pub background: &'static [f64],
}

/// A row the filter knows by its conditions, not by a base's name alone.
#[derive(Clone, Copy)]
pub struct SetRow {
    pub cat: &'static Str,
    pub name: &'static Str,
    pub cls: &'static Str,
    pub bts: &'static [Str],
    pub guess: f64,
    pub fixed: Option<i64>,
    pub floor: Option<i64>,
    pub off_from: Option<i64>,
    pub off: bool,
    pub tip: Option<&'static Str>,
    pub ninja: Option<(&'static [Str], bool)>,
    pub conds: &'static [SCond],
}

pub struct SpecialMap {
    pub cat: Str,
    pub name: Str,
    pub bts: &'static [Str],
    pub ninja: Option<&'static [Str]>,
    pub unique_maps: bool,
    pub guess: Option<f64>,
    pub conds: &'static [SCond],
}
pub struct MapKind {
    pub cat: Str,
    pub prefix: Str,
    pub ninja: Str,
    pub cond: Str,
}
pub struct ChaseLook {
    pub id: Str,
    pub text: [f64; 3],
    pub edge: [f64; 3],
    pub bg: [f64; 3],
    pub color: Str,
}

pub fn get<'a, T>(map: &'a [(Str, T)], key: &str) -> Option<&'a T> {
    map.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

pub struct ClusterRow {
    pub size: Str,
    pub name: Str,
    pub bts: &'static [Str],
    pub guess: f64,
    pub passives: (f64, f64),
    pub ilvl: (f64, f64),
    pub conds: &'static [SCond],
}
