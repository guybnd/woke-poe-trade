//! Atlas strategies in "Your saved items", until that tool has a crate of its own.
use serde_json::Value;
use woke_base::text::trim;
use woke_search_rows::saved::{Keeps, Saved};
use woke_search_rows::{Action, Card, Cx, Row, Section};

const ATLAS: &str = "woke-atlas-strategies";

fn list(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
fn text<'a>(v: &'a Value, key: &str) -> &'a str { v[key].as_str().unwrap_or("") }
fn tags(v: &Value) -> Vec<String> { list(&v["tags"]).filter_map(|t| t.as_str()).map(String::from).collect() }

pub struct Strategies;
impl Keeps for Strategies {
    fn kept(&self, cx: &Cx) -> Vec<Saved> {
        let Some(w) = (cx.tool)(ATLAS) else { return vec![] };
        list(&w["strategies"]).map(|s| {
            let (folder, tags, league, notes, id) = (text(s, "folder"), tags(s), text(s, "league"), trim(text(s, "notes")), s["id"].to_string());
            let name = Some(text(s, "name")).filter(|n| !n.is_empty()).unwrap_or("Unnamed strategy");
            let mut rows = vec![Row::new("Atlas strategies").value(if folder.is_empty() { "Top level" } else { folder })];
            if !league.is_empty() { rows.push(Row::new("League").value(league)) }
            if !tags.is_empty() { rows.push(Row::new("Tags").value(tags.join(", "))) }
            let card = Card::new(format!("saved:atlas:{id}"), "", name, if folder.is_empty() { "Atlas strategy".into() } else { format!("Atlas strategy · {folder}") }, "fas fa-globe")
                .section(Section::rows(rows)).sections((!notes.is_empty()).then(|| Section::line(notes))).action(Action::open("Open in Atlas strategies", ATLAS, id));
            Saved { card, folder: folder.into(), tags }
        }).collect()
    }
}
