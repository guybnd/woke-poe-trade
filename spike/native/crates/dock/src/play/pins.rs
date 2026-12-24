//! Cards you asked to keep on screen while you play. Each has its own spot in
//! towns and hideouts and another everywhere else, and its own see-through
//! level. Kept in the shape today's app keeps them (pins/pins.ts).
use super::zone::Kind;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// In percent of the screen.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Spot { pub x: f64, pub y: f64 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where { Town, Field }
impl Where { pub fn of(k: Option<Kind>) -> Where { if matches!(k, Some(Kind::Town | Kind::Hideout)) { Where::Town } else { Where::Field } } }

#[derive(Clone, PartialEq, Debug, Default, Serialize)]
pub struct Spots {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub town: Option<Spot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<Spot>,
}
#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Pin { pub id: String, pub kind: &'static str, pub title: String, pub icon: String, /** 20 to 100. */ pub opacity: u32, pub spots: Spots, pub data: BTreeMap<String, String> }
impl Pin { /** The icon whose card it shows. */ pub fn shows(&self) -> &str { self.data.get("id").map_or("", |s| s) } }

pub const LEAST: u32 = 20;
const USUAL: f64 = 85.;
fn level(v: Option<f64>) -> u32 { v.unwrap_or(USUAL).round().clamp(f64::from(LEAST), 100.) as u32 }
fn number(v: &Value) -> Option<f64> { match v { Value::String(s) => s.trim().parse().ok(), v => v.as_f64() }.filter(|n: &f64| n.is_finite()) }
fn keep(s: Spot) -> Option<Spot> { (s.x.is_finite() && s.y.is_finite()).then(|| Spot { x: s.x.clamp(0., 98.), y: s.y.clamp(0., 98.) }) }
fn spot(v: &Value) -> Option<Spot> { keep(Spot { x: v["x"].as_f64()?, y: v["y"].as_f64()? }) }

pub const KEY: &str = "woke.pins";
pub const SCALE_KEY: &str = "woke.pinScale";
/// Percent, 50 to 100.
pub fn scale(raw: Option<&str>) -> f32 { raw.and_then(|r| r.trim().parse::<f32>().ok()).filter(|n| n.is_finite()).map_or(100., |n| n.round().clamp(50., 100.)) }

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Pins(pub Vec<Pin>);
impl Pins {
    /// What was stored, without what is broken or can't be pinned any more.
    pub fn read(raw: Option<&str>) -> Pins {
        let list = raw.and_then(|r| serde_json::from_str::<Value>(r).ok());
        let mut out: Vec<Pin> = vec![];
        for p in list.as_ref().and_then(Value::as_array).into_iter().flatten() {
            let Some(id) = p["id"].as_str().filter(|id| *id != "dock:death-recap" && p["kind"] == "dock") else { continue };
            // Session story's icon is the Sessions icon now.
            let moved = id == "dock:session-story";
            let text = |k: &str, or: &str| p[k].as_str().unwrap_or(or).to_string();
            let (id, title, icon, data) = if moved {
                ("dock:session-analytics", "Sessions".into(), "fas fa-chart-bar".into(), [("id".to_string(), "session-analytics".to_string())].into())
            } else {
                (id, text("title", ""), text("icon", "fas fa-thumbtack"), p["data"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect())
            };
            if out.iter().any(|o| o.id == id) { continue }
            out.push(Pin { id: id.into(), kind: "dock", title, icon, opacity: level(number(&p["opacity"])), spots: Spots { town: spot(&p["spots"]["town"]), field: spot(&p["spots"]["field"]) }, data });
        }
        Pins(out)
    }
    pub fn text(&self) -> String { json!(self.0).to_string() }
    pub fn id(icon: &str) -> String { format!("dock:{icon}") }
    pub fn has(&self, icon: &str) -> bool { let id = Pins::id(icon); self.0.iter().any(|p| p.id == id) }
    /// A new one starts where its card was, else down the left side.
    pub fn add(&mut self, icon: &str, title: &str, sign: &str, at: Option<Spot>, here: Where) {
        if self.has(icon) { return }
        let mut p = Pin { id: Pins::id(icon), kind: "dock", title: title.into(), icon: sign.into(), opacity: level(None), spots: Spots::default(), data: [("id".to_string(), icon.to_string())].into() };
        *side(&mut p.spots, here) = Some(at.and_then(keep).unwrap_or(first(self.0.len())));
        self.0.push(p);
    }
    pub fn remove(&mut self, id: &str) { self.0.retain(|p| p.id != id) }
    pub fn fade(&mut self, id: &str, to: i64) { if let Some(p) = self.0.iter_mut().find(|p| p.id == id) { p.opacity = level(Some(to as f64)) } }
    /// Only where you are: the other place keeps its spot.
    pub fn put(&mut self, id: &str, to: Spot, here: Where) {
        if let (Some(p), Some(to)) = (self.0.iter_mut().find(|p| p.id == id), keep(to)) { *side(&mut p.spots, here) = Some(to) }
    }
    pub fn spot(&self, i: usize, here: Where) -> Spot {
        let s = &self.0[i].spots;
        let (own, other) = if here == Where::Town { (s.town, s.field) } else { (s.field, s.town) };
        own.or(other).unwrap_or(first(i))
    }
}
fn first(i: usize) -> Spot { Spot { x: 2., y: (18. + i as f64 * 6.).min(80.) } }
fn side(s: &mut Spots, w: Where) -> &mut Option<Spot> { if w == Where::Town { &mut s.town } else { &mut s.field } }
