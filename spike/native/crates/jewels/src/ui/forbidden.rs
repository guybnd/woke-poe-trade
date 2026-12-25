//! Forbidden Flame and Flesh's tab (PoE 1): the notables a pair can give your class, poe.ninja's price of each pair,
//! and on a click the cheapest of both on the trade site.
use super::bits::head;
use super::{JewelWindow, Part, U};
use crate::feature::{Do, Pair, Tab};
use crate::forbidden::{self, CLASSES, Cheapest, Jewel, Notable, ONLY_HERE};
use crate::source::{From, Who};
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px};
use woke_base::time::now_ms;
use woke_panel::mod_tip;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{ghost, icon_button, info};
use woke_ui::parts::choose::choose;
use woke_ui::parts::item::{Named, art, check, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::skeleton;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

const ABOUT: &str = "Both jewels must name the same notable, from your class: any of its three ascendancies, or the one notable only these jewels give.\n- Each is **Limited to 1**, so a build has one pair.\n- The **estimate** (~, dim) is poe.ninja's price of both jewels.\n- The magnifier runs two trade searches for the real cheapest pair: Flame, Flesh and the total in gold.\n- The **Flame** and **Flesh** buttons open the price check on that jewel.";
const GOOD: gpui::Rgba = c(0x6cc77a);

#[derive(Default)]
pub struct Forbidden {
    /// A class looked at for one of its notables, until you pick a source or a class yourself.
    class: Option<&'static str>,
    /// What that was when it was opened.
    own: (String, String),
    /// Asked for by the search: taken once the list and your class are known.
    want: Option<String>,
    marked: Option<String>,
}
impl Forbidden { pub fn focus(&mut self, name: Option<&str>) { if let Some(n) = name { self.want = Some(n.into()) } } }

impl JewelWindow {
    pub(super) fn forbidden(&mut self, u: &U, w: &mut Window, cx: &mut Context<Self>) -> Part {
        let entry = &u.s.forbidden;
        let own = (entry["source"].as_str().unwrap_or("pob").to_string(), entry["pickClass"].as_str().unwrap_or("Witch").to_string());
        if own != self.forbidden.own { (self.forbidden.own, self.forbidden.class) = (own, None) }
        // Asked for by the page's search, or by one that is older.
        if let Some(f) = entry["focus"].as_str().filter(|f| !f.is_empty()) { self.forbidden.want = Some(f.into()); u.feature.act(Do::ChangeForbidden(Box::new(|v| v["focus"] = serde_json::Value::Null))) }
        let mut who = Who::of(&u.s, u.b.as_deref(), self.forbidden.class);
        let all = u.s.pairs.get().cloned();
        let mut scroll = false;
        if let (Some(all), Some(name), false) = (&all, &self.forbidden.want, who.reading) {
            if let Some(n) = all.iter().find(|n| n.name == *name) {
                if who.class != Some(n.class) { self.forbidden.class = Some(n.class); who = Who::of(&u.s, u.b.as_deref(), Some(n.class)) }
                (self.forbidden.marked, scroll) = (Some(n.name.clone()), true);
            }
            self.forbidden.want = None;
        }
        let strip = (who.strip.clone(), self.whose(u, w, cx));
        let Some(all) = all else { return Part { strip: Some(strip), body: vec![super::load(u, Tab::Forbidden, u.s.pairs.failed().map(Into::into), 8, true)], ..Part::default() } };
        let (mut body, mut at) = (vec![], None);
        for g in who.class.map(|c| forbidden::groups(&all, c, who.ascendancy.as_deref())).unwrap_or_default() {
            body.push(head().placed(SharedString::from(format!("group-{}", g.group))).pt(px(6.)).child(div().relative().children(word(|| g.group.to_string())).child(g.group.to_string())).when(g.mine, |d| d.child(div().placed("mine").text_color(GOLD_HI).child("•").tooltip(tip("Your class")))).into_any_element());
            for n in g.rows {
                let marked = self.forbidden.marked.as_ref() == Some(&n.name);
                if marked { at = Some(body.len()) }
                body.push(row(n, who.nodes.contains(&n.node), marked, u));
            }
        }
        // A few rows under it in sight too.
        if let Some(at) = at.filter(|_| scroll) { self.scrolls[Tab::Forbidden as usize].scroll_to_item((at + 6).min(body.len() - 1)) }
        Part { strip: Some(strip), body, ..Part::default() }
    }
    /// After the strip's own words: the class, or the way back to yours.
    fn whose(&self, u: &U, _: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let from = From::of(&u.s.forbidden, false);
        let own = u.s.forbidden["pickClass"].as_str().and_then(forbidden::class_of).unwrap_or("Witch");
        let mut out: Vec<AnyElement> = vec![];
        if let Some(class) = self.forbidden.class {
            let to = if from == From::Class { own } else { "Yours" };
            out.push(div().placed("back").flex().flex_none().items_center().gap(px(5.)).text_color(GOLD).cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI)).child(icon('\u{f053}', px(9.))).children(word(|| to)).child(to).tooltip(tip(format!("Back to {}", if to == "Yours" { "yours" } else { to })))
                .on_click(cx.listener(|this, _, _, cx| { this.forbidden.class = None; cx.notify() })).into_any_element());
            out.push(div().placed("class-shown").flex_none().text_color(GOLD_HI).child(class).into_any_element())
        } else if from == From::Class {
            out.push(choose("class", &own, CLASSES.iter().map(|c| (*c, SharedString::from(*c))).collect(), &u.popups, { let f = u.feature.clone(); woke_ui::parts::on(move |c: &'static str, _: &mut Window, _: &mut gpui::App| f.act(Do::ChangeForbidden(Box::new(move |v| v["pickClass"] = c.into())))) }).into_any_element())
        }
        out.push(info("about-pairs", ABOUT).into_any_element());
        out
    }
    /// The mouse's back button: from a class you looked at to yours.
    pub(super) fn back(&mut self, cx: &mut Context<Self>) -> bool {
        let looking = self.state().is_some_and(|s| Tab::shown(&s.tool, s.poe2) == Tab::Forbidden) && self.forbidden.class.take().is_some();
        if looking { cx.notify() }
        looking
    }
}
fn row(n: &Notable, has: bool, marked: bool, u: &U) -> AnyElement {
    let id = |what: &str| SharedString::from(format!("{what}-{}", n.name));
    let money = |chaos: f64| u.s.rates.format(chaos, woke_net::prices::units::Show::Auto, false);
    let text = if n.stats.is_empty() { if n.group == "Ascendant" { format!("The Ascendant's {} node.", n.name) } else { "No stats in the tree data.".into() } } else { n.stats.join("\n") };
    let mut notes = vec![if n.group == ONLY_HERE { format!("Only Forbidden jewels give it. {} jewels only.", n.class) } else { format!("{} notable. {} jewels only.", n.group, n.class) }];
    if has { notes.push("Your tree already has it.".into()) }
    let now = u.s.pair(n.node, now_ms());
    let busy = matches!(now, Some(Pair::Busy));
    let ask = { let (f, n) = (u.feature.clone(), n.clone()); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| { cx.stop_propagation(); f.act(Do::Pair(n.clone())) } };
    let one = |j: Jewel, c: &Cheapest| {
        let (text, title) = match (c.chaos, c.listings) { (Some(p), _) => (money(p), money(p)), (None, 0) => ("-".into(), "none listed".into()), (None, l) => ("?".into(), format!("{l} listed, no price")) };
        [tipped(div().placed(id(&format!("art-{}", j.name()))).flex_none(), Named::new(j.name())).child(art(&Named::new(j.name()), 16., '\u{f3a5}')).into_any_element(),
            div().placed(id(&format!("of-{}", j.name()))).flex_none().text_color(DIM).child(window_price(&text, 12., false)).tooltip(tip(title)).into_any_element()]
    };
    let price = div().placed(id("price")).flex().flex_none().items_center().justify_end().gap(px(4.)).w(wide(216.)).body(SM).whitespace_nowrap().overflow_hidden().map(|d| match now {
        Some(Pair::Is { flame, flesh, .. }) => d.children(one(Jewel::Flame, flame)).children(one(Jewel::Flesh, flesh)).children(now.and_then(Pair::total).map(|t| div().placed(id("total")).flex_none().ml(px(4.)).text_color(GOLD_HI).child(window_price(&money(t), 12., false)))),
        Some(Pair::Busy) => d.child(div().placed(id("busy")).w(px(130.)).child(skeleton(id("asking"), 1))),
        Some(Pair::Failed(e)) => d.text_color(BAD_FG).child(div().placed(id("failed")).flex().items_center().gap(px(4.)).child(icon('\u{f06a}', XS)).child("failed").tooltip(tip(e.clone()))).child(ghost(id("retry")).child(icon('\u{f01e}', XS)).tooltip(tip("Try again")).on_click(ask.clone())),
        None => d.children(u.s.estimates.get(&n.name).map(|e| div().placed(id("estimate")).flex().text_color(DIM).child("~").child(window_price(&money(*e), 12., false)).tooltip(tip("poe.ninja's price of both jewels")))),
    });
    let jewel = |j: Jewel| {
        let copied = n.text(j);
        tipped(div().placed(id(j.name())).flex().flex_none().items_center().justify_center().size(tall(24.)).rounded(px(2.)).bg(ca(0xffffff, 0.06)).cursor_pointer().reach().hover(|s| s.bg(ACCENT_SOFT)), Named::new(j.name())).child(art(&Named::new(j.name()), 18., '\u{f3a5}'))
            .on_click(move |e, w, cx| { cx.stop_propagation(); check(&copied, None, e.position(), w, cx); })
    };
    let find = icon_button(id("ask"), '\u{f688}', "Price: two trade searches for the cheapest Forbidden Flame and Forbidden Flesh with this notable").text_color(GOLD).map(|d| if busy { d.opacity(0.4).cursor_default() } else { d.on_click(ask) });
    div().placed(id("pair")).relative().flex().flex_none().items_center().gap(px(8.)).h(tall(27.)).px(px(4.)).border_b_1().border_color(LINE_SOFT).body(SM).hover(|s| s.bg(WELL)).when(marked, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(GOLD_HI)))
        .child(div().placed(id("name")).relative().flex().flex_1().min_w_0().items_center().gap(px(5.)).when(has, |d| d.opacity(0.6)).tooltip(mod_tip(n.name.clone(), &text, notes))
            .when(has, |d| d.child(icon('\u{f00c}', px(10.)).text_color(GOOD))).child(div().relative().min_w_0().truncate().children(word(|| n.name.clone())).child(n.name.clone())))
        .child(price).child(div().flex().flex_none().items_center().gap(px(2.)).child(find).child(jewel(Jewel::Flame)).child(jewel(Jewel::Flesh))).into_any_element()
}
