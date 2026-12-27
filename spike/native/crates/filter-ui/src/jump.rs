//! Where a rule lives: from a label on the Preview's ground to the page that
//! sets it (FilterEditor.vue's openOwn, loot-place.ts).
use crate::drops::Shown;
use crate::find::{self, Place};
use crate::nav::{Focus, Gear, Loot, Tab};
use crate::pages::PageCx;
use crate::pages::levelling::tile_of;
use gpui::App;
use woke_loot::cats::Kind;
use woke_loot::doc::Cond;
use woke_loot::edits::What;
use woke_loot::matcher::{Facts, eval};
use woke_loot::names::rule_label;
use woke_loot::rows::Row;
use woke_loot::tuning::Game;
use woke_loot::{Str, currency, label_look, own_base, own_rules, weight_settings};

/// The Loot row an item is priced by, the dearest that fits.
pub fn row_of<'a>(rows: &'a [Row], f: &Facts, conds: &[Cond], game: Game) -> Option<&'a Row> {
    let name = f.base_type.as_ref().unwrap_or(&f.name);
    let unique = f.rarity.as_deref() == Some("Unique");
    let named = |r: &Row| match &r.bts {
        Some(b) if b.is_empty() => f.item_class.as_ref().is_some_and(|c| r.cls.split('|').any(|x| x == &**c)),
        Some(b) => b.contains(name),
        None => r.bt.as_ref().unwrap_or(&r.name) == name,
    };
    let fits = |c: &[Cond]| c.iter().all(|c| eval(game, c, f) != Some(false));
    // A row with conditions of its own only counts for the rule that has them.
    let ruled = |r: &Row| r.conds.as_ref().is_none_or(|c| c.iter().all(|c| conds.iter().any(|x| x.key == c.key)));
    let all: Vec<&Row> = rows.iter().filter(|r| named(r) && (r.cat.kind() != Kind::Uniques || unique) && r.conds.as_ref().is_none_or(|c| fits(c))).collect();
    let best = |only: bool| all.iter().copied().filter(|r| !only || ruled(r)).max_by(|a, b| a.chaos.total_cmp(&b.chaos));
    best(true).or_else(|| best(false))
}

/// Opens the page of the rule that shows or hides a drop.
pub fn open_rule(p: &PageCx, s: &Shown, cx: &mut App) {
    let f = p.filter.read(cx);
    let (mut kind, mut tier): (Str, Str) = (s.kind.clone(), s.tier.clone());
    // An item's own rule belongs to the rule it was made from.
    if let Some(e) = s.edit.and_then(|id| f.cfg.edits.iter().find(|e| e.id == id)) && let What::Item { tier: t, .. } = &e.what { (kind, tier) = (e.rule.clone(), t.clone()) }
    if s.levelling || matches!(&*kind, "woke->levelling" | "woke->build") {
        let tile = s.drop.facts.item_class.as_ref().filter(|_| &*kind != "woke->build").and_then(|c| tile_of(f, c));
        return p.nav.update(cx, |n, cx| { n.go(Tab::Loot, Some(Loot::Levelling), cx); n.focus = tile })
    }
    if kind == own_rules::TYPE { return p.nav.update(cx, |n, cx| n.go(Tab::Loot, Some(Loot::OwnRules), cx)) }
    if kind == label_look::TYPE { return p.nav.update(cx, |n, cx| n.go(Tab::Style, None, cx)) }
    if &*kind == weight_settings::TYPE {
        let page = match s.drop.facts.item_class.as_deref().unwrap_or_default() {
            "Life Flasks" | "Mana Flasks" if f.poe2() => Gear::LifeMana,
            "Charms" => Gear::Charms,
            "Tinctures" => Gear::Tinctures,
            c if c.ends_with("Flasks") => Gear::Flasks,
            _ => Gear::Rares,
        };
        return p.nav.update(cx, |n, cx| { n.pick_gear(page, cx); n.go(Tab::Gear, None, cx) });
    }
    if &*kind == currency::TYPE {
        let to = f.built.as_ref().and_then(|b| row_of(&b.rows, &s.drop.facts, &s.conditions, f.game)).map(|r| (r.cat.kind(), r.name.clone()));
        return p.nav.update(cx, |n, cx| match to { Some((k, name)) => n.open(k, Focus::Item(name), cx), None => n.go(Tab::Loot, None, cx) });
    }
    // What no other rule takes.
    if let Some(b) = f.built.as_ref().filter(|_| &*kind == own_base::REST) && let Some(to) = find::place(&kind, &tier, &s.conditions, Some(&s.drop.facts), &b.rows, f.game) {
        return p.nav.update(cx, |n, cx| {
            if to == Place::Tab(Tab::Gear) { n.pick_gear(Gear::Rares, cx) }
            crate::finder::go(n, to, cx)
        })
    }
    let text = format!("{} has no page of its own", rule_label(f.game, &kind, &tier));
    p.filter.update(cx, |_, cx| cx.emit(crate::FilterEvent::Toast(text.into())));
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::cats::Cat;
    fn row(name: &str, cat: Cat, chaos: f64) -> Row {
        let mut r = Row::new(name.into(), "".into(), "".into(), cat);
        r.chaos = chaos;
        r
    }
    #[test]
    fn a_drop_finds_its_row() {
        let mut base = row("Mageblood", Cat::Uniqchase, 90000.);
        base.bt = Some("Heavy Belt".into());
        let rows = [row("Chaos Orb", Cat::Orbs, 1.), base];
        let f = |name: &str, rarity: &str| Facts { name: name.into(), base_type: Some(name.into()), rarity: Some(rarity.into()), ..Facts::default() };
        assert_eq!(row_of(&rows, &f("Chaos Orb", "Normal"), &[], Game::Poe1).map(|r| &*r.name), Some("Chaos Orb"));
        assert_eq!(row_of(&rows, &f("Heavy Belt", "Unique"), &[], Game::Poe1).map(|r| &*r.name), Some("Mageblood"));
        assert!(row_of(&rows, &f("Heavy Belt", "Rare"), &[], Game::Poe1).is_none());
    }
}
