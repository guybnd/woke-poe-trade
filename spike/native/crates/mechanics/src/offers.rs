//! What League mechanics answers in the Ctrl + Space search: what a Syndicate
//! member gives (PoE 1) and what a mechanic drops (PoE 2), as the tool prices it.
use crate::betrayal::{divisions, slot_key, worth};
use crate::rows::prices;
use crate::table::{Mechanic, table};
use regex::Regex;
use std::sync::{Arc, LazyLock};
use woke_search_rows::text::{letters_of, plain, rank, starts};
use woke_search_rows::{Action, Card, Cx, Offers, Row, Section};

const TOOL: &str = "woke-mechanics";
/// Both, for the app's list.
pub fn all() -> Vec<Arc<dyn Offers>> { vec![Arc::new(Betrayal), Arc::new(Drops)] }

struct Betrayal;
/// Words in many members' rewards: they would list everyone.
static COMMON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(scarabs?|embers?|crafting|bench|trapped|chest|uniques?|items?)\b").unwrap());
static FROM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(Crafting bench|Trapped chest): (unique )?").unwrap());
type Member = (String, [String; 4]);
impl Offers for Betrayal {
    fn id(&self) -> &'static str { "betrayal" }
    fn order(&self, _: bool) -> i32 { 260 }
    /// By name, or by a reward: "veiled".
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        let q = typed.trim();
        if cx.poe2 || q.chars().count() < 3 { return vec![] }
        // The slots the player wrote over.
        let own = (cx.tool)(TOOL).map(|t| t["betrayalOverrides"].clone()).unwrap_or_default();
        let reward = |m: &Member, i: usize| own[slot_key(&m.0, i)].as_str().map(str::trim).filter(|o| !o.is_empty()).unwrap_or(&m.1[i]).to_string();
        let by_reward = q.chars().count() >= 4 && !COMMON.is_match(q);
        let gives = |m: &Member| (0..4).any(|i| rank(&FROM.replace(&reward(m, i), ""), q) == Some(0));
        let (named, rest): (Vec<_>, Vec<_>) = table(false).members.iter().partition(|m| starts(&m.0, q));
        let hits: Vec<&Member> = named.into_iter().chain(rest.into_iter().filter(|m| by_reward && gives(m))).take(4).collect();
        if hits.is_empty() { return vec![] }
        let all = prices(&cx.prices.book);
        hits.into_iter().map(|m| {
            let rows = divisions().iter().enumerate().map(|(i, d)| { let r = reward(m, i); Row::new(format!("{}: {r}", d.0)).chaos(worth(&r, &all).map(|w| w.chaos)) }).collect();
            Card::new(format!("betrayal:{}", m.0), "Betrayal", &m.0, format!("Betrayal · Research: {}", reward(m, 2)), "fas fa-user-secret")
                .section(Section::rows(rows).label("Rewards as safehouse leader"))
                .section(Section::line("Prices are the typical item of that kind on poe.ninja. Edit a slot in League mechanics if a patch changed it."))
                .action(if (cx.on)(TOOL) { Action::tool("Open League mechanics", TOOL) } else { Action::url("poedb", "https://poedb.tw/us/Immortal_Syndicate") })
        }).collect()
    }
}

/// "breach", "delirium prices": the dearest of what it drops.
struct Drops;
static AFTER: LazyLock<Regex> = LazyLock::new(|| Regex::new(" (prices?|mechanics?|league|loot|drops)$").unwrap());
const ROWS: usize = 6;
impl Offers for Drops {
    fn id(&self) -> &'static str { "mechanics" }
    fn order(&self, _: bool) -> i32 { 65 }
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
        if !cx.poe2 { return vec![] }
        let q = plain(typed);
        let q = AFTER.replace(&q, "");
        let n = letters_of(&q);
        let hit = |m: &&Mechanic| n >= m.label.len().clamp(4, 5) && rank(&m.label, &q) == Some(0);
        let Some(m) = table(true).mechanics.iter().find(hit) else { return vec![] };
        let mut guessed = true;
        let mut c = Card::new(format!("poe2-mechanic:{}", m.id), "Atlas", format!("{} prices", m.label), "League mechanics", &m.sign);
        for g in &m.groups {
            // By their names only: poe.ninja files them wherever it likes.
            let Some(names) = &g.names else { continue };
            let rows = cx.prices.like(names.regex(), ROWS);
            if rows.is_empty() { continue }
            guessed &= rows.iter().all(|r| r.guess);
            c = c.section(Section::rows(rows.iter().map(|r| { let row = Row::new(r.name).item(r.name).chaos(r.chaos).bulk(); if r.guess { row.note("est.").dim() } else { row } }).collect()).label(&g.label));
        }
        if c.sections.is_empty() { c = c.section(Section::line("No poe.ninja prices for it yet.")) }
        else if guessed { c.sections.insert(0, Section::line("No poe.ninja prices for it yet: est. is what it sold for in the last league's first days.")) }
        if !m.tips.is_empty() { c = c.section(Section::text(m.tips.clone())) }
        vec![c.actions((cx.on)(TOOL).then(|| Action::tool("Open League mechanics", TOOL)))]
    }
}
