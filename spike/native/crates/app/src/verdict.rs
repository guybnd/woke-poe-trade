//! The price check's word on your loot filter: "Filter: ✓", and the rule behind
//! it. It waits until the check is drawn, and reads only the built filter.
use crate::overlay::Overlay;
use gpui::{AppContext, Context, Entity, Subscription, Task, WeakEntity, Window, div, prelude::*, px};
use std::rc::Rc;
use std::sync::{Arc, Weak};
use std::time::Duration;
use woke_core::parser::item::ItemRarity;
use woke_core::{Game, ParsedItem};
use woke_filter_ui::altf::{self, Found, Rule, Source};
use woke_filter_ui::item_facts::item_facts;
use woke_filter_ui::{Filter, Showing};
use woke_filter_ui::parts::label::{extras, label};
use woke_loot::compose::Built;
use woke_loot::names::rule_label;
use woke_loot::rows::Row;
use woke_loot::style::Colour;
use woke_panel::filter_chip::{FilterChip, GoToRule, Mark, Verdict};
use woke_panel::Panel;
use woke_panel::related::{FilterTier, Side};

/// How long a check has the machine to itself.
const VIRTUAL: &str = "VIRTUAL_ITEM";
const AFTER: Duration = Duration::from_millis(400);

/// The check being judged, and what came of it.
pub struct Judge {
    chip: Option<Entity<FilterChip>>,
    side: Option<WeakEntity<Side>>,
    item: Arc<ParsedItem>,
    /// poe.ninja's price of it, in chaos as the filter counts.
    price: Option<f64>,
    built: Option<Weak<Built>>,
    /// The filter stays built until it is known.
    showing: Option<Showing>,
    rule: Option<(Rule, Option<Row>)>,
    job: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

/// `line`: the safety net's price.
pub fn verdict(x: &Found, price: Option<f64>, line: f64) -> Option<Verdict> {
    let rule = x.rule.as_ref().is_some_and(Rule::goes) && x.source != Source::Net;
    let place = x.rule.as_ref().map_or("", |r| r.place.as_str());
    if x.source == Source::Net { return Some(Verdict { mark: Mark::Shown, title: "Your filter would hide it, but it is worth more than your safety net line, so it shows.".into(), rule: false }) }
    if x.hidden {
        let dear = price.is_some_and(|p| p >= line.min(10.));
        return Some(Verdict { mark: if dear { Mark::Dear } else { Mark::Hidden }, title: format!("Hidden by {place}.").into(), rule });
    }
    if price.is_some_and(|p| p >= 10.) && x.own_look.font_size.unwrap_or(32.) < 30. && x.own_look.sound.clone().flatten().is_none() {
        return Some(Verdict { mark: Mark::Small, title: format!("Shown small by {place}, with no sound.").into(), rule });
    }
    rule.then(|| Verdict { mark: Mark::Shown, title: format!("Your filter shows this: {place}.").into(), rule })
}

/// The step a unique lands in (PoE 1), as its label looks on the ground (unique-tier.ts).
fn filter_tier(x: &Found, game: woke_loot::tuning::Game, filter: Entity<Filter>) -> FilterTier {
    let safety = x.source == Source::Net;
    let rule = x.rule.as_ref();
    let short = match (x.source, rule) {
        (Source::Net, _) => "Safety net".into(),
        (_, None) => "No rule".into(),
        (Source::Own, _) => "Your rule".into(),
        (_, Some(r)) if r.kind == "woke->rule" => "Your rule".into(),
        (_, Some(r)) => altf::step_name(&r.kind, &r.tier).map_or_else(|| rule_label(game, &r.kind, if r.kind.starts_with("woke->") { "" } else { &r.tier }), String::from),
    };
    let place = if safety { "Safety net".into() } else { rule.map_or_else(|| rule_label(game, "", ""), |r| r.place.clone()) };
    let (mut look, hidden) = (x.look.clone(), x.hidden);
    // The game's own colour of a unique, where no rule sets one.
    if look.text.is_none() { look.text = Some(Colour::new([175., 96., 37.], 255.)) }
    FilterTier {
        short: short.into(), place: place.into(), hidden, safety, goes: !safety && rule.is_some_and(Rule::goes),
        draw: Rc::new(move |words, scale, whole| div().flex().min_w_0().items_center().gap(px(6.)).child(label(words, &look, scale, hidden)).when(whole, |d| d.child(extras(&look, &filter))).into_any_element()),
    }
}

impl Overlay {
    /// Works out the chip of a new check and a unique's step beside it, where you have a filter.
    pub(crate) fn judge(&mut self, item: Arc<ParsedItem>, panel: Option<&Entity<Panel>>, side: Option<&Entity<Side>>, window: &mut Window, cx: &mut Context<Self>) {
        self.judged = None;
        let side = side.filter(|_| item.rarity == Some(ItemRarity::Unique) && self.game == Game::Poe1).map(Entity::downgrade);
        // An item made from its name has no text to read, or lines nobody rolled: a unique's base is enough for its step.
        let real = !item.raw_text.is_empty() && item.raw_text != VIRTUAL && !item.rolls_from_data;
        let off = self.loot_off();
        if (!real || off) && let Some(p) = panel { p.update(cx, |p, _| p.filter_chip = None) }
        let panel = panel.filter(|_| real);
        if off || side.is_none() && panel.is_none() { return }
        // Another item in the same window keeps the chip it has until its own is known.
        let chip = panel.map(|p| p.update(cx, |p, cx| p.filter_chip.get_or_insert_with(|| cx.new(|_| FilterChip::default())).clone()));
        let picked = chip.as_ref().map(|c| cx.subscribe_in(c, window, |this: &mut Overlay, _, _: &GoToRule, w, cx| this.go_to_rule(w, cx)));
        let saved = self.disk().dir.join("settings.json");
        let wait = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(AFTER).await;
            let kept = cx.background_spawn(async move { saved.exists() }).await;
            let _ = this.update(cx, |this, cx| {
                // Never opened, never saved: there is no filter to speak of.
                if !kept && this.filter.is_none() { return }
                let filter = this.filter(cx);
                let price = this.ninja_price();
                let showing = filter.update(cx, |f, cx| f.show(cx));
                let news = cx.observe(&filter, |this: &mut Overlay, _, cx| this.weigh(cx));
                if let Some(j) = &mut this.judged { (j.price, j.showing) = (price, Some(showing)); j._subs.push(news) }
                this.weigh(cx);
            });
        });
        self.judged = Some(Judge { chip, side, item, price: None, built: None, showing: None, rule: None, job: Some(wait), _subs: picked.into_iter().collect() });
    }
    /// "Go to rule", from the chip or the list.
    pub(crate) fn go_to_rule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(to) = self.judged.as_ref().and_then(|j| j.rule.clone()) else { return };
        self.open_loot_at(Some(to), window, cx);
    }
    fn ninja_price(&self) -> Option<f64> { Some(self.about(self.books.as_ref()?, &self.judged.as_ref()?.item)?.found()?.row.chaos) }
    /// A new build of the filter: what it does with the item now.
    fn weigh(&mut self, cx: &mut Context<Self>) {
        let (Some(j), Some(filter)) = (&mut self.judged, self.filter.clone()) else { return };
        let f = filter.read(cx);
        let (Some(built), Some(c)) = (f.built.clone(), f.ctx()) else { return };
        if j.built.as_ref().is_some_and(|b| b.as_ptr() == Arc::as_ptr(&built)) { return }
        j.built = Some(Arc::downgrade(&built));
        let mut facts = item_facts(&c, if j.item.raw_text == VIRTUAL || j.item.rolls_from_data { "" } else { &j.item.raw_text }, Some(&j.item));
        facts.area_level = Some(f.area_level());
        let game = built.game;
        let (prices, line, price) = (f.currency().on, f.cfg.safety_net.min_chaos, j.price);
        let job = cx.background_spawn(async move { let x = altf::find(&built, &facts, prices); (verdict(&x, price, line), x) });
        j.job = Some(cx.spawn(async move |this, cx| {
            let (says, x) = job.await;
            let _ = this.update(cx, |this, cx| if let Some(j) = &mut this.judged {
                j.showing = None;
                if let Some(side) = &j.side { let tier = filter_tier(&x, game, filter); let _ = side.update(cx, |s, cx| s.set_filter_tier(Some(tier), cx)); }
                j.rule = x.rule.map(|r| (r, x.row));
                if let Some(chip) = &j.chip { chip.update(cx, |c, cx| c.set(says, cx)) }
            });
        }));
    }
}
