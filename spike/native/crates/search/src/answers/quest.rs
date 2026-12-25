//! Quest items by name: what each does, where it comes from, its quest and act.
use super::*;
use crate::text::{letters_of, rank};
use woke_price::odd::{QuestItem, quest_items, quest_sections};
use woke_search_rows::{OwnTip, Row, Tip};

struct Items(Vec<QuestItem>);
/// "quest" in front lists only them.
pub fn look_up(w: &World, typed: &str, _: &Ask) -> Vec<Card> {
    let q = typed.trim();
    let name = re!(r"(?i)^quest(\s+items?)?\b\s*").replace(q, "");
    let most = if name == q { 4 } else { 12 };
    if letters_of(&name) < 3 { return vec![] }
    let all = w.kept(|w| Items(quest_items(&w.text(if w.poe2 { "poe2/quest-items.json" } else { "quest-items.json" })).unwrap_or_default()));
    let mut hits: Vec<(u8, &QuestItem)> = all.0.iter().filter_map(|i| Some((rank(&i.name, &name)?, i))).collect();
    hits.sort_by_key(|h| (h.0, h.1.name.encode_utf16().count()));
    hits.into_iter().take(most).map(|h| card(h.1)).collect()
}
fn card(q: &QuestItem) -> Card {
    let mut acts: Vec<&str> = vec![];
    for a in q.ways.iter().filter_map(|w| w.act.as_deref()).filter(|a| !a.is_empty()) { if !acts.contains(&a) { acts.push(a) } }
    let sub = match &acts[..] {
        [] => q.does.clone().unwrap_or("Quest item".into()),
        [a, .., z] if acts.len() > 2 => format!("{a} to {z} · {} sources", q.ways.len()),
        acts => acts.join(", "),
    };
    let flavour = q.flavour.iter().filter(|f| !f.is_empty()).map(|f| f.split('\n').map(String::from).collect()).collect();
    let tip = Tip { own: Some(OwnTip { quest: true, art: q.art.clone(), sections: flavour, base: None }), ..Tip::of(&q.name) };
    Card::new(format!("quest-item:{}", q.name), "Quest items", &q.name, sub, q.art.as_deref().unwrap_or("fas fa-scroll")).tip(tip.clone()).section(Section::tip(tip))
        .sections(quest_sections(q).into_iter().map(|s| Section { label: s.label.map(String::from), rows: s.rows.into_iter().map(|(l, v)| Row::new(l).value(v)).collect(), text: s.text, ..Section::default() }))
        .action(Action::copy("Copy name", &q.name))
}
