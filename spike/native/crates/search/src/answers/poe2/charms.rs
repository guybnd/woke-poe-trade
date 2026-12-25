//! "charms" and "flasks": each with what it does and its level, then the unique ones.
use super::*;
use crate::answers::uniques::Uniques;
use crate::text::plain;
use woke_net::js::num;
use woke_search_rows::{Cell, Table, TableRow};

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let charms = match &*plain(typed) { "charm" | "charms" | "all charms" => true, "flask" | "flasks" | "all flasks" => false, _ => return vec![] };
    let (texts, cx) = (Texts::of(w), &ask.cx);
    let mut mine: Vec<&(String, Flask)> = texts.flasks.iter().filter(|f| (f.1.kind == "charm") == charms).collect();
    if mine.is_empty() { return vec![] }
    mine.sort_by(|a, b| a.1.level.unwrap_or(0.).total_cmp(&b.1.level.unwrap_or(0.)).then_with(|| locale_cmp(&a.0, &b.0)));
    let rows = mine.iter().map(|(name, f)| {
        let level: Cell = f.level.map_or(String::new(), num).into();
        TableRow::new(if charms {
            let when = f.lines.join("; ");
            vec![Cell::item(name), when.strip_prefix("Used when ").unwrap_or(&when).into(), f.buff.join("; ").into(), level]
        } else {
            let gives = f.recovers.filter(|r| *r != 0.).map(|r| format!("Recovers {} {} over {}s", num(r), if f.kind == "mana" { "Mana" } else { "Life" }, f.seconds.map_or("?".into(), num)));
            vec![Cell::item(name), gives.into_iter().chain(f.lines.iter().filter(|l| !l.is_empty()).cloned()).collect::<Vec<_>>().join("; ").into(), level]
        })
    }).collect();
    let uniques = Uniques::of(w);
    let mut named: Vec<_> = uniques.0.iter().filter(|u| u.category == if charms { "Charm" } else { "Flask" }).collect();
    named.sort_by(|a, b| dearest(cx, &a.name, &b.name));
    let (id, label, head, sub): (_, _, &[&str], _) = if charms { ("poe2:charms", "Charms", &["Charm", "Used when", "Does", "Level"], " · what sets each off") } else { ("poe2:flasks", "Flasks", &["Flask", "Does", "Level"], "") };
    let mut c = Card::new(id, "Items", label, format!("{}{sub}", mine.len()), "fas fa-flask").section(Section::table(Table::new(head, rows)));
    if !named.is_empty() { c = c.section(Section::rows(named.iter().map(|u| Row::new(&u.name).item(&u.name).chaos(cx.price(&u.name)).note(&u.base)).collect()).label(format!("Unique {}", label.to_lowercase()))) }
    vec![c]
}
