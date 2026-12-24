//! The price check's word on your loot filter: "Filter: ✓", and the rule behind
//! it. It waits until the check is drawn, and reads only the built filter.
use crate::overlay::Overlay;
use gpui::{AppContext, Context, Entity, Subscription, Task, Window};
use std::sync::Arc;
use std::time::Duration;
use woke_core::ParsedItem;
use woke_filter_ui::altf::{self, Found, Rule, Source};
use woke_filter_ui::item_facts::item_facts;
use woke_loot::compose::Built;
use woke_loot::rows::Row;
use woke_panel::filter_chip::{FilterChip, GoToRule, Mark, Verdict};
use woke_panel::Panel;

/// How long a check has the machine to itself.
const AFTER: Duration = Duration::from_millis(400);

/// The check being judged, and what came of it.
pub struct Judge {
    chip: Entity<FilterChip>,
    item: Arc<ParsedItem>,
    /// poe.ninja's price of it, in chaos as the filter counts.
    price: Option<f64>,
    built: Option<Arc<Built>>,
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

impl Overlay {
    /// Works out the chip of a new check, where you have a filter.
    pub(crate) fn judge(&mut self, panel: &Entity<Panel>, window: &mut Window, cx: &mut Context<Self>) {
        self.judged = None;
        let item = panel.read(cx).item().clone();
        // An item made from its name has no text to read.
        if item.raw_text.is_empty() || item.raw_text == "VIRTUAL_ITEM" { return }
        let chip = cx.new(|_| FilterChip::default());
        panel.update(cx, |p, _| p.filter_chip = Some(chip.clone()));
        let picked = cx.subscribe_in(&chip, window, |this: &mut Overlay, _, _: &GoToRule, w, cx| {
            let Some(to) = this.judged.as_ref().and_then(|j| j.rule.clone()) else { return };
            this.open_loot_at(Some(to), w, cx);
        });
        let saved = self.disk().dir.join("settings.json");
        let wait = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(AFTER).await;
            let kept = cx.background_spawn(async move { saved.exists() }).await;
            let _ = this.update(cx, |this, cx| {
                // Never opened, never saved: there is no filter to speak of.
                if !kept && this.filter.is_none() { return }
                let filter = this.filter(cx);
                let price = this.ninja_price();
                let news = cx.observe(&filter, |this: &mut Overlay, _, cx| this.weigh(cx));
                if let Some(j) = &mut this.judged { j.price = price; j._subs.push(news) }
                this.weigh(cx);
            });
        });
        self.judged = Some(Judge { chip, item, price: None, built: None, rule: None, job: Some(wait), _subs: vec![picked] });
    }
    fn ninja_price(&self) -> Option<f64> { Some(self.about(self.books.as_ref()?, &self.judged.as_ref()?.item)?.found()?.row.chaos) }
    /// A new build of the filter: what it does with the item now.
    fn weigh(&mut self, cx: &mut Context<Self>) {
        let (Some(j), Some(filter)) = (&mut self.judged, &self.filter) else { return };
        let f = filter.read(cx);
        let (Some(built), Some(c)) = (f.built.clone(), f.ctx()) else { return };
        if j.built.as_ref().is_some_and(|b| Arc::ptr_eq(b, &built)) { return }
        j.built = Some(built.clone());
        let mut facts = item_facts(&c, &j.item.raw_text, Some(&j.item));
        facts.area_level = Some(f.area_level());
        let (prices, line, price) = (f.currency().on, f.cfg.safety_net.min_chaos, j.price);
        let job = cx.background_spawn(async move { let x = altf::find(&built, &facts, prices); (verdict(&x, price, line), x) });
        j.job = Some(cx.spawn(async move |this, cx| {
            let (says, x) = job.await;
            let _ = this.update(cx, |this, cx| if let Some(j) = &mut this.judged {
                j.rule = x.rule.map(|r| (r, x.row));
                j.chip.update(cx, |c, cx| c.set(says, cx));
            });
        }));
    }
}
