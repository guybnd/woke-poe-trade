//! The gear's menu: how checks start and search, and its keys.
use super::frame::Tab;
use super::tooltip_bar::part;
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use woke_choices::{Pick, Ranges, Seller};
use woke_price::filters::wanted::{Fractured, Kind, Start};
use woke_ui::parts::bits::switch;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use woke_ui::widgets::{Act, key_cap, tip};

/// Its word, and what it is about where that says too little.
fn word(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Resistances => ("Resistances", "Elemental at any roll, chaos and maximum resistances by their tier"),
        Kind::Life => ("Life", "Maximum life"),
        Kind::Defences => ("Defences", "Armour, evasion or energy shield, with two good prefixes that raise it"),
        Kind::Dps => ("DPS", "A weapon's DPS at any roll, elemental damage with attacks, spell damage and extra arrows"),
        Kind::Crit => ("Crit chance", "On weapons"),
        Kind::Levels => ("Skill levels", "Levels of skill gems"),
        Kind::Speed => ("Speed", "Movement speed on boots, attack speed on gloves"),
        Kind::Suppression => ("Suppression", "Chance to suppress spell damage"),
        Kind::Links => ("Links", "Five or six linked sockets"),
        Kind::Spirit => ("Spirit", "On helmets, body armours, amulets and sceptres"),
        Kind::Rarity => ("Rarity", "Item rarity on rings and amulets"),
        Kind::Attributes => ("Attributes", "Strength, dexterity and intelligence"),
    }
}
/// One of a few: its name, whether it is picked, and what it does.
type One = (&'static str, bool, Pick);

/// A setting's name, what it is about, and its switch.
fn row(name: &'static str, hint: &'static str, what: AnyElement) -> Div {
    div().flex().items_center().gap(px(10.)).py(px(3.))
        .child(div().flex_1().min_w_0().flex().flex_col().child(div().text_color(FG).child(name)).when(!hint.is_empty(), |d| d.child(div().text_size(px(11.)).text_color(DIM).child(hint)))).child(what)
}

impl Panel {
    fn gear_of(&self, id: &'static str, all: Vec<One>, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_none().h(px(22.)).border_1().border_color(LINE_STRONG).children(all.into_iter().enumerate().map(|(i, (word, on, pick))|
            part(SharedString::from(format!("{id}-{word}")), on).when(i == 0, |d| d.border_l_0()).child(word).on_click(cx.listener(move |this, _, _, cx| if !on { this.set_picks(vec![pick.clone()], cx) })))).into_any_element()
    }
    fn gear_turn(&self, id: &'static str, on: bool, pick: Pick, cx: &mut Context<Self>) -> AnyElement {
        switch(id, on).debug_selector(move || id.into()).on_click(cx.listener(move |this, _, _, cx| this.set_picks(vec![pick.clone()], cx))).into_any_element()
    }
    /// What the item's look has of its own, and the box around it in the game.
    pub(crate) fn gear_look(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.kit.player();
        let tooltip = super::frame::Framed::tooltip_look(self) == Some(true);
        let tier = |name: &'static str, to: bool| -> One { (name, p.tiers_always == to, Pick::TiersAlways(to)) };
        let range = |name: &'static str, to: Ranges| -> One { (name, p.ranges == to, Pick::Ranges(to)) };
        let line = |name: &'static str, to: bool| -> One { (name, p.tight == to, Pick::Tight(to)) };
        let mut out = vec![];
        if tooltip {
            out.push(row("Mod tiers", "T1, T2 \u{2026} beside each mod", self.gear_of("tiers", vec![tier("Always", true), tier("With Alt", false)], cx)));
            out.push(row("Roll ranges", "", self.gear_of("ranges", vec![range("Always", Ranges::Always), range("Ticked", Ranges::Ticked), range("Off", Ranges::Off)], cx)));
            out.push(row("Lines", "", self.gear_of("lines", vec![line("Normal", false), line("Tight", true)], cx)));
        }
        out.push(row("Box around your item", "", self.gear_turn("outline", p.outline, Pick::Outline(!p.outline), cx)));
        out.into_iter().map(|r| r.px(px(4.)).into_any_element()).collect()
    }
    pub(crate) fn gear_menu(&mut self, tab: Tab, cx: &mut Context<Self>) -> Option<Div> {
        let body = div().px(px(12.)).pb(px(10.)).pt(px(4.)).flex().flex_col();
        match tab { Tab::Settings => Some(self.gear_settings(body, cx)), Tab::Tips => Some(self.gear_tips(body)), Tab::Look => None }
    }
    fn gear_settings(&self, body: Div, cx: &mut Context<Self>) -> Div {
        let (p, poe2, tooltip) = (self.kit.player(), self.data.is_poe2(), super::frame::Framed::tooltip_look(self) == Some(true));
        let head = |t: &'static str| div().mt(px(6.)).label(px(13.)).text_color(ACCENT).child(t);
        let chip = |id: String, word: &'static str, help: &'static str, on: bool, pick: Pick, cx: &mut Context<Self>| {
            let at = id.clone();
            div().placed(SharedString::from(id)).debug_selector(move || at.clone()).flex().items_center().gap(px(5.)).h(px(22.)).px(px(7.)).border_1().rounded(px(2.)).whitespace_nowrap().cursor_pointer()
                .map(|d| if on { d.border_color(ACCENT).text_color(GOLD_HI).bg(ca(0xd4a64a, 0.14)) } else { d.border_color(LINE_STRONG).text_color(DIM).hover(|s| s.text_color(GOLD_HI)) }).child(tick_box(on, px(9.))).child(word)
                .when(!help.is_empty(), |d| d.tooltip(tip(help))).on_click(cx.listener(move |this, _, _, cx| this.set_picks(vec![pick.clone()], cx)))
        };
        let kinds: Vec<_> = Kind::ALL.into_iter().filter(|k| k.is_in(poe2)).map(|k| { let ((name, help), on) = (word(k), p.obvious.has(k)); chip(format!("kind-{}", k.id()), name, help, on, Pick::Kind(k, !on), cx) }).collect();
        let obvious = p.start == Start::Obvious;
        let money = |to: Option<&str>| (p.currency.as_deref() == to, Pick::Currency(to.map(Into::into)));
        let coin = |name: &'static str, to: Option<&str>| -> One { let (on, pick) = money(to); (name, on, pick) };
        let coins = if poe2 { vec![coin("Any", None), coin("Exalted", Some("exalted")), coin("Divine", Some("divine"))] } else { vec![coin("Any", None), coin("Chaos", Some("chaos")), coin("Divine", Some("divine"))] };
        let range = |name: &'static str, to: f64| -> One { (name, p.stat_range == to, Pick::Range(to)) };
        let start = |name: &'static str, to: Start| -> One { (name, p.start == to, Pick::Start(to)) };
        let tier = |name: &'static str, to: f64| -> One { (name, p.obvious.tier == to, Pick::Tier(to)) };
        let fractured = |name: &'static str, to: Fractured| -> One { (name, p.fractured == to, Pick::Fractured(to)) };
        let who = |name: &'static str, to: Seller| -> One { (name, p.seller == to, Pick::Seller(to)) };
        body.child(head("Ticked at the start"))
            .child(row("Mods on rares", "", self.gear_of("start-on", vec![start("None", Start::Nothing), start("Obvious", Start::Obvious), start("Best 4", Start::Best)], cx)))
            .when(obvious, |d| d
                .child(row("Counts as obvious from", "Elemental resistance and weapon DPS count at any roll", self.gear_of("tier", vec![tier("Tier 1", 1.), tier("Tier 2", 2.), tier("Tier 3", 3.)], cx)))
                .child(div().flex().flex_wrap().gap(px(4.)).pt(px(3.)).pb(px(5.)).children(kinds)))
            .child(row("Fractured mods", "Good: what this gear is bought for", self.gear_of("fractured-start", vec![fractured("Only good ones", Fractured::Good), fractured("Always", Fractured::Always), fractured("Never", Fractured::Never)], cx)))
            .child(row(if poe2 { "Corrupted, Sanctified" } else { "Corrupted" }, "Like mine: no corrupted ones, unless yours is", self.gear_of("state", vec![("Any", !p.like_mine, Pick::LikeMine(false)), ("Like mine", p.like_mine, Pick::LikeMine(true))], cx)))
            .child(head("Search"))
            .child(row("Rolls start at", "How far below yours still counts, inside its tier", self.gear_of("range", vec![range("Exact", 0.), range("10%", 10.), range("20%", 20.), range("Whole tier", 100.)], cx)))
            .child(row("Search again after a click", "Off: it waits for Search or Enter", self.gear_turn("search-again", p.search_again, Pick::SearchAgain(!p.search_again), cx)))
            .child(row("Search rares at once", "With what is ticked at the start", self.gear_turn("rares-at-once", p.rares_at_once, Pick::RaresAtOnce(!p.rares_at_once), cx)))
            .child(row("Merchant Only", "", self.gear_turn("merchant-start", p.merchant_only, Pick::MerchantOnly(!p.merchant_only), cx)))
            .child(row("Currency", "", self.gear_of("currency", coins, cx)))
            .when(tooltip, |d| d.child(head("Beside DPS and defences"))
                .child(row("Roll percentage", "How good its rolls are", self.gear_turn("roll-percent", p.roll_percent, Pick::RollPercent(!p.roll_percent), cx)))
                .when(poe2, |d| d.child(row("What runes would add", "What they would be with them in its sockets", switch("runes-added", p.runes_added).debug_selector(|| "runes-added".into()).on_click(cx.listener(move |this, _, _, cx| this.show_or_not(super::runes_in::Shown::Runes, !p.runes_added, cx))).into_any_element()))))
            .child(head("Listings"))
            .child(row("Show the seller", "", self.gear_of("seller", vec![who("No", Seller::No), who("Account", Seller::Account), who("Character", Seller::Character)], cx)))
            .child(row("Close after Travel to Hideout", "", self.gear_turn("travel-shuts", p.travel_shuts, Pick::TravelShuts(!p.travel_shuts), cx)))
            .child(div().mt(px(6.)).pt(px(7.)).border_t_1().border_color(LINE).flex().items_center().justify_between()
                .child(div().placed("all-settings").debug_selector(|| "all-settings".into()).cursor_pointer().text_color(ACCENT).hover(|s| s.text_color(GOLD_HI)).child("All price check settings").on_click(cx.listener(|this, _, _, cx| { this.frame.shut(); cx.emit(PanelEvent::AllSettings); cx.notify() })))
                .child(div().placed("gear-defaults").debug_selector(|| "gear-defaults".into()).cursor_pointer().text_color(DIM).hover(|s| s.text_color(GOLD_HI)).child("Back to the defaults").on_click(cx.listener(|this, _, _, cx| this.set_picks(Pick::defaults(), cx)))))
    }
    /// Only what can't be seen in the window: keys, and what the mouse does with one.
    fn gear_tips(&self, body: Div) -> Div {
        let head = |t: &'static str| div().mt(px(6.)).label(px(13.)).text_color(ACCENT).child(t);
        let mouse = |act: Act, word: &'static str| key_cap("").flex().items_center().gap(px(4.)).child(act.sign()).child(word);
        let caps = |keys: &str| keys.split(" + ").map(|k| key_cap(k.to_string())).collect::<Vec<_>>();
        let say = |keys: Vec<Div>, what: &'static str| div().flex().items_center().gap(px(10.)).py(px(4.)).child(div().w(px(118.)).flex().flex_none().gap(px(3.)).children(keys)).child(div().flex_1().min_w_0().text_color(FG).child(what));
        let with = |key: &'static str, m: Div| vec![key_cap(key), m];
        let [none, best] = self.kit.player().tick_keys;
        body.child(head("On a modifier"))
            .child(say(with("Ctrl", mouse(Act::Click, "Click")), "Search only this modifier"))
            .child(say(with("Alt", mouse(Act::Click, "Click")), "Remove modifier"))
            .child(say(vec![mouse(Act::Right, "Right-click")], "Always tick, or never"))
            .child(head("On all of them"))
            .children(none.map(|k| say(caps(&k), "Untick all"))).children(best.map(|k| say(caps(&k), "Tick the best")))
            .child(say(with("Alt", mouse(Act::Wheel, "Wheel")), "Widen or narrow the rolls"))
            // A pinned check leaves the keyboard to the game.
            .when(self.can_type_to_add(), |d| d.child(if self.pinned { say(vec![mouse(Act::Click, "Click")], "\u{201c}Add a mod\u{201d}, then type") } else { say(vec![key_cap("A"), key_cap("\u{2026}"), key_cap("Z")], "Type to add a modifier") }))
            .child(say(caps("Ctrl + Z"), "Undo"))
    }
}
