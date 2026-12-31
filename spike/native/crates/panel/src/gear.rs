//! The gear's menu: how checks start, what their listings say, and tips.
use super::frame::Tab;
use super::tooltip_bar::part;
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use woke_choices::{Pick, Seller};
use woke_price::filters::wanted::{Kind, Start};
use woke_ui::parts::bits::switch;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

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

impl Panel {
    pub(crate) fn gear_menu(&mut self, tab: Tab, cx: &mut Context<Self>) -> Option<Div> {
        let body = div().px(px(12.)).pb(px(10.)).pt(px(4.)).flex().flex_col();
        match tab { Tab::Settings => Some(self.gear_settings(body, cx)), Tab::Tips => Some(self.gear_tips(body)), Tab::Look => None }
    }
    fn gear_settings(&self, body: Div, cx: &mut Context<Self>) -> Div {
        let (p, poe2) = (self.kit.player(), self.data.is_poe2());
        let head = |t: &'static str| div().mt(px(6.)).label(px(13.)).text_color(ACCENT).child(t);
        let row = |name: &'static str, hint: &'static str, what: AnyElement| div().flex().items_center().gap(px(10.)).py(px(3.))
            .child(div().flex_1().min_w_0().flex().flex_col().child(div().text_color(FG).child(name)).when(!hint.is_empty(), |d| d.child(div().text_size(px(11.)).text_color(DIM).child(hint)))).child(what);
        let of = |id: &'static str, all: Vec<One>, cx: &mut Context<Self>| div().flex().flex_none().h(px(22.)).border_1().border_color(LINE_STRONG).children(all.into_iter().enumerate().map(|(i, (word, on, pick))|
            part(SharedString::from(format!("{id}-{word}")), on).when(i == 0, |d| d.border_l_0()).child(word).on_click(cx.listener(move |this, _, _, cx| if !on { this.set_picks(vec![pick.clone()], cx) })))).into_any_element();
        let turn = |id: &'static str, on: bool, pick: Pick, cx: &mut Context<Self>| switch(id, on).debug_selector(move || id.into()).on_click(cx.listener(move |this, _, _, cx| this.set_picks(vec![pick.clone()], cx))).into_any_element();
        let chip = |id: String, word: &'static str, help: &'static str, on: bool, pick: Pick, cx: &mut Context<Self>| {
            let at = id.clone();
            div().placed(SharedString::from(id)).debug_selector(move || at.clone()).flex().items_center().gap(px(5.)).h(px(22.)).px(px(7.)).border_1().rounded(px(2.)).whitespace_nowrap().cursor_pointer()
                .map(|d| if on { d.border_color(ACCENT).text_color(GOLD_HI).bg(ca(0xd4a64a, 0.14)) } else { d.border_color(LINE_STRONG).text_color(DIM).hover(|s| s.text_color(GOLD_HI)) }).child(tick_box(on, px(9.))).child(word)
                .when(!help.is_empty(), |d| d.tooltip(tip(help))).on_click(cx.listener(move |this, _, _, cx| this.set_picks(vec![pick.clone()], cx)))
        };
        let kinds: Vec<_> = Kind::ALL.into_iter().filter(|k| k.is_in(poe2)).map(|k| { let ((name, help), on) = (word(k), p.obvious.has(k)); chip(format!("kind-{}", k.id()), name, help, on, Pick::Kind(k, !on), cx) }).collect();
        let tags: Vec<_> = [("Corrupted", true), ("Sanctified", poe2), ("Fractured", true)].into_iter().enumerate().filter(|(_, t)| t.1).map(|(i, (name, _))| chip(format!("tag-{i}"), name, "", p.tags[i], Pick::Tag(i, !p.tags[i]), cx)).collect();
        let obvious = p.start == Start::Obvious;
        let money = |to: Option<&str>| (p.currency.as_deref() == to, Pick::Currency(to.map(Into::into)));
        let coin = |name: &'static str, to: Option<&str>| -> One { let (on, pick) = money(to); (name, on, pick) };
        let coins = if poe2 { vec![coin("Any", None), coin("Exalted", Some("exalted")), coin("Divine", Some("divine"))] } else { vec![coin("Any", None), coin("Chaos", Some("chaos")), coin("Divine", Some("divine"))] };
        let range = |name: &'static str, to: f64| -> One { (name, p.stat_range == to, Pick::Range(to)) };
        let start = |name: &'static str, to: Start| -> One { (name, p.start == to, Pick::Start(to)) };
        let tier = |name: &'static str, to: f64| -> One { (name, p.obvious.tier == to, Pick::Tier(to)) };
        let who = |name: &'static str, to: Seller| -> One { (name, p.seller == to, Pick::Seller(to)) };
        body.child(head("Ticked at the start"))
            .child(row("Mods on rares", "", of("start-on", vec![start("None", Start::Nothing), start("Obvious", Start::Obvious), start("Best 4", Start::Best)], cx)))
            .when(obvious, |d| d
                .child(row("Counts as obvious from", "Elemental resistance and weapon DPS count at any roll", of("tier", vec![tier("Tier 1", 1.), tier("Tier 2", 2.), tier("Tier 3", 3.)], cx)))
                .child(div().flex().flex_wrap().gap(px(4.)).pt(px(3.)).pb(px(5.)).children(kinds)))
            .child(row(if poe2 { "Corrupted, Sanctified" } else { "Corrupted" }, "Like mine: no corrupted ones, unless yours is", of("state", vec![("Any", !p.like_mine, Pick::LikeMine(false)), ("Like mine", p.like_mine, Pick::LikeMine(true))], cx)))
            .child(head("Search"))
            .child(row("Rolls start at", "How far below yours still counts, inside its tier", of("range", vec![range("Exact", 0.), range("10%", 10.), range("20%", 20.), range("Whole tier", 100.)], cx)))
            .child(row("Search again after a click", "Off: it waits for Search or Enter", turn("search-again", p.search_again, Pick::SearchAgain(!p.search_again), cx)))
            .child(row("Merchant Only", "", turn("merchant-start", p.merchant_only, Pick::MerchantOnly(!p.merchant_only), cx)))
            .child(row("Currency", "", of("currency", coins, cx)))
            .child(head("Listings"))
            .child(row("Tags", "", div().flex().gap(px(4.)).children(tags).into_any_element()))
            .child(row("Show the seller", "", of("seller", vec![who("No", Seller::No), who("Account", Seller::Account), who("Character", Seller::Character)], cx)))
            .child(div().mt(px(6.)).pt(px(7.)).border_t_1().border_color(LINE).flex().items_center().justify_between()
                .child(div().placed("all-settings").debug_selector(|| "all-settings".into()).cursor_pointer().text_color(ACCENT).hover(|s| s.text_color(GOLD_HI)).child("All price check settings").on_click(cx.listener(|this, _, _, cx| { this.frame.shut(); cx.emit(PanelEvent::AllSettings); cx.notify() })))
                .child(div().placed("gear-defaults").debug_selector(|| "gear-defaults".into()).cursor_pointer().text_color(DIM).hover(|s| s.text_color(GOLD_HI)).child("Back to the defaults").on_click(cx.listener(|this, _, _, cx| this.set_picks(Pick::defaults(), cx)))))
    }
    fn gear_tips(&self, body: Div) -> Div {
        let head = |t: &'static str| div().mt(px(6.)).label(px(13.)).text_color(ACCENT).child(t);
        let say = |keys: String, what: &'static str| div().flex().gap(px(10.)).py(px(4.)).child(div().w(px(118.)).flex_none().text_color(GOLD_HI).child(keys)).child(div().flex_1().min_w_0().text_color(FG).child(what));
        let [none, best] = self.kit.player().tick_keys;
        body.child(head("On a mod")).child(say("Click".into(), "Search for it, or leave it out of the search")).child(say("Ctrl + click".into(), "Search for this mod only")).child(say("Alt + click".into(), "Only items without it"))
            .child(say("Right-click".into(), "Always tick or never tick it, from now on"))
            .child(head("All mods")).children(none.map(|k| say(k, "Untick all, in the game too"))).children(best.map(|k| say(k, "Tick the best ones, in the game too")))
            .child(say("Alt + scroll".into(), "Accept lower and higher rolls, or closer ones")).child(say("+ Add".into(), "Search for a mod this item doesn't have")).child(say("Ctrl + Z".into(), "Take the last change back"))
            .child(head("Good to know")).child(div().py(px(4.)).text_color(FG).child("No results? Untick the mod you care about least. Too cheap? Tick one more."))
    }
}
