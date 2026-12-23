//! The look strip: every label's size, background and colour strength at once (look.ts).

use crate::doc::{Action, Block, Doc, Visibility};
use crate::own_rules::added;
use crate::style::num;
use crate::{Str, act, js, l};
use serde::Serialize;
use serde_json::Value;

pub const TYPE: Str = l!("woke->look");
const FONT: f64 = 32.0;
const BACKGROUND_ALPHA: f64 = 240.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LabelLook {
    pub on: bool,
    #[serde(serialize_with = "num")]
    pub size: f64,
    #[serde(serialize_with = "num")]
    pub background: f64,
    #[serde(serialize_with = "num")]
    pub colour: f64,
}
impl LabelLook {
    pub fn read(v: &Value) -> LabelLook {
        let n = |k: &str, lo: f64, hi: f64| v[k].as_f64().map_or(100.0, |n| js::round(n.clamp(lo, hi)));
        LabelLook { on: v["on"] == true, size: n("size", 50.0, 150.0), background: n("background", 0.0, 100.0), colour: n("colour", 0.0, 150.0) }
    }
    pub fn changes(&self) -> bool {
        self.on && (self.size != 100.0 || self.background != 100.0 || self.colour != 100.0)
    }
}
pub fn font(size: f64, percent: f64) -> f64 {
    let out = js::round(size * percent / 100.0);
    size.min(18.0).max(out.min(45.0))
}
fn channel(n: f64) -> f64 {
    js::round(n).clamp(0.0, 255.0)
}
fn strength(c: [f64; 3], percent: f64) -> [f64; 3] {
    let k = percent / 100.0;
    let grey = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    c.map(|x| channel(grey + (x - grey) * k))
}
fn action(a: &Action, k: &LabelLook) -> Option<Action> {
    if a.key == "SetFontSize" {
        let n = a.args.first().map_or(f64::NAN, |v| js::number(v));
        return (n.is_finite() && k.size != 100.0).then(|| act!("SetFontSize", font(n, k.size)));
    }
    let back = a.key == "SetBackgroundColor";
    if !back && a.key != "SetTextColor" && a.key != "SetBorderColor" {
        return None;
    }
    if k.colour == 100.0 && (!back || k.background == 100.0) {
        return None;
    }
    let ch: Vec<f64> = a.args.iter().take(4).map(|x| js::number(x)).collect();
    if ch.len() < 3 || ch[..3].iter().any(|n| !n.is_finite()) {
        return None;
    }
    let mut c = [ch[0], ch[1], ch[2]];
    if k.colour != 100.0 {
        c = strength(c, k.colour);
    }
    let alpha = ch.get(3).copied().filter(|n| n.is_finite()).unwrap_or(255.0);
    let out = if back && k.background != 100.0 { channel(alpha * k.background / 100.0) } else { alpha };
    let mut args: Vec<Str> = c.iter().map(|n| js::num(*n)).collect();
    if a.args.len() >= 4 || out != alpha {
        args.push(js::num(out));
    }
    Some(Action { key: a.key.clone(), args })
}

/// A label's own actions as the strip draws them, for its samples. `floor`:
/// the smallest text it may get.
pub fn drawn(actions: &[Action], k: &LabelLook, floor: Option<f64>) -> Vec<Action> {
    let k = LabelLook { on: true, ..*k };
    if !k.changes() {
        return actions.to_vec();
    }
    let mut out: Vec<Action> = actions.iter().map(|a| action(a, &k).unwrap_or_else(|| a.clone())).collect();
    if let Some(floor) = floor.filter(|_| k.size < 100.0) {
        for a in out.iter_mut().filter(|a| a.key == "SetFontSize" && js::number(a.args.first().map_or("", |v| v)) < floor) {
            a.args = vec![js::num(floor)];
        }
    }
    out
}
/// `floor`: the smallest text a rule may get.
pub fn apply(doc: &mut Doc, k: &LabelLook, floor: impl Fn(&Block) -> Option<f64>) -> usize {
    if !k.changes() {
        return 0;
    }
    let mut changed = 0;
    for b in doc.blocks_mut() {
        if b.disabled || b.kind == TYPE {
            continue;
        }
        let mut next: Vec<Action> = b.actions.iter().map(|a| action(a, k).unwrap_or_else(|| a.clone())).collect();
        if let Some(floor) = if k.size < 100.0 { floor(b) } else { None } {
            for a in &mut next {
                if a.key == "SetFontSize" && js::number(a.args.first().map_or("", |v| v)) < floor {
                    a.args = vec![js::num(floor)];
                }
            }
        }
        if next == b.actions {
            continue;
        }
        if !b.dirty {
            b.look_only = true;
        }
        b.unlooked = Some(std::mem::replace(&mut b.actions, next));
        b.dirty = true;
        changed += 1;
    }
    let mut own = Vec::new();
    let size = font(FONT, k.size);
    if size != FONT {
        own.push(act!("SetFontSize", size));
    }
    if k.background != 100.0 {
        own.push(act!("SetBackgroundColor", "0", "0", "0", channel(BACKGROUND_ALPHA * k.background / 100.0)));
    }
    if !own.is_empty() {
        let mut top = added(TYPE, l!("defaults"), "the look strip's size and background for labels that set none", Vec::new(), Visibility::Show, l!("Look"));
        top.actions = own;
        top.goes_on = true;
        let at = doc.first().unwrap_or(doc.chunks.len());
        doc.splice(at, vec![top]);
        changed += 1;
    }
    changed
}
