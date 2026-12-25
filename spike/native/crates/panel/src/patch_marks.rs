//! Game patches on a price chart: which fall in its time (today's
//! shared/patch-marks.ts). Their words are placed by woke_ui's chart.
use serde::Deserialize;
use woke_net::js::date_parse;

#[derive(Deserialize)]
struct Patch { v: String, at: String, #[serde(default)] title: Option<String> }
/// `league/patches.json`.
#[derive(Deserialize)]
pub(crate) struct Patches { #[serde(default)] poe1: Vec<Patch>, #[serde(default)] poe2: Vec<Patch> }

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mark { pub at: f64, pub label: String, pub title: String }

impl Patches {
    /// Inside the range, first to last. One on the axis itself says nothing.
    pub fn within(&self, poe2: bool, from: f64, to: f64) -> Vec<Mark> {
        let list = if poe2 { &self.poe2 } else { &self.poe1 };
        let mut out: Vec<Mark> = list.iter().filter_map(|p| {
            let at = date_parse(&p.at).filter(|at| *at > from && *at <= to)?;
            Some(Mark { at, label: p.v.clone(), title: p.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| format!("{} Patch Notes", p.v)) })
        }).collect();
        out.sort_by(|a, b| a.at.total_cmp(&b.at));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_patches_inside_the_range() {
        let p: Patches = serde_json::from_str(r#"{"about":"x","poe1":[{"v":"3.30.0b","at":"2026-12-02T00:00:00Z"},{"v":"3.30.0","at":"2026-12-01T00:00:00Z","title":"3.30.0 Notes"}]}"#).unwrap();
        let at = |s: &str| date_parse(s).unwrap();
        let all = p.within(false, at("2026-11-30T00:00:00Z"), at("2026-12-03T00:00:00Z"));
        assert_eq!(all.iter().map(|m| (m.label.as_str(), m.title.as_str())).collect::<Vec<_>>(), [("3.30.0", "3.30.0 Notes"), ("3.30.0b", "3.30.0b Patch Notes")]);
        assert_eq!(p.within(false, at("2026-12-01T00:00:00Z"), at("2026-12-03T00:00:00Z")).len(), 1);
        assert!(p.within(true, 0., f64::MAX).is_empty());
    }
}
