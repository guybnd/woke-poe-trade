//! What an item's own kind adds to a check, in the window and on the instant card:
//! a card's full set and drops, a Stacked Deck's worth, "Imbue it?" and what a
//! Vaal Orb could make of a clean gem.
use super::chips::{alpha, card, coined, coined_or_none, pill_at, signed, tone};
use super::files::{CARDS, CORPSES, DROPS, IMBUED, SOUL_CORES};
use super::ninja::{About, price_text};
use gpui::{AnyElement, App, Context, Div, Hsla, Rgba, SharedString, Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use woke_core::parser::meta::ItemCategory;
use std::rc::Rc;
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_net::prices::cards::{self, DeckCall, DropFacts, MapTip, SetSum};
use woke_net::prices::gems::{self, GemForms, GemTarget, chance, percent};
use woke_net::prices::imbue::{self, CoreResult, MIN_LISTINGS};
use woke_net::prices::units::Rates;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip, tip_frame};

/// A gem's name by its socket colour.
fn gem_colour(letter: char) -> Rgba {
    match letter { 'r' => c(0xea6f5f), 'g' => c(0x72cf64), 'b' => c(0x7fa8f2), _ => c(0xe6e2d8) }
}

/// How much bigger the instant card draws everything (--w-instant-scale).
pub(crate) const ZOOM: f32 = 1.4;

pub(crate) struct Imbue { skill: String, clean: Option<f64>, results: Vec<CoreResult> }
struct Drops { facts: DropFacts, tips: Vec<MapTip> }
struct CardSet { n: f64, lines: Vec<Vec<(String, Rgba)>>, sum: Option<SetSum>, /** What it gives, for its own price check. */ gives: Option<Arc<BaseType>>, data: Arc<GameData> }
pub(crate) type Check = Rc<dyn Fn(&Arc<BaseType>, &mut App)>;

/// Worked out when the item, the prices or a file change.
#[derive(Default)]
pub(crate) struct Special {
    drops: Option<Drops>,
    set: Option<CardSet>,
    deck: Option<(DeckCall, String, String)>,
    pub imbue: Option<Imbue>,
    targets: Vec<GemTarget>,
    /// A corpse's name: its monster shows on the card.
    corpse: Option<String>,
    rates: Rates,
    poe2: bool,
}

fn is_card(about: &About) -> bool {
    about.item.category == Some(ItemCategory::DivinationCard) || about.item.info.namespace == Namespace::DivinationCard
}
/// "Perfect Hydra", "Imperfect Warlord", "Meatsack": PoE 1's only names with no class at all in the item data.
fn is_corpse(about: &About) -> bool {
    !about.poe2() && about.item.category.is_none() && about.item.info.namespace == Namespace::Item
}
/// A Soul Core imbues a clean level 20 skill gem, in PoE 1.
fn can_imbue(about: &About) -> bool {
    let it = &about.item;
    !about.poe2() && it.category == Some(ItemCategory::Gem) && !it.is_corrupted && !it.imbued_gem && it.gem_level.is_some_and(|l| l >= 20.)
        && !it.info.gem.as_ref().is_some_and(|g| g.vaal == Some(true))
}

impl Special {
    /// Asks for the files this item needs; `then` runs when one is in.
    pub fn load<E: 'static>(about: &About, small: bool, cx: &mut Context<E>, then: fn(&mut E, &mut Context<E>)) {
        if is_card(about) {
            DROPS.want(cx, then);
            if small { CARDS.want(cx, then) }
        }
        if small && is_corpse(about) { CORPSES.want(cx, then) }
        if can_imbue(about) {
            let (client, league, skill) = (about.market.client.clone(), about.market.prices.book().league.clone(), about.name().to_string());
            SOUL_CORES.want(cx, move |this, cx| {
                // A support gem asks poe.ninja for nothing.
                if !SOUL_CORES.get().is_some_and(|d| d.knows(&skill)) { return }
                let job = IMBUED.want(&client, &league);
                cx.spawn(async move |this, cx| if job.await == Ok(true) { let _ = this.update(cx, |this, cx| { then(this, cx); cx.notify() }); }).detach();
                then(this, cx);
            });
        }
    }

    pub fn of(about: &About, small: bool) -> Special {
        let book = about.market.prices.book();
        let (rates, poe2, name, chances) = (about.rates(), about.poe2(), about.name(), about.chances.as_deref());
        let mut out = Special { rates, poe2, ..Special::default() };
        if is_card(about) {
            let price = |n: &str| cards::card_price(&book, chances, n);
            out.drops = DROPS.get().and_then(|d| {
                let facts = d.facts(name)?;
                let tips = facts.maps.iter().map(|m| d.map_tip(&m.name, price, |c| rates.price(c))).collect();
                Some(Drops { facts, tips })
            });
            out.set = CARDS.get().filter(|_| small).and_then(|c| c.get(name)).and_then(|t| {
                let (text, n) = (t.d.as_deref()?, t.n.filter(|n| *n > 0.)?);
                let reward = cards::reward(text);
                let gives = reward.as_ref().and_then(|r| {
                    let ns = [Namespace::Item, Namespace::Unique, Namespace::DivinationCard, Namespace::Gem].into_iter().find(|n| n.as_str() == r.ns)?;
                    about.data.items_by_ref(ns, &r.name)?.first().cloned()
                });
                let reward = reward.and_then(|r| cards::reward_price(&book, chances, &r).map(|(c, why)| (c * r.count, why)));
                Some(CardSet { n, lines: markup(text), sum: cards::set_sum(n, about.found().map(|f| f.row.chaos), reward, &rates), gives, data: about.data.clone() })
            });
        }
        if small && is_corpse(about) { out.corpse = CORPSES.get().and_then(|c| Some(name.to_string()).filter(|n| c.contains_key(n))) }
        if name == cards::STACKED_DECK && !poe2 && let Some(chances) = chances {
            // The app keeps no deck sessions yet, so it's always by drop rates.
            out.deck = cards::deck_verdict(&book, chances, &[], &rates);
        }
        if can_imbue(about) && let (Some(data), Some(prices)) = (SOUL_CORES.get(), IMBUED.prices(&book.league)) {
            let clean = GemForms::of(&about.data, &about.item).and_then(|f| imbue::clean_level_20(&gems::versions_of(&book, &f, &about.item), about.item.quality.unwrap_or(0.)));
            let results = imbue::results(data, &prices, &book, name, clean);
            out.imbue = (!results.is_empty()).then(|| Imbue { skill: name.into(), clean, results });
        }
        if small && about.item.category == Some(ItemCategory::Gem) && about.found().is_some() { out.targets = gems::item_targets(&book, &about.data, &about.item) }
        out
    }

    // ---- Stacked Deck ----

    pub fn deck_chip(&self, zoom: f32) -> Option<Stateful<Div>> {
        let (call, label, title) = self.deck.as_ref()?;
        Some(pill_at("deck", zoom).map(|d| match call { DeckCall::Open => d.text_color(UP).bg(alpha(0.12, UP)), DeckCall::Luck => d.text_color(WARN), DeckCall::Sell => d.text_color(DIM) })
            .child(icon('\u{f5fd}', px(11. * zoom))).child(label.clone()).tooltip(tip(title.clone())))
    }

    // ---- Imbue it? ----

    pub fn imbue_chip(&self, zoom: f32) -> Option<Stateful<Div>> {
        let best = self.imbue.as_ref()?.results.first()?;
        let good = best.profit.is_some_and(|p| p >= 0.);
        let ink = match best.profit { None => DIM, Some(_) if good => UP, _ => DOWN };
        let profit = best.profit.map_or("?".into(), |p| signed(&self.rates, p));
        Some(pill_at("imbue", zoom).relative().when(good, |d| d.bg(alpha(0.12, UP)).border_color(alpha(0.55, UP))).child("Imbue")
            .child(div().num(px(11.5 * zoom)).bold().text_color(ink).child(format!("{} {profit}", best.core)))
            .children(best.profit_chance.map(|p| div().text_color(FAINT).child(format!("· {}", percent(p))))))
    }
    pub fn imbue_card(&self) -> Option<AnyElement> {
        let Imbue { skill, clean, results } = self.imbue.as_ref()?;
        let best = results.first()?;
        let price = |c: Option<f64>| coined_or_none(&self.rates, c, 11.5, 16., self.poe2);
        const WIDE: [f32; 5] = [70., 52., 80., 70., 62.];
        let cell = |w: f32| div().w(px(w)).flex_none().flex().justify_end().px(px(4.)).py(px(2.)).whitespace_nowrap();
        let first = || div().flex_1().min_w_0().px(px(4.)).py(px(2.));
        let head = ["Core", "Bad roll", "Profit chance", "Average", "vs cost"];
        let good: Vec<_> = best.rolls.iter().filter(|r| !r.bad).take(5).collect();
        let bad = best.rolls.iter().filter(|r| r.bad).map(|r| r.support.as_str()).collect::<Vec<_>>().join(", ");
        let more = if best.good > good.len() { format!("{} more supports, then ", best.good - good.len()) } else { String::new() };
        let foot = |t: String| div().text_size(XS).text_color(FAINT).child(t);
        Some(card(432.)
            .child(div().flex().flex_wrap().items_baseline().gap(px(6.)).child(div().label(MD).child("Imbue it?"))
                .child(div().flex().items_center().text_color(DIM).child(format!("a clean level 20 {skill},\u{a0}")).child(match clean {
                    Some(_) => price(*clean).into_any_element(),
                    None => "no poe.ninja price".into_any_element(),
                })))
            .child(div().flex().flex_col()
                .child(div().flex().text_size(XS).text_color(FAINT).border_b_1().border_color(LINE).child(first().child("Soul Core")).children(head.into_iter().zip(WIDE).map(|(t, w)| cell(w).child(t))))
                .children(results.iter().enumerate().map(|(i, r)| div().flex().items_center().text_color(DIM).border_b_1().border_color(LINE_SOFT).when(i == 0, |d| d.bg(alpha(0.1, ACCENT)))
                    .child(first().text_color(FG).child(r.core)).child(cell(WIDE[0]).child(price(r.cost))).child(cell(WIDE[1]).num(SM).child(percent(r.bad_chance())))
                    .child(cell(WIDE[2]).num(SM).children(r.profit_chance.map(percent))).child(cell(WIDE[3]).child(price(Some(r.average))))
                    .child(cell(WIDE[4]).num(SM).text_color(r.profit.map_or(FAINT, tone)).child(r.profit.map_or("no price".into(), |p| signed(&self.rates, p)))))))
            .child(div().label(SM).text_color(DIM).child(format!("Best rolls with {}", best.core)))
            .child(div().flex().flex_col().children(good.iter().map(|r| div().flex().items_center().text_color(DIM).border_b_1().border_color(LINE_SOFT)
                .child(first().text_color(gem_colour(r.colour)).child(r.support.clone())).child(cell(60.).num(SM).child(chance(best.chance()))).child(cell(90.).child(price(r.chaos))))))
            .child(div().text_size(XS).text_color(DIM).child(format!("{more}{} bad rolls: {bad}", best.bad)))
            .when(best.unpriced > 0., |d| d.child(foot(format!("{} of {}'s rolls have under {MIN_LISTINGS} poe.ninja listings and count as 0.", percent(best.unpriced), best.core))))
            .child(foot(format!("{} supports and {} bad ones fit {skill} with {} (the game's own link rules). Odds are a community estimate: every outcome equally likely, bad ones included. GGG hasn't published them.", best.good, best.bad, best.core)))
            .into_any_element())
    }

    // ---- a card's drops ----

    pub fn drops_line(&self, about: &About, centred: bool) -> Option<Div> {
        let Drops { facts, tips } = self.drops.as_ref()?;
        let zoom = if centred { ZOOM } else { 1. };
        let z = |v: f32| px(v * zoom);
        let chips = facts.maps.iter().zip(tips).enumerate().map(|(i, (m, t))| {
            let t = t.clone();
            div().id(("drop", i)).flex().flex_none().items_center().px(z(7.)).py(z(1.)).label(z(13.)).line_height(z(16.)).border_1().border_color(CHIP_LINE).rounded(px(2.)).bg(CHIP_GROUND).text_color(DIM).whitespace_nowrap()
                .child(m.label().to_string()).children(m.tier.map(|t| div().ml(z(4.)).text_size(z(11.5)).child(format!("T{t}"))))
                .tooltip(move |_, cx| cx.new(|_| MapTipView(t.clone())).into())
        });
        let quiet = |t: &str| div().text_color(DIM).child(t.to_string());
        let other = match &facts.other[..] {
            [] => None,
            o if !facts.maps.is_empty() => Some(format!("+{} more", o.len())),
            [one] => Some(one.clone()),
            [one, rest @ ..] => Some(format!("{one} +{} more", rest.len())),
        };
        let deck = about.data.items_by_ref(Namespace::Item, cards::STACKED_DECK).and_then(|i| i.first().map(|i| i.icon.clone()));
        Some(div().flex().flex_wrap().when(centred, |d| d.justify_center()).items_center().gap(z(4.)).my(z(2.)).label(if centred { z(11.5) } else { px(14.) }).child(quiet("Drops:")).children(chips)
            .when(facts.maps.is_empty() && facts.other.is_empty(), |d| d.child(quiet(if facts.disabled { "no longer drops" } else { "no verified source yet" })))
            .children(other.map(|t| div().id("drop-other").text_size(z(11.5)).text_color(DIM).child(t).tooltip(tip(facts.other.join("\n")))))
            .children(facts.one_in.map(|n| div().id("drop-rarity").flex().flex_none().items_center().gap(z(3.)).ml(z(8.)).text_size(z(11.5)).text_color(DIM).whitespace_nowrap()
                .child(cards::one_in_text(n)).map(|d| match &deck { Some(i) => d.child(item_picture(i, 17. * zoom)), None => d.child("stacked decks") }).tooltip(tip(cards::rarity_words(n))))))
    }

    // ---- the instant card ----

    /// Its blocks under the price, each with the game's fading line over it.
    pub fn blocks(&self, about: &About, tint: Rgba, imbue: Option<AnyElement>, check: Check) -> Vec<Div> {
        const Z: f32 = ZOOM;
        let z = |v: f32| px(v * Z);
        let fade = |a: f32| -> Hsla { alpha(a, tint).into() };
        let block = || div().relative().flex().flex_col().items_center().gap(z(3.)).px(z(12.)).pt(z(8.)).pb(z(5.))
            .child(div().absolute().top_0().left(relative(0.1)).w(relative(0.8)).h(px(1.)).flex()
                .child(div().h_full().flex_1().bg(linear_gradient(90., linear_color_stop(fade(0.), 0.), linear_color_stop(fade(0.5), 1.))))
                .child(div().h_full().flex_1().bg(linear_gradient(90., linear_color_stop(fade(0.5), 0.), linear_color_stop(fade(0.), 1.)))));
        let mut out = vec![];
        if let Some(m) = self.corpse.as_ref().and_then(|n| CORPSES.get()?.get(n)) {
            out.push(block().num(px(15.)).text_center().text_color(DIM)
                .child(div().flex().child("Raise Spectre corpse ·\u{a0}").child(div().text_color(MAGIC).child(m.c.clone())))
                .children(m.a.iter().map(|a| div().text_color(MAGIC).child(a.clone()))).when(m.m == 1, |d| d.child("Mirage areas only")));
        }
        if !self.targets.is_empty() {
            out.push(block().child(div().flex().flex_wrap().justify_center().gap(z(6.)).children(self.targets.iter().map(|t| {
                let title = format!("A corrupted {} on poe.ninja: what a Vaal Orb that {} makes it worth", t.label, if t.level { "adds a level" } else { "adds quality" });
                div().id(SharedString::from(t.key.clone())).flex().flex_none().items_center().gap(z(4.)).px(z(7.)).py(z(1.)).border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).num(z(14.)).text_color(DIM).whitespace_nowrap()
                    .child(t.label.clone()).child(div().text_color(GOLD).semibold().child(coined(&self.rates, t.chaos, 14. * Z, 16. * Z, self.poe2))).tooltip(tip(title))
            }))));
        }
        out.extend(imbue.map(|chip| block().child(chip)));
        out.extend(self.deck_chip(Z).map(|chip| block().child(chip)));
        out.extend(self.set.as_ref().map(|s| block().child(self.set_line(s, check))));
        out.extend(self.drops_line(about, true).map(|d| block().child(d)));
        out
    }
    fn set_line(&self, s: &CardSet, check: Check) -> Div {
        const Z: f32 = 1.4;
        let z = |v: f32| px(v * Z);
        let money = |t: &str| price_text(t, 15. * Z, self.poe2);
        div().flex().flex_col().items_center().gap(z(2.)).label(z(15.)).text_center()
            .child(div().text_color(DIM).child(format!("Full set of {} gives", s.n)))
            .children(s.lines.iter().enumerate().map(|(i, l)| div().id(("gives", i))
                .when_some(s.gives.clone().filter(|_| i == 0), |d, item| { let check = check.clone(); d.tooltip(super::by_name::name_tip(&s.data, item.ref_name.clone())).cursor_pointer().hover(|s| s.underline()).on_click(move |_, _, cx| check(&item, cx)) })
                .flex().flex_wrap().justify_center().text_size(z(17.)).line_height(relative(1.3)).children(l.iter().map(|(t, ink)| div().text_color(*ink).child(t.clone())))))
            .children(s.sum.as_ref().map(|sum| div().mt(z(2.)).flex().flex_wrap().justify_center().gap_x(z(6.)).text_color(DIM)
                .child(div().flex().items_center().child(format!("{} cards\u{a0}", s.n)).child(money(&sum.set)))
                .children(sum.reward.as_ref().map(|_| div().text_color(FAINT).child("·")))
                .children(sum.reward.as_ref().map(|r| div().id("reward").flex().items_center().child("reward\u{a0}").child(money(r)).when_some(sum.approx.clone(), |d, why| d.tooltip(tip(why)))))
                .children(sum.gain.as_ref().map(|(t, up)| div().text_color(if *up { UP } else { DOWN }).child(t.clone())))))
    }
}

/// The game's markup as coloured pieces, a line each.
pub(crate) fn markup(text: &str) -> Vec<Vec<(String, Rgba)>> {
    let tone = |tag: &str| Some(match tag {
        "default" => FAINT,
        "normal" | "whiteitem" | "fractured" => NORMAL,
        "magicitem" | "augmented" | "enchanted" => MAGIC,
        "rareitem" => RARE,
        "uniqueitem" => UNIQUE,
        "gemitem" => GEM,
        "currencyitem" => CURRENCY,
        "divination" => DIVINATION,
        "corrupted" => DOWN,
        "brequelmutated" | "legiondivergent" => MOD_CORRUPTED,
        _ => return None,
    });
    let mut lines: Vec<Vec<(String, Rgba)>> = vec![vec![]];
    let mut inks = vec![NORMAL];
    let mut rest = text;
    let push = |lines: &mut Vec<Vec<(String, Rgba)>>, ch: char, ink: Rgba| {
        let Some(line) = lines.last_mut() else { return };
        match line.last_mut() { Some((t, i)) if *i == ink => t.push(ch), _ => line.push((ch.into(), ink)) }
    };
    while let Some(ch) = rest.chars().next() {
        let ink = *inks.last().unwrap_or(&NORMAL);
        if ch == '<' && let Some((tag, after)) = rest[1..].split_once(">{") && !tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            inks.push(tone(tag).unwrap_or(ink));
            rest = after;
            continue;
        }
        // "[Enshroud|Enshrouds]" shows its last part.
        if ch == '[' && let Some((link, after)) = rest[1..].split_once(']') {
            for l in link.rsplit('|').next().unwrap_or(link).chars() { push(&mut lines, l, ink) }
            rest = after;
            continue;
        }
        rest = &rest[ch.len_utf8()..];
        match ch {
            '}' if inks.len() > 1 => { inks.pop(); }
            '\r' => {}
            '\n' => lines.push(vec![]),
            _ => push(&mut lines, ch, ink),
        }
    }
    lines.retain(|l| l.iter().any(|(t, _)| !t.trim().is_empty()));
    lines
}

/// A map's tooltip: its tier, and the cards that drop there.
struct MapTipView(MapTip);
impl Render for MapTipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = &self.0;
        let line = || div().h(px(1.)).mx(px(20.)).my(px(4.)).bg(GOLD_FADE);
        tip_frame().min_w(px(240.)).flex().flex_col().items_center().label(MD)
            .child(div().text_size(LG).text_color(if t.tier.is_some() { NORMAL } else { UNIQUE }).child(t.name.clone()))
            .children(t.tier.map(|n| div().text_color(NORMAL).child(format!("Map Tier {n}"))))
            .child(line().w_full()).child(div().text_color(FAINT).child("Divination cards here")).child(line().w_full())
            .children(t.cards.iter().map(|c| div().flex().gap(px(8.)).whitespace_nowrap().child(div().text_color(DIVINATION).child(c.name.clone()))
                .children(c.price.clone().map(|p| div().text_color(gpui::white()).child(p))).children(c.one_in.clone().map(|n| div().text_color(DIM).child(n)))))
            .when(t.cards.is_empty(), |d| d.child(div().text_color(DIM).child("No cards listed")))
            .children(t.average.as_ref().map(|a| div().flex().flex_col().items_center().w_full().child(line().w_full()).child(div().text_color(DIM).child(format!("About {a} per card from this map's list (by drop weight)")))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cards_markup() {
        let l = markup("<uniqueitem>{Headhunter}\r\n<default>{Item Level:} <normal>{[a|100]}\n");
        assert_eq!(l, [vec![("Headhunter".to_string(), UNIQUE)], vec![("Item Level:".into(), FAINT), (" 100".into(), NORMAL)]]);
    }
}
