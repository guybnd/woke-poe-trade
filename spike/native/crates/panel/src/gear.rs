//! The gear's menu: how checks start and search, and its keys.
use super::frame::Tab;
use super::setting_rows::{Sign, line, parts, setting};
use super::tooltip::Marked as _;
use super::tooltip_bar::part;
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px};
use woke_choices::{Choices, Pick, Ranges, Seller};
use woke_price::filters::wanted::{Fractured, Kind, MOST_OF, Start};
use woke_ui::parts::bits::switch;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use woke_ui::widgets::{Act, key_cap, picture, tip};

/// Its word, its symbol, and what it is about where the word says too little.
fn word(kind: Kind) -> (&'static str, &'static str, &'static str) {
    match kind {
        Kind::Resistances => ("Resistances", "tag-icons/stats/ele.png", "Elemental at any roll, chaos and maximum resistances by their tier"),
        Kind::Life => ("Life", "tag-icons/stats/life.png", "Maximum life"),
        Kind::Defences => ("Defences", "tag-icons/stats/armour.png", "Armour, evasion or energy shield, with two good prefixes that raise it"),
        Kind::Deflection => ("Deflection", "tag-icons/stats/evasion.png", "Deflection Rating, and damage prevented from Deflected Hits"),
        Kind::ArmourAsEle => ("Armour as Ele", "tag-icons/stats/armour-ele.png", "Armour also applies to Elemental Damage"),
        Kind::Dps => ("DPS", "tag-icons/stats/dps.png", "A weapon's DPS at any roll, elemental damage with attacks, spell damage and extra arrows"),
        Kind::Crit => ("Crit", "tag-icons/stats/crit.png", "Critical chance on weapons"),
        Kind::Levels => ("Skill Levels", "tag-icons/stats/skill.png", "Levels of skill gems"),
        Kind::Speed => ("Speed", "tag-icons/stats/aps.png", "Movement speed on boots, attack speed on gloves"),
        Kind::Suppression => ("Suppression", "tag-icons/stats/suppression.png", "Chance to suppress spell damage"),
        Kind::Links => ("Links", "tag-icons/stats/link.png", "Five or six linked sockets"),
        Kind::Spirit => ("Spirit", "tag-icons/stats/spirit.png", "On helmets, body armours, amulets and sceptres"),
        Kind::Rarity => ("Rarity", "maps/num-rarity2.png", "Item rarity on rings and amulets"),
        Kind::Attributes => ("Attributes", "tag-icons/stats/attributes.png", "Strength, dexterity and intelligence"),
    }
}
/// One of a few: its name, whether it is picked, and what it does.
type One = (&'static str, bool, Pick);

/// What the gear keeps folded until it's asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Fold { Special, When, Display }
impl Fold { fn id(self) -> &'static str { match self { Fold::Special => "fold-special", Fold::When => "fold-when", Fold::Display => "fold-display" } } }

impl Panel {
    fn gear_of(&self, id: &'static str, all: Vec<One>, cx: &mut Context<Self>) -> Div {
        parts(all.into_iter().map(|(word, on, pick)| part(SharedString::from(format!("{id}-{word}")), on).child(word).on_click(cx.listener(move |this, _, _, cx| if !on { this.set_picks(vec![pick.clone()], cx) }))))
    }
    /// On or off: a click anywhere on its row.
    fn gear_turn(&self, id: &'static str, sign: Sign, name: &'static str, help: &'static str, on: bool, pick: Pick, cx: &mut Context<Self>) -> Stateful<Div> {
        setting(id, sign, name, help, switch(id, on).debug_selector(move || id.into())).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.set_picks(vec![pick.clone()], cx)))
    }
    /// None, Obvious, or the best few and how many: here and in the menu over the mods.
    pub(crate) fn start_parts(&self, id: &'static str, cx: &mut Context<Self>) -> Div {
        let Choices { start, most, .. } = self.kit.player();
        let one = |word: &'static str, to: Start, cx: &mut Context<Self>| part(SharedString::from(format!("{id}-{word}")), start == to).child(word).on_click(cx.listener(move |this, _, _, cx| if start != to { this.set_picks(vec![Pick::Start(to)], cx) }));
        let step = |name: &'static str, sign: &'static str, to: usize, cx: &mut Context<Self>| {
            let can = MOST_OF.contains(&to);
            div().marked(SharedString::from(format!("{id}-{name}"))).flex().items_center().justify_center().h_full().w(px(14.)).child(sign).when(!can, |d| d.opacity(0.35))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); if can { this.set_picks(vec![Pick::Most(to), Pick::Start(Start::Best)], cx) } }))
        };
        let count = div().flex().h_full().items_center().ml(px(4.)).mr(px(-5.)).child(step("fewer", "\u{2212}", most - 1, cx)).child(div().w(px(10.)).text_center().child(most.to_string())).child(step("more", "+", most + 1, cx));
        parts([one("None", Start::Nothing, cx), one("Obvious", Start::Obvious, cx), one("Best", Start::Best, cx).child(count)])
    }
    /// What the item's look has of its own, and the box around it in the game.
    pub(crate) fn gear_look(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = self.kit.player();
        let tooltip = super::frame::Framed::tooltip_look(self) == Some(true);
        let range = |name: &'static str, to: Ranges| -> One { (name, p.ranges == to, Pick::Ranges(to)) };
        let spaced = |name: &'static str, to: bool| -> One { (name, p.tight == to, Pick::Tight(to)) };
        let mut out = vec![];
        if tooltip {
            out.push(setting("ranges", Sign::Of('\u{f337}'), "Roll Ranges", "Each mod's lowest and highest roll", self.gear_of("ranges", vec![range("Always", Ranges::Always), range("Selected", Ranges::Ticked), range("Off", Ranges::Off)], cx)));
            out.push(setting("lines", Sign::Of('\u{f7a4}'), "Line Spacing", "", self.gear_of("lines", vec![spaced("Normal", false), spaced("Compact", true)], cx)));
        }
        out.push(self.gear_turn("outline", Sign::Of('\u{f5cb}'), "Item Highlight", "A gold box around the checked item", p.outline, Pick::Outline(!p.outline), cx));
        out.into_iter().map(IntoElement::into_any_element).collect()
    }
    pub(crate) fn gear_menu(&mut self, tab: Tab, cx: &mut Context<Self>) -> Option<Div> {
        let body = div().px(px(12.)).pb(px(8.)).pt(px(6.)).flex().flex_col();
        match tab { Tab::Settings => Some(self.gear_settings(body, cx)), Tab::Tips => Some(self.gear_tips(body)), Tab::Look => None }
    }
    /// A stat that can count as obvious, with its symbol. Off: a broken line, and grey.
    fn obvious_chip(&self, kind: Kind, on: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let (name, art, help) = word(kind);
        let size = if kind == Kind::Resistances { 20. } else { 17. };
        div().marked(SharedString::from(format!("kind-{}", kind.id()))).flex().items_center().gap(px(5.)).h(px(24.)).pl(px(5.)).pr(px(8.)).border_1().rounded(px(2.)).whitespace_nowrap().cursor_pointer()
            .map(|d| if on { d.border_color(c(0xa9843f)).bg(ca(0xd4a64a, 0.11)).text_color(c(0xf0e6cf)) } else { d.border_dashed().border_color(c(0x5a5044)).text_color(c(0x8a8175)) }).hover(|s| s.text_color(GOLD_HI))
            .child(if on { picture(art, size) } else { woke_ui::widgets::grey_picture(art, size) }).child(name)
            .tooltip(tip(if on { help.to_string() } else { format!("{help}\nOff: not auto selected") })).on_click(cx.listener(move |this, _, _, cx| this.set_picks(vec![Pick::Kind(kind, !on)], cx)))
    }
    /// A few settings under one line. Folded it says what they are set to.
    fn gear_fold(&self, fold: Fold, sign: Sign, name: &'static str, now: AnyElement, rows: impl FnOnce(&mut Context<Self>) -> Vec<Stateful<Div>>, cx: &mut Context<Self>) -> Div {
        let open = self.frame.folds.contains(&fold);
        div().flex().flex_col().border_t_1().border_color(LINE)
            .child(div().marked(fold.id()).flex().items_center().gap(px(7.)).h(px(30.)).cursor_pointer().text_color(FG).hover(|s| s.text_color(GOLD_HI))
                .child(div().w(px(9.)).flex_none().flex().justify_center().text_color(DIM).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.)))).child(sign.drawn()).child(div().flex_1().min_w_0().child(name))
                .when(!open, |d| d.child(div().flex().flex_none().items_center().gap(px(5.)).text_size(px(12.)).text_color(DIM).child(now)))
                .on_click(cx.listener(move |this, _, _, cx| { let all = &mut this.frame.folds; if open { all.retain(|f| *f != fold) } else { all.push(fold) } cx.notify() })))
            .when(open, |d| d.child(div().pl(px(16.)).pb(px(5.)).flex().flex_col().children(rows(cx))))
    }
    fn gear_settings(&self, body: Div, cx: &mut Context<Self>) -> Div {
        let (p, poe2, tooltip) = (self.kit.player(), self.data.is_poe2(), super::frame::Framed::tooltip_look(self) == Some(true));
        // Their pictures come from the web once; until then a sign.
        let orb = |name: &str, sign: char| Sign::Art(woke_ui::widgets::picture_or_sign(self.data.items_by_ref(woke_core::data::Namespace::Item, name).and_then(|i| i.first().map(|i| i.icon.clone())).as_deref(), 17., sign));
        let kinds: Vec<_> = Kind::ALL.into_iter().filter(|k| k.is_in(poe2)).map(|k| self.obvious_chip(k, p.obvious.has(k), cx)).collect();
        let coin_art = |name: &str| format!("{}{}.png", if poe2 { "poe2/" } else { "" }, match name { "Exalted" => "exa", "Divine" => "divine", _ => "chaos" });
        let coin = |name: &'static str, to: Option<&'static str>, cx: &mut Context<Self>| {
            let on = p.currency.as_deref() == to;
            part(SharedString::from(format!("currency-{name}")), on).gap(px(4.)).children(to.map(|_| picture(&coin_art(name), 15.))).child(name).on_click(cx.listener(move |this, _, _, cx| if !on { this.set_picks(vec![Pick::Currency(to.map(Into::into))], cx) }))
        };
        let coins = parts([coin("Any", None, cx), if poe2 { coin("Exalted", Some("exalted"), cx) } else { coin("Chaos", Some("chaos"), cx) }, coin("Divine", Some("divine"), cx)]);
        let range = |name: &'static str, to: f64| -> One { (name, p.stat_range == to, Pick::Range(to)) };
        let tier = |name: &'static str, to: f64| -> One { (name, p.obvious.tier == to, Pick::Tier(to)) };
        let fractured = |name: &'static str, to: Fractured| -> One { (name, p.fractured == to, Pick::Fractured(to)) };
        let who = |name: &'static str, to: Seller| -> One { (name, p.seller == to, Pick::Seller(to)) };
        let plain = |words: &'static str| div().child(words).into_any_element();
        let special = format!("{}, {}", match p.fractured { Fractured::Good => "Good", Fractured::Always => "Always", Fractured::Never => "Never" }, if p.like_mine { "Match" } else { "Any" });
        let when = match (p.search_again, p.rares_at_once) { (false, false) => "Manual", (true, false) => "Auto", (false, true) => "Instant Rares", (true, true) => "Auto, Instant Rares" };
        // Those that are switched on, each by its symbol.
        let mut shown: Vec<(Sign, bool)> = vec![(Sign::Of('\u{f007}'), p.seller != Seller::No)];
        if tooltip { shown.push((Sign::Of('\u{f012}'), p.tiers_always)); shown.push((Sign::Art(picture(&coin_art("Divine"), 17.)), p.roll_percent)); if poe2 { shown.push((orb("Iron Rune", '\u{f005}'), p.runes_added)) } }
        if poe2 { shown.push((Sign::Of('\u{f0c1}'), p.bonded_always)) }
        shown.push((Sign::Of('\u{f015}'), p.travel_shuts));
        let all = shown.len();
        let shown: Vec<_> = shown.into_iter().filter(|s| s.1).map(|s| s.0.drawn()).collect();
        let count = format!("{} of {all} on", shown.len());
        let display = div().flex().items_center().gap(px(4.)).children(shown).child(count).into_any_element();
        body.child(setting("start-on", Sign::Of('\u{f14a}'), "Rare Mods", "Mods selected on a rare\nBest: the most wanted, up to your number", self.start_parts("start-on", cx)))
            .when(p.start == Start::Obvious, |d| d
                .child(setting("tier", Sign::Of('\u{f012}'), "Minimum Tier", "T2: only T1 and T2 mods are selected\nElemental resistances and weapon DPS: any roll", self.gear_of("tier", vec![tier("T1", 1.), tier("T2", 2.), tier("T3", 3.)], cx)))
                .child(div().flex().flex_wrap().gap(px(4.)).pt(px(4.)).pb(px(6.)).children(kinds)))
            .child(line())
            .child(setting("range", Sign::Of('\u{f1de}'), "Minimum Roll", "If your roll is 100:\nExact: 100+\n10%: 90+\n20%: 80+\nTier: its tier or better\nNever goes below its tier", self.gear_of("range", vec![range("Exact", 0.), range("10%", 10.), range("20%", 20.), range("Tier", 100.)], cx)))
            .child(setting("currency", Sign::Of('\u{f51e}'), "Currency", "", coins))
            .child(self.gear_turn("merchant-start", Sign::Of('\u{f54e}'), "Merchant Only", "", p.merchant_only, Pick::MerchantOnly(!p.merchant_only), cx).mb(px(4.)))
            .child(self.gear_fold(Fold::Special, Sign::Art(picture("app-icons/fracturing-orb.png", 17.)), "Fractured, Corrupted", div().child(special).into_any_element(), |cx| vec![
                setting("fractured-start", Sign::Art(picture("app-icons/fracturing-orb.png", 17.)), "Fractured Mods", "Good: only mods people want on this gear", self.gear_of("fractured-start", vec![fractured("Good", Fractured::Good), fractured("Always", Fractured::Always), fractured("Never", Fractured::Never)], cx)),
                setting("state", orb("Vaal Orb", '\u{f06a}'), "Corruption", if poe2 { "Match hides corrupted items, unless yours is corrupted\nUncorrupted jewels: always Any\nA sanctified item finds only sanctified ones" } else { "Match hides corrupted items, unless yours is corrupted\nUncorrupted jewels: always Any" }, self.gear_of("state", vec![("Any", !p.like_mine, Pick::LikeMine(false)), ("Match", p.like_mine, Pick::LikeMine(true))], cx)),
            ], cx))
            .child(self.gear_fold(Fold::When, Sign::Of('\u{f0e7}'), "Search", plain(when), |cx| vec![
                self.gear_turn("search-again", Sign::Of('\u{f021}'), "Auto Search", "Searches again after each change\nOff: press Search or [[Enter]]", p.search_again, Pick::SearchAgain(!p.search_again), cx),
                self.gear_turn("rares-at-once", Sign::Of('\u{f0e7}'), "Instant Rare Search", "A rare searches as soon as you check it", p.rares_at_once, Pick::RaresAtOnce(!p.rares_at_once), cx),
                self.gear_turn("type-adds", Sign::Of('\u{f11c}'), "Type to Search Mods", "", p.type_adds, Pick::TypeAdds(!p.type_adds), cx),
            ], cx))
            .child(self.gear_fold(Fold::Display, Sign::Of('\u{f06e}'), "Display", display, |cx| {
                let mut rows = vec![setting("seller", Sign::Of('\u{f007}'), "Seller Name", "", self.gear_of("seller", vec![who("Off", Seller::No), who("Account", Seller::Account), who("Character", Seller::Character)], cx))];
                if tooltip {
                    rows.push(self.gear_turn("show-tiers", Sign::Of('\u{f012}'), "Mod Tiers", "Shown beside each mod\nOff: only while you hold [[Alt]]", p.tiers_always, Pick::TiersAlways(!p.tiers_always), cx));
                    rows.push(self.gear_turn("roll-percent", Sign::Art(picture(&coin_art("Divine"), 17.)), "Roll Quality", "How good the DPS and defence rolls are\n100%: perfect roll", p.roll_percent, Pick::RollPercent(!p.roll_percent), cx));
                    if poe2 { rows.push(setting("runes-added", orb("Iron Rune", '\u{f005}'), "Rune Preview", "A button beside DPS and defences: what they would be with iron runes in the sockets", switch("runes-added", p.runes_added).debug_selector(|| "runes-added".into())).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.show_or_not(super::runes_in::Shown::Runes, !p.runes_added, cx)))) }
                }
                if poe2 { rows.push(self.gear_turn("show-bonded", Sign::Of('\u{f0c1}'), "Bonded Modifiers", "Shown in item tooltips\nOff: only while you hold [[Alt]]", p.bonded_always, Pick::BondedAlways(!p.bonded_always), cx)) }
                rows.push(self.gear_turn("travel-shuts", Sign::Of('\u{f015}'), "Close on Travel", "Closes the price check when you travel to a hideout", p.travel_shuts, Pick::TravelShuts(!p.travel_shuts), cx));
                rows
            }, cx))
            .child(div().pt(px(7.)).border_t_1().border_color(LINE).flex().items_center().justify_between()
                .child(div().placed("all-settings").debug_selector(|| "all-settings".into()).cursor_pointer().text_color(ACCENT).hover(|s| s.text_color(GOLD_HI)).child("All Price Check Settings").on_click(cx.listener(|this, _, _, cx| { this.frame.shut(); cx.emit(PanelEvent::AllSettings); cx.notify() })))
                .child(div().placed("gear-defaults").debug_selector(|| "gear-defaults".into()).cursor_pointer().text_color(DIM).hover(|s| s.text_color(GOLD_HI)).child("Back to the Defaults").on_click(cx.listener(|this, _, _, cx| this.set_picks(Pick::defaults(), cx)))))
    }
    /// Only what can't be seen in the window: keys, and what the mouse does with one.
    fn gear_tips(&self, body: Div) -> Div {
        let head = |t: &'static str| div().mt(px(6.)).label(px(13.)).text_color(ACCENT).child(t);
        let mouse = |act: Act, word: &'static str| key_cap("").flex().items_center().gap(px(4.)).child(act.sign()).child(word);
        let caps = |keys: &str| keys.split(" + ").map(|k| key_cap(k.to_string())).collect::<Vec<_>>();
        let say = |keys: Vec<Div>, what: &'static str| div().flex().items_center().gap(px(10.)).py(px(4.)).child(div().w(px(118.)).flex().flex_none().gap(px(3.)).children(keys)).child(div().flex_1().min_w_0().text_color(FG).child(what));
        let with = |key: &'static str, m: Div| vec![key_cap(key), m];
        let [none, best] = self.kit.player().tick_keys;
        body.child(head("On a Modifier"))
            .child(say(with("Ctrl", mouse(Act::Click, "Click")), "Search only this modifier"))
            .child(say(with("Alt", mouse(Act::Click, "Click")), "Remove modifier"))
            .child(say(vec![mouse(Act::Right, "Right-click")], "Always select, or never"))
            .child(head("On All of Them"))
            .children(none.map(|k| say(caps(&k), "Deselect all"))).children(best.map(|k| say(caps(&k), "Select the best")))
            .child(say(with("Alt", mouse(Act::Wheel, "Wheel")), "Widen or narrow the rolls"))
            // A pinned check leaves the keyboard to the game.
            .when(!self.pinned && !self.kit.player().type_adds, |d| d.child(say(vec![key_cap("A"), key_cap("\u{2026}"), key_cap("Z")], "Back to the game")))
            .when(self.can_type_to_add() && (self.pinned || self.kit.player().type_adds), |d| d.child(if self.pinned { say(vec![mouse(Act::Click, "Click")], "\u{201c}Add a mod\u{201d}, then type") } else { say(vec![key_cap("A"), key_cap("\u{2026}"), key_cap("Z")], "Type to add a modifier") }))
            .child(say(caps("Ctrl + Z"), "Undo"))
    }
}
