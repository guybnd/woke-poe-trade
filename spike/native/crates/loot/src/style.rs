//! How a rule looks (edits.ts StylePatch): read from its actions, laid over them.

use crate::doc::{Action, Block};
use crate::{Str, js, l};
use serde::ser::SerializeSeq;
use serde::{Serialize, Serializer};
use serde_json::Value;

/// Red, green, blue and, when given, how solid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colour {
    v: [f64; 4],
    n: u8,
}
impl Colour {
    pub const fn new(c: [f64; 3], a: f64) -> Colour {
        Colour { v: [c[0], c[1], c[2], a], n: 4 }
    }
    pub fn of(v: &[f64]) -> Colour {
        let mut c = Colour { v: [0.0; 4], n: v.len().min(4) as u8 };
        c.v[..c.n as usize].copy_from_slice(&v[..c.n as usize]);
        c
    }
    pub fn rgb(&self) -> [f64; 3] {
        [self.v[0], self.v[1], self.v[2]]
    }
    pub fn values(&self) -> &[f64] {
        &self.v[..self.n as usize]
    }
    fn read(v: &Value) -> Option<Colour> {
        let list = v.as_array().filter(|l| (3..=4).contains(&l.len()))?;
        Some(Colour::of(&list.iter().map(Value::as_f64).collect::<Option<Vec<_>>>()?))
    }
}
impl Serialize for Colour {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut q = s.serialize_seq(Some(self.n as usize))?;
        for v in self.values() {
            q.serialize_element(&Num(*v))?;
        }
        q.end()
    }
}
/// A number as JavaScript writes it to JSON: whole ones without a dot.
pub struct Num(pub f64);
impl Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.0 == self.0.trunc() && self.0.abs() < 1e15 { s.serialize_i64(self.0 as i64) } else { s.serialize_f64(self.0) }
    }
}
pub fn num<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    Num(*v).serialize(s)
}
pub fn some_num<S: Serializer>(v: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    v.map(Num).serialize(s)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sound {
    pub id: Str,
    #[serde(serialize_with = "num")]
    pub volume: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Effect {
    pub color: Str,
    pub temp: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Icon {
    #[serde(serialize_with = "num")]
    pub size: f64,
    pub color: Str,
    pub shape: Str,
}

/// Only the set parts change a rule; `Some(None)` takes the part away.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Patch {
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "some_num")]
    pub font_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Colour>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border: Option<Option<Colour>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Colour>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound: Option<Option<Sound>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<Option<Effect>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Option<Icon>>,
}

fn word(v: &Value) -> Option<Str> {
    match v {
        Value::String(s) => Some(Str::from(s.as_str())),
        Value::Number(n) => Some(js::num(n.as_f64()?)),
        _ => None,
    }
}
fn number(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().map(js::number))
}

impl Patch {
    /// None when the saved value isn't a look (isPatch).
    pub fn read(v: &Value) -> Option<Patch> {
        let v = v.as_object()?;
        // None: not there. Some(None): null.
        let part = |k: &str| v.get(k).map(|x| (!x.is_null()).then_some(x));
        let mut p = Patch::default();
        if let Some(x) = part("fontSize") {
            p.font_size = Some(x?.as_f64()?);
        }
        if let Some(x) = part("text") {
            p.text = Some(Colour::read(x?)?);
        }
        if let Some(x) = part("background") {
            p.background = Some(Colour::read(x?)?);
        }
        if let Some(x) = part("border") {
            p.border = Some(x.map(|x| Colour::read(x).ok_or(())).transpose().ok()?);
        }
        if let Some(x) = part("sound") {
            p.sound = Some(match x {
                Some(x) => Some(Sound { id: word(&x["id"])?, volume: number(&x["volume"])? }),
                None => None,
            });
        }
        if let Some(x) = part("effect") {
            p.effect = Some(match x {
                Some(x) => Some(Effect { color: word(&x["color"])?, temp: x["temp"].as_bool().unwrap_or(false) }),
                None => None,
            });
        }
        if let Some(x) = part("icon") {
            p.icon = Some(match x {
                Some(x) => Some(Icon { size: number(&x["size"])?, color: word(&x["color"])?, shape: word(&x["shape"])? }),
                None => None,
            });
        }
        Some(p)
    }
    pub fn is_empty(&self) -> bool {
        *self == Patch::default()
    }
    /// `{ ...self, ...top }`.
    pub fn under(self, top: &Patch) -> Patch {
        Patch {
            font_size: top.font_size.or(self.font_size),
            text: top.text.or(self.text),
            border: top.border.or(self.border),
            background: top.background.or(self.background),
            sound: top.sound.clone().or(self.sound),
            effect: top.effect.clone().or(self.effect),
            icon: top.icon.clone().or(self.icon),
        }
    }
}

fn colour(args: &[Str]) -> Colour {
    let n = |i: usize| args.get(i).map_or(f64::NAN, |a| js::number(a));
    let channel = |i| Some(n(i)).filter(|v| v.is_finite()).unwrap_or(0.0);
    Colour::new([channel(0), channel(1), channel(2)], Some(n(3)).filter(|v| v.is_finite()).unwrap_or(255.0))
}
fn arg(a: &Action, i: usize) -> Str {
    a.args.get(i).cloned().unwrap_or_default()
}

pub fn read(actions: &[Action]) -> Patch {
    let mut p = Patch::default();
    for a in actions {
        match a.key.as_str() {
            "SetFontSize" => {
                let n = a.args.first().map_or(f64::NAN, |v| js::number(v));
                if n.is_finite() {
                    p.font_size = Some(n);
                }
            }
            "SetTextColor" => p.text = Some(colour(&a.args)),
            "SetBorderColor" => p.border = Some(Some(colour(&a.args))),
            "SetBackgroundColor" => p.background = Some(colour(&a.args)),
            "PlayAlertSound" | "PlayAlertSoundPositional" | "CustomAlertSound" | "CustomAlertSoundOptional" => {
                let volume = a.args.get(1).map_or(if a.key.starts_with("Custom") { 100.0 } else { 50.0 }, |v| js::number(v));
                p.sound = Some(Some(Sound { id: arg(a, 0), volume }));
            }
            "PlayEffect" => p.effect = Some(Some(Effect { color: arg(a, 0), temp: a.args.get(1).is_some_and(|x| x == "Temp") })),
            "MinimapIcon" => {
                let size = a.args.first().map_or(f64::NAN, |v| js::number(v));
                p.icon = Some((!(size < 0.0)).then(|| Icon { size, color: arg(a, 1), shape: arg(a, 2) }));
            }
            _ => {}
        }
    }
    p
}

pub const SOUND_KEYS: [&str; 4] = ["PlayAlertSound", "PlayAlertSoundPositional", "CustomAlertSound", "CustomAlertSoundOptional"];

/// Puts an action where one of `keys` was, else last; None takes them away.
fn set(actions: &mut Vec<Action>, keys: &[&str], next: Option<Action>) {
    let was = actions.iter().position(|a| keys.contains(&a.key.as_str()));
    actions.retain(|a| !keys.contains(&a.key.as_str()));
    if let Some(next) = next {
        actions.insert(was.unwrap_or(usize::MAX).min(actions.len()), next);
    }
}
fn rgba(key: Str, c: &Colour) -> Action {
    Action::new(key, c.values().iter().map(|n| js::round(*n)))
}
/// The part of a look an action is.
pub fn slot(key: &str) -> &str {
    if SOUND_KEYS.contains(&key) { "sound" } else { key }
}

pub fn apply(b: &mut Block, p: &Patch) {
    let a = &mut b.actions;
    if let Some(n) = p.font_size {
        set(a, &["SetFontSize"], Some(Action::new(l!("SetFontSize"), [n])));
    }
    if let Some(c) = &p.text {
        set(a, &["SetTextColor"], Some(rgba(l!("SetTextColor"), c)));
    }
    if let Some(c) = &p.border {
        set(a, &["SetBorderColor"], c.as_ref().map(|c| rgba(l!("SetBorderColor"), c)));
    }
    if let Some(c) = &p.background {
        set(a, &["SetBackgroundColor"], Some(rgba(l!("SetBackgroundColor"), c)));
    }
    if let Some(s) = &p.sound {
        let next = s.as_ref().map(|s| {
            let id = s.id.to_ascii_lowercase();
            let custom = [".mp3", ".wav", ".ogg"].iter().any(|e| id.ends_with(e));
            Action { key: if custom { l!("CustomAlertSoundOptional") } else { l!("PlayAlertSound") }, args: vec![s.id.clone(), js::num(s.volume)] }
        });
        set(a, &SOUND_KEYS, next);
    }
    if let Some(e) = &p.effect {
        let next = e.as_ref().map(|e| {
            let mut args = vec![e.color.clone()];
            if e.temp {
                args.push(l!("Temp"));
            }
            Action { key: l!("PlayEffect"), args }
        });
        set(a, &["PlayEffect"], next);
    }
    if let Some(i) = &p.icon {
        set(a, &["MinimapIcon"], i.as_ref().map(|i| Action { key: l!("MinimapIcon"), args: vec![js::num(i.size), i.color.clone(), i.shape.clone()] }));
    }
    b.dirty = true;
    if let Some(m) = &mut b.muted {
        for (gone, slot_) in [(p.sound == Some(None), "sound"), (p.effect == Some(None), "PlayEffect"), (p.icon == Some(None), "MinimapIcon")] {
            if gone {
                m.removed.retain(|a| slot(&a.key) != slot_);
            }
        }
    }
}
