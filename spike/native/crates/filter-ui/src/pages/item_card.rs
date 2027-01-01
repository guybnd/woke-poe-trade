//! One item's card (CurrencyCard.vue): what a change covers, where the item
//! lands and why, its price, the ruler with its needles, its switches and look,
//! and what a unique base can be. Opens under a clicked row.
use woke_ui::places::Placed as _;
use super::{PageCx, can_be, card_ruler, priced, uniques};
use crate::answer::{Drag, Layer, answer};
use crate::edit::{self, Ruler, Scope, Show};
use crate::facts::price_tag;
use crate::names;
use crate::parts::bits::{NONE, Spot, css, empty, game_colour, glyph, icon_button, info};
use crate::parts::drag::held;
use crate::parts::item::picture;
use crate::parts::label::label;
use crate::parts::number::shown;
use crate::parts::popup::{Entry, item, menu, opener};
use crate::parts::state_chip::{Choice, MODES, state_chip};
use crate::parts::style_editor::{Edits, Reach, StyleEditor, style_editor};
use crate::parts::{On, on};
use crate::price::grouped;
use crate::look::*;
use gpui::{AnyElement, AnyView, App, Context, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use std::rc::Rc;
use woke_loot::cats::{Cat, Kind, Mode};
use woke_loot::currency::{Currency, ItemEdit, STEP_NAMES};
use woke_loot::js;
use woke_loot::levelling;
use woke_loot::look::{full, rarity_text};
use woke_loot::rows::{Row, map_tier};
use woke_loot::steps::pile_worth;
use woke_loot::style::Patch;
use woke_ui::widgets::tip;

const fn at(step: u8, label: &'static str, says: &'static str) -> Choice<Show> { Choice { value: Show::At(step), label, says, ink: UP, sign: '\u{f06e}' } }
static ITEM: [Choice<Show>; 8] = [
    Choice { value: Show::Off, label: MODES[0].label, says: MODES[0].says, ink: DOWN, sign: MODES[0].sign },
    Choice { value: Show::Auto, label: MODES[1].label, says: MODES[1].says, ink: GOLD, sign: MODES[1].sign },
    Choice { value: Show::Always, label: MODES[2].label, says: MODES[2].says, ink: UP, sign: MODES[2].sign },
    at(1, "Always show · Small", "Always looks Small, whatever the price."), at(2, "Always show · Normal", "Always looks Normal, whatever the price."),
    at(3, "Always show · Decent", "Always looks Decent, whatever the price."), at(4, "Always show · Big", "Always looks Big, whatever the price."), at(5, "Always show · Tink", "Always looks Tink, whatever the price."),
];
const MODE_HELP: &str = "What this level does with the item:\n- **By price estimate**: its price picks the step on the ruler.\n- **Always show**: at least Small, whatever the price, or at a step you pick.\n- **Always hide**: never shows in maps.";
const PRICE_HELP: &str = "The price the filter uses: poe.ninja's, yours if you set one, or a guess when nobody lists it.\n- A stack counts for more than one, up to a full stack.\n- [[Click]] it to type your own; ↺ goes back.\n- The bias changes what it counts as.";
const LEVEL_HELP: &str = "The rule path: All Loot › page › section › item. The highlighted level is what your changes cover; a dot marks a level that is Custom.\n- [[Click]] the section to change every item in it, and the item to come back down.";
const BIAS_HELP: &str = "Price bias: drag the needle on the ruler, and the item counts as that price, so it shows louder or quieter.\n- The % is the share of its real price it counts at (20% to 300%). 100% changes nothing.\n- It covers the level lit in the rule path. The item's and its section's biases add up.";
const RULER_HELP: &str = "The steps, each as wide as its price range and drawn in its label look; each step's price is under where it starts.\n- The bright needle is a full stack, the faint one a single item.\n- [[Drag]] the needle to set the price bias; a dashed mark keeps where it sat at 100%.";
const FLAGS_HELP: &str = "Each icon is lit when it's set; hover one for what it does.\n- **Levelling**: shows as at least Normal below maps.\n- **Stack floor**: a stack this big or more always shows.\n- **Collecting** (cards): every stack shows as at least Normal.\n- **Custom look**: the item's own size, colours, sound, beam and map icon.";
const TIER_HELP: &str = "Normal maps from this tier up show; lower ones hide (Loot › Maps).\n- [[Click]] a tier, or [[Left]] [[Right]], to move it.\n- The gold ring is the map you checked.\n- A tier set to Always show or Always hide on its own row wins over it.";
const NO_PRICE: &str = "No price: a filter can't see which implicit or mods a jewel has, so it shows at a set step";

/// Always, or not, below maps; the list's own answer leaves no entry.
pub fn set_levelling(c: &mut Currency, name: &str, to: bool, listed: bool) {
    let key = format!("lv:{name}");
    c.cat_mode.shift_remove(key.as_str());
    if to != listed { c.cat_mode.insert(key.as_str().into(), i32::from(to).into()); }
}
/// What each part of the label says, over it on hover (LabelParts.vue).
#[derive(Clone)]
struct Parts(Vec<(&'static str, Rgba, String)>);
impl Render for Parts {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(4.)).max_w(px(352.)).px(px(8.)).py(px(6.)).bg(c(0x15120e)).border_1().border_color(LINE).rounded(px(2.)).body(XS).text_color(FG)
            .children(self.0.iter().map(|(kind, ink, text)| {
                let mark = match *kind {
                    "ground" => div().size(px(10.)).rounded(px(2.)).bg(*ink),
                    "edge" => div().size(px(10.)).rounded(px(2.)).border_2().border_color(*ink),
                    "text" => div().font_weight(gpui::FontWeight::BOLD).text_color(*ink).child("A"),
                    sign => div().text_color(*ink).child(sign),
                };
                div().flex().flex_none().items_center().gap(px(4.)).px(px(6.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.25)).whitespace_nowrap().child(mark).child(text.clone())
            }))
    }
}

/// An icon that is lit when it's set.
fn flag(id: &'static str, sign: char, lit: bool, title: String) -> Stateful<gpui::Div> {
    div().placed(id).flex().flex_none().items_center().justify_center().gap(px(3.)).min_w(px(22.)).h(woke_ui::look::tall(20.)).px(px(4.)).border_1().rounded(px(2.)).body(XS).cursor_pointer().tooltip(tip(title)).child(icon(sign, XS))
        .map(|d| if lit { d.border_color(ACCENT).text_color(GOLD_HI).bg(ACCENT_SOFT) } else { d.border_color(LINE).text_color(FAINT).hover(|s| s.text_color(FG)) })
}

/// Under its row on the Loot tab: the answer is for one of it, and the bright
/// needle is a full stack.
pub fn card(p: &PageCx, r: &Row, window: &mut Window, cx: &mut App) -> AnyElement {
    div().ml(px(26.)).mt(px(2.)).mb(px(6.)).px(px(8.)).py(px(6.)).border_l_2().border_color(ACCENT).bg(PANEL_2).child(body(p, r, window, cx)).into_any_element()
}
fn body(p: &PageCx, r: &Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let key = |k: &str| SharedString::from(format!("card-{k}-{}", r.name));
    let sec_level = window.use_keyed_state(key("level"), cx, |_, _| false);
    let look_open = window.use_keyed_state(key("look"), cx, |_, _| false);
    let drag = held(key("drag"), window, cx);
    let (by_sec, open, drag_pct) = (*sec_level.read(cx), *look_open.read(cx), drag.read(cx).value(0));
    let f = p.filter.read(cx);
    let Some(eff) = f.eff() else { return empty("").into_any_element() };
    let (own, rates, poe2, coin) = (f.currency().clone(), f.rates(), f.poe2(), picture(f, r.bt.as_deref().unwrap_or(&r.name), 20.));
    let a = answer(&eff, &rates, r, 1., Drag { pct: drag_pct, section: by_sec });
    let c_ = &own;
    let (cat, name) = (r.cat, r.name.clone());
    let kind = cat.kind();
    let e = a.edit.clone();
    let (sec, mode, says, fixed, normal_map, item_pct, sec_pct, base, mult, starts, stacks, floor_at, step, pile_step, faint, off_who) =
        (a.section, a.mode, a.says, a.fixed, a.normal_map, a.item_pct, a.sec_pct, a.base, a.mult, a.starts, a.stacks, a.floor_at, a.shown, a.pile_step, a.faint, a.off_who);
    let custom = e != ItemEdit::default();
    // Every change of the item goes through here.
    let put = { let (filter, name) = (p.filter.clone(), name.clone()); move |change: &dyn Fn(&mut ItemEdit), cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| { let mut e = c.items.get(&name).cloned().unwrap_or_default(); change(&mut e); edit::set_item(&mut c.items, &name, Some(e)) })) };

    let decent = eff.from[1];
    let stackable = r.full > 1. && e.step.is_none();
    let pile = r.full;
    let two = stackable && pile > 1.;
    // A bias counts on the level it's set on; a section's moves from where its steps are now.
    let worth: card_ruler::Worth = {
        let full = r.full;
        Rc::new(move |pct, n| pile_worth(base * if by_sec { item_pct / 100. * pct / sec_pct } else { pct / 100. }, full, n.clamp(1., full.max(1.)), decent))
    };
    let saved_pct = if by_sec { sec_pct } else { item_pct };
    let pct = drag_pct.unwrap_or(saved_pct);
    let settled = eff.step_of(r, 1.);
    let ruler = Ruler::new(&eff, Scope::Section(cat));
    let listed = f.ctx().is_some_and(|cx| { let mut c = c_.clone(); c.cat_mode.shift_remove(format!("lv:{name}").as_str()); levelling::currency_of(&cx, &c, &name).is_some() });
    let level_on = f.ctx().is_some_and(|cx| levelling::currency_of(&cx, c_, &name).is_some());
    let in_look = |s: u8, cat| full(s.max(1), cat, c_, r.conds.as_deref(), Some(&name), s == 0);
    // A base that can be a cheap unique too wears another section's look at Big.
    let look_cat = |s: u8| if s == 4 && a.unsure.is_some() && cat != Cat::Uniqchase { Cat::Uniqvar } else { cat };
    let look = |s: u8| in_look(s, look_cat(s));
    let text = |v: f64| rates.text(v, Some(&name));

    // The rule path, a dot where a level is Custom.
    let crumb = |id: &'static str, words: String, lit: bool, dot: bool| div().placed(id).flex().items_center().max_w(px(256.)).px(px(7.)).py(px(1.)).rounded(px(2.)).border_1().border_color(if lit { ACCENT } else { NONE }).text_color(if lit { FG } else { GOLD }).when(lit, |d| d.bg(ACCENT_SOFT).semibold()).when(!lit, |d| d.cursor_pointer().hover(|s| s.border_color(ACCENT)))
        .child(div().truncate().child(words)).when(dot, |d| d.child(div().flex_none().ml(px(5.)).size(px(6.)).rounded_full().bg(ACCENT)));
    let still = |id: &'static str| div().placed(id).flex().flex_none().items_center().gap(px(4.)).px(px(7.)).py(px(1.)).rounded(px(2.)).border_1().border_dashed().border_color(LINE).text_color(DIM);
    let to = |sec: bool| { let l = sec_level.clone(); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| l.update(cx, |l, cx| { *l = sec; cx.notify() }) };
    let sep = || div().text_color(FAINT).child("›");
    let sec_custom = edit::is_custom(c_, Scope::Section(cat)) || mode != cat.mode() || c_.cats.contains_key(cat.as_str());
    let page_custom = c_.off_by.get(kind.as_str()).is_some_and(|l| !l.is_empty()) || c_.rulers.contains_key(kind.as_str());
    let page = names::short_name(kind);
    let is_custom = |on: bool| if on { " (Custom)" } else { "" };
    let path = div().flex().flex_wrap().items_center().gap(px(4.)).body(SM)
        .child(still("all").child(icon('\u{f023}', px(9.))).child("All Loot").tooltip(tip("All Loot: its steps and Strictness change on the Loot tab")))
        .when(page != sec || page_custom, |d| d.child(sep()).child(still("page").child(page).when(page_custom, |d| d.child(div().size(px(6.)).rounded_full().bg(ACCENT))).tooltip(tip(format!("{page}: its steps change on the Loot tab{}", is_custom(page_custom))))))
        .child(sep()).child(crumb("sec", sec.into(), by_sec, sec_custom).tooltip(tip(format!("Change every item in {sec}{}", is_custom(sec_custom)))).on_click(to(true)))
        .child(sep()).child(crumb("item", name.to_string(), !by_sec, custom).tooltip(tip(format!("Change just {name}{}", is_custom(custom)))).on_click(to(false))).child(info("level-help", LEVEL_HELP));

    let chip = if by_sec {
        let filter = p.filter.clone();
        state_chip("show-sec", "Show it", Some(mode), &MODES, mode != cat.mode(), &p.popups, on(move |m, _, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_mode(c, cat, m)))))
    } else {
        let now = edit::own_show(&e).unwrap_or(match mode { Mode::Off => Show::Off, Mode::Auto => Show::Auto, Mode::Always => Show::Always });
        let put = put.clone();
        state_chip("show-item", "Show it", Some(now), &ITEM, now != Show::Auto, &p.popups, on(move |to, _, cx: &mut App| put(&|e| edit::set_show(e, to, mode), cx)))
    };
    let price_text = if r.none && e.price.is_none() { "no price".to_string() } else { text(base) };
    let parts = Parts(if step == 0 { vec![("ground", NONE, "Hidden".into())] } else {
        let l = look(step);
        let by_rarity = step < 5 && rarity_text(look_cat(step), c_) && e.look.as_ref().is_none_or(|l| l.text.is_none());
        let mut v = vec![("ground", l.background.as_ref().map_or(NONE, css), format!("{} · {price_text}", STEP_NAMES[step as usize])), ("edge", l.border.as_ref().and_then(|b| b.as_ref()).map_or(NONE, css), sec.to_string()),
            ("text", l.text.as_ref().map_or(FG, css), if by_rarity { "its rarity".into() } else { sec.to_string() })];
        if let Some(Some(i)) = &l.icon { v.push((glyph(&i.shape), game_colour(&i.color), format!("{} {}", i.color, i.shape.to_lowercase()))) }
        v
    });
    let all_help = (a.layer == Layer::All && step == 0 && a.verdict == "Hidden").then(|| info("all-help", &if pile_step != 0 { format!("Its worth lands on a step {off_who} turns off. Turn that step on in the Loot tab, or set this item to Always show.") } else { "Its worth is under Small. Raise its price or bias, lower the steps in the Loot tab, or set this item to Always show.".into() }));
    let answer = {
        let up = step > 0 || a.verdict == "Faint";
        div().placed("verdict").border_b_1().border_dashed().border_color(if up { UP } else { DOWN }).label(LG).text_color(if up { UP } else { DOWN }).child(a.verdict.clone()).children(woke_ui::places::word(|| format!("verdict: {}", a.verdict)))
            .tooltip(tip(format!("{}Set by {}.", if a.why.is_empty() { String::new() } else { format!("{}. ", a.why) }, a.decides)))
    };
    let price = if fixed.is_some() { div().placed("no-price").text_color(FAINT).child("no price").tooltip(tip(NO_PRICE)).into_any_element() } else {
        let unit = rates.label(base, Some(&name));
        // Three figures to type over; left as they are they change nothing.
        let typed = js::precision(rates.to(base, unit), 3);
        let (set, priced) = (put.clone(), name.clone());
        let words = if r.none && e.price.is_none() { "no price".to_string() } else { format!("~{} {}", text(base), if r.pool.as_ref().is_some_and(|p| !p.uniques.is_empty()) { "avg" } else { "each" }) };
        let input = shown(format!("price-{name}"), words, typed, on(move |v: f64, _, cx: &mut App| if v > 0. && v != typed { let v = rates.from(v, unit).clamp(0.0001, 1e7); set(&|e| edit::set_price(e, v, rates.unit(v, Some(&priced))), cx) }), window, cx);
        div().placed("price").flex().items_center().gap(px(4.)).border_b_1().border_dashed().border_color(ACCENT).child(input).child(div().text_color(ACCENT).child(icon('\u{f304}', px(9.)))).tooltip(tip("Type your own price")).into_any_element()
    };
    let counted = r.pool.as_ref().map_or(0, |p| p.uniques.iter().filter(|u| u.counted).count());
    let from: String = if fixed.is_some() { String::new() } else if e.price.is_some() { "yours".into() } else if counted > 0 { format!("of {counted} unique{}", if counted == 1 { "" } else { "s" }) } else if r.none { "not on poe.ninja".into() }
        else if r.why.is_some() { "base price".into() } else { price_tag(r, false, &rates).filter(|t| t != "est.").unwrap_or_else(|| if r.est { "a guess".into() } else { "poe.ninja".into() }) };
    let back = e.price.map(|_| { let put = put.clone(); div().placed("price-back").body(XS).text_color(GOLD).cursor_pointer().hover(|s| s.underline()).child(if r.est { "↺ guess" } else { "↺ poe.ninja" }).on_click(move |_, _, cx| put(&|e| (e.price, e.price_in) = (None, None), cx)) });
    let top = div().flex().flex_wrap().items_center().gap(px(10.)).child(coin).child(div().flex().items_center().gap(px(4.)).child(chip).child(info("mode", MODE_HELP)))
        .child(div().placed("label").child(label(name.to_string(), &look(step), 0.6, step == 0)).tooltip(move |_, cx| -> AnyView { let p = parts.clone(); cx.new(|_| p).into() }))
        .child(div().flex().items_center().gap(px(5.)).child(answer).children(all_help)).child(div().flex_1())
        .child(div().flex().items_center().gap(px(5.)).body(SM).child(price).child(div().body(XS).text_color(FAINT).child(from)).children(back).child(info("price-help", PRICE_HELP)));

    // The needle sets the bias of the level the path is on.
    let bias_on = e.step.is_none() && fixed.is_none() && mode != Mode::Off && if by_sec { !c_.rulers.contains_key(cat.as_str()) } else { says == Mode::Auto };
    let set_bias: On<f64> = { let (put, filter) = (put.clone(), p.filter.clone()); on(move |n: f64, _, cx: &mut App| if n == saved_pct { } else if by_sec { filter.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_bias(c, cat, n))) } else { put(&|e| e.mult = (n != 100.).then_some(n / 100.), cx) }) };
    let mut can_be_rows = r.pool.as_ref().map(|p| can_be::rows(&p.uniques, base * mult, mult, &|v| a.step_at(v))).unwrap_or_default();
    if a.unsure.is_some() { for x in can_be_rows.iter_mut().filter(|x| x.of.is_none()) { x.step = step } }
    let ruler_part = (says != Mode::Off && !normal_map).then(|| {
        let min = |at: f64| (1..=r.full.max(1.) as u32).map(f64::from).find(|n| worth(pct, *n) >= at);
        let from = if drag_pct.is_some() { std::array::from_fn(|i| min(starts[i].max(floor_at))) } else { stacks };
        let none = e.step.is_some();
        let piles = if none { vec![] } else if !two { vec![card_ruler::Pile { n: 1., bright: true }] } else { vec![card_ruler::Pile { n: 1., bright: false }, card_ruler::Pile { n: pile, bright: true }] };
        let art = { let (filter, bt, name) = (p.filter.clone(), r.bt.clone(), name.clone()); Rc::new(move |n: &str, cx: &App| picture(filter.read(cx), if n == name.as_str() { bt.as_deref().unwrap_or(n) } else { n }, 16.)) };
        card_ruler::Opts {
            id: key("ruler"), name: name.to_string().into(), looks: std::array::from_fn(|s| look(s as u8)), from, shown: step, faint, stackable, avg: !stackable && r.pool.as_ref().is_some_and(|p| !p.uniques.is_empty()),
            rates, worth: worth.clone(), piles, pct, ghost: (!none && (mult - 1.).abs() > 1e-9).then(|| pile_worth(base, r.full, pile, decent)), picture: art, drag: bias_on.then(|| set_bias.clone()),
        }
    });

    let lv = matches!(kind, Kind::Currency | Kind::Fragments | Kind::Cards).then(|| {
        let (filter, item) = (p.filter.clone(), name.clone());
        flag("levelling", '\u{f4d8}', level_on, format!("Levelling: {name} shows as at least {} below maps{}", if poe2 { "Small" } else { "Normal" }, if level_on { "" } else { "\n[[Click]] to set" }))
            .on_click(move |_, _, cx| filter.update(cx, |f, cx| f.edit_currency(cx, |c| set_levelling(c, &item, !level_on, listed))))
    });
    let spot = Spot::default();
    let floor = e.supply.filter(|n| *n > 1.);
    let floors = (r.full > 1.).then(|| {
        let (put, full) = (put.clone(), r.full);
        let draw = move |pop: &gpui::Entity<crate::parts::popup::Popups>| {
            let go = |n: Option<f64>| -> On<()> { let put = put.clone(); on(move |(), _: &mut Window, cx: &mut App| put(&|e| e.supply = n.or(e.supply.filter(|s| *s == 1.)), cx)) };
            let mut all = vec![Entry::Head("Always Shows From".into()), item("Off", go(None)).checked(floor.is_none()).into()];
            all.extend(edit::floors(full).into_iter().map(|n| Entry::from(item(if n == full { format!("{} (a Full Stack)", grouped(n)) } else { format!("{}+", grouped(n)) }, go(Some(n))).checked(floor == Some(n)))));
            menu(pop, all)
        };
        let title = floor.map_or("Always show it from a stack size".to_string(), |n| format!("Always shows from {}: a stack this big shows as at least Small", grouped(n)));
        flag("floor", '\u{f5fd}', floor.is_some(), title).relative().child(spot.mark()).children(floor.map(|n| format!("{}+", grouped(n)))).on_click(opener(&spot, &p.popups, format!("floor-{name}"), draw))
    });
    let star = (kind == Kind::Cards).then(|| {
        let (filter, item) = (p.filter.clone(), name.clone());
        flag("collect", '\u{f005}', e.min.is_some(), format!("Collecting: every stack shows as at least Normal{}", if e.min.is_some() { "" } else { "\n[[Click]] to set" }))
            .on_click(move |_, _, cx| filter.update(cx, |f, cx| f.edit_currency(cx, |c| uniques::collect(c, &item))))
    });
    let has_look = if by_sec { edit::look_set(c_, cat) } else { e.look.is_some() };
    let who = if by_sec { sec.to_string() } else { name.to_string() };
    let palette = (!(normal_map && by_sec)).then(|| flag("look", '\u{f53f}', has_look, if has_look { format!("Custom look: {who} has its own look\n[[Click]] to change it") } else { format!("Custom look: {who} looks like its step{}\n[[Click]] to give it its own", if by_sec { "s" } else { "" }) })
        .on_click({ let l = look_open.clone(); move |_, _, cx| l.update(cx, |l, cx| { *l = !*l; cx.notify() }) }));
    let reset = {
        let put = put.clone();
        icon_button("reset", '\u{f0e2}', "Let the price decide again: clears your Show it, price, price bias, stack floor and look").when(!custom, |d| d.opacity(0.4).cursor_default()).when(custom, |d| d.on_click(move |_, _, cx| put(&|e| *e = ItemEdit::default(), cx)))
    };
    let bias_part = bias_on.then(|| {
        let moved = pct != 100.;
        let set = set_bias.clone();
        div().flex().items_center().gap(px(6.)).child(div().placed("bias").flex().flex_none().items_center().gap(px(4.)).px(px(6.)).border_1().border_color(if moved { ACCENT } else { LINE }).rounded(px(2.)).body(XS).text_color(if moved { GOLD } else { DIM }).whitespace_nowrap()
            .child("↔ Price bias").child(div().text_color(if moved { GOLD_HI } else { FG }).child(format!("{}%", js::num(pct))))
            .tooltip(tip(format!("Price bias: {} counts at {}% of its price{}\n[[Drag]] the needle to change it", if by_sec { format!("every item in {sec}") } else { name.to_string() }, js::num(pct), is_custom(moved))))
            .when(moved, |d| d.child(div().placed("none").text_color(GOLD).cursor_pointer().child(icon('\u{f0e2}', px(9.))).tooltip(tip("Back to 100%")).on_click(move |_, w, cx| set(100., w, cx)))))
            .child(info("bias-help", BIAS_HELP))
    });
    let flags = div().flex().flex_wrap().items_center().gap(px(6.)).children(lv).children(floors).children(star).children(palette).child(info("flags-help", FLAGS_HELP)).child(div().flex_1()).child(reset).children(bias_part);

    // The section's look is drawn at the item's step, but never Tink or hidden.
    let sec_step = settled.clamp(1, 4);
    let look_part = (open && !(by_sec && normal_map)).then(|| if by_sec {
        let mut plain = c_.clone();
        plain.cats.shift_remove(cat.as_str());
        let base = full(sec_step, cat, &plain, r.conds.as_deref(), Some(&name), false);
        let (patch, reset) = (p.filter.clone(), p.filter.clone());
        let reach = Reach { says: format!("every item in {sec}").into(), back_to: edit::look_back_to(c_, cat).into(), custom: has_look, reset: on(move |(), _: &mut Window, cx: &mut App| reset.update(cx, |f, cx| f.edit_currency(cx, |c| edit::reset_look(c, cat)))) };
        (StyleEditor { base, drawn: Some(in_look(sec_step, cat)), reach: Some(reach), ..StyleEditor::new(Edits::Section, format!("card-look-{}", cat.as_str()), name.to_string(), edit::section_look(c_, cat, in_look(sec_step, cat))) },
            on(move |to: Patch, _: &mut Window, cx: &mut App| patch.update(cx, |f, cx| f.edit_currency(cx, |c| edit::patch_look(c, cat, Some(&to))))))
    } else {
        let mut none = c_.clone();
        if let Some(i) = none.items.get_mut(&name) { i.look = None }
        let base = full(settled.max(1), look_cat(settled), &none, r.conds.as_deref(), Some(&name), false);
        let (patch, reset) = (put.clone(), put.clone());
        let reach = Reach { says: format!("{name} only").into(), back_to: "its step's look".into(), custom: has_look, reset: on(move |(), _: &mut Window, cx: &mut App| reset(&|e| e.look = None, cx)) };
        (StyleEditor { base: base.clone(), reach: Some(reach), ..StyleEditor::new(Edits::Item, format!("card-look-{name}"), name.to_string(), base.under(&e.look.clone().unwrap_or_default())) },
            on(move |to: Patch, _: &mut Window, cx: &mut App| patch(&|e| e.look = Some(e.look.clone().unwrap_or_default().under(&to)), cx)))
    });
    let tiers = normal_map.then(|| (own.map_from, map_tier(&name), own.map_normal.is_some()));

    let ruler_part = ruler_part.map(|o| div().flex().items_start().gap(px(6.)).child(card_ruler::view(o, &ruler, &drag, window, cx)).child(div().pt(px(24.)).child(info("ruler-help", RULER_HELP))));
    let look_part = look_part.map(|(e, set)| div().px(px(8.)).py(px(6.)).border_1().border_color(ACCENT).rounded(px(2.)).bg(PANEL_2).child(style_editor(e, &p.filter, &p.popups, set, on(|_, _, _| ()), window, cx)));
    let can_be_part = (!can_be_rows.is_empty()).then(|| can_be::list(p, can_be_rows, &rates, window, cx));
    let map_part = tiers.map(|(from, mine, dead)| div().flex().flex_col().gap(px(8.)).child(div().flex().items_center().gap(px(8.)).child(div().text_color(DIM).child("Normal Maps")).child(priced::normal_maps("card-normal-maps", p, cx))).child(map_tiers(p, from, mine, dead)));
    div().placed(key("body")).flex().flex_col().gap(px(8.)).body(SM).text_color(FG).child(path).child(top).children(ruler_part).child(flags).children(look_part).children(can_be_part).children(map_part).into_any_element()
}

/// The tier plain maps show from (MapTierSlider.vue). `mine`: the item's tier.
fn map_tiers(p: &PageCx, from: i64, mine: Option<i64>, dead: bool) -> AnyElement {
    let cells = (1..=16i64).map(|t| {
        let filter = p.filter.clone();
        let title = if dead { "By price estimate: the price decides, not the tier".to_string() } else if t == from { format!("Normal maps show from tier {t}") } else { format!("Show normal maps from tier {t}") };
        div().placed(("tier", t as usize)).flex().flex_none().items_center().justify_center().min_w(px(20.)).h(woke_ui::look::tall(20.)).px(px(2.)).border_1().border_color(LINE).body(XS)
            .map(|d| if t < from { d.bg(c(0x2a2620)).text_color(FAINT) } else { d.bg(c(0xe8e8e8)).text_color(c(0x111111)) })
            .when(mine == Some(t), |d| d.shadow(vec![shadow(0., 0., 0., 2., ACCENT, false)])).tooltip(tip(title))
            .when(!dead, |d| d.cursor_pointer().on_click(move |_, _, cx| if t != from { filter.update(cx, |f, cx| f.edit_currency(cx, |c| c.map_from = t)) }))
    });
    let words = match from { ..=1 => "every tier".to_string(), 17.. => "none".into(), n => format!("tier {n}") };
    div().flex().flex_wrap().items_center().gap(px(8.)).when(dead, |d| d.opacity(0.45)).child(div().text_color(DIM).child("From Tier")).child(div().flex().gap(px(2.)).children(cells)).child(words).child(info("tier-help", TIER_HELP)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::tuning::Game;
    #[test]
    fn levelling_keeps_only_what_differs() {
        let mut c = Currency::defaults(Game::Poe1);
        set_levelling(&mut c, "Chaos Orb", false, true);
        assert_eq!(c.switch("lv:Chaos Orb"), Some(0.));
        set_levelling(&mut c, "Chaos Orb", true, true);
        assert_eq!(c.switch("lv:Chaos Orb"), None);
        set_levelling(&mut c, "Mirror Shard", true, false);
        assert_eq!(c.switch("lv:Mirror Shard"), Some(1.));
    }
}
