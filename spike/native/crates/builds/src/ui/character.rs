//! The Character tab: the build against what you wear, socket and have
//! allocated (CharacterTab.vue, CharacterTabPoe2.vue and CharDiffRows.vue).
use woke_ui::parts::moves::Folds as _;
use super::BuildsWindow;
use super::bits::{caps, caps_row, dim, small};
use super::gear::{price, price_range};
use super::gems::How;
use super::whole::ink;
use crate::character::{Fit, GemRow, Upgrade};
use crate::defences::{ATTRIBUTES, CAP, RESISTS};
use crate::feature::{Against, Defences, Do, Shown};
use crate::open::Open;
use crate::passives::Node;
use gpui::{AnyElement, App, Context, Div, Rgba, SharedString, Window, div, prelude::*, px};
use serde_json::json;
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_net::prices::units::ago_phrase;
use woke_pob::item::Item;
use woke_pob::model::slot_label;
use woke_ui::parts::choose::choose;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, tip};

const INKS: [u32; 4] = [0xd9543f, 0x6a9fd8, 0xffd700, 0xd02090];
/// This many notables are named, the rest are counted.
const NAMED: usize = 8;

/// One side of the resists and attributes: its words, its colour and what it says on hover.
struct Side { res: Vec<(String, Rgba, Option<String>)>, attr: [f64; 3] }
fn tone(n: usize, v: f64, max: f64) -> Rgba { if v >= max { UP } else if n == 3 && v >= 0. { DIM } else { DOWN } }

impl BuildsWindow {
    pub(super) fn character(&mut self, s: &Shown, o: &Open, cx: &mut Context<Self>) -> AnyElement {
        let c = &s.character;
        let who = match (&c.read, &c.import) {
            (Some(r), _) if !s.poe2 => Some((format!("{} · {}{}", r.name, r.class, r.level.map_or(String::new(), |l| format!(" {l}"))), format!(" · read {}", ago_phrase(Some(r.read_at), now_ms() as f64)), None)),
            (_, Some(i)) if s.poe2 => {
                let d = &i.d;
                let class = if d.summary.ascend_class_name.is_empty() { &d.summary.class_name } else { &d.summary.ascend_class_name };
                Some((format!("{} · {class}{}", if s.me.name.is_empty() { &i.name } else { &s.me.name }, d.summary.level.map_or(String::new(), |l| format!(" {l}"))), format!(" · PoB import {}", ago_phrase(Some(i.mtime), now_ms() as f64)), Some(format!("{} in your PoB builds folder", i.rel))))
            }
            _ => None,
        };
        let there = who.is_some();
        let head = match who {
            Some((name, when, says)) => div().flex().min_w_0().items_baseline().child(div().placed("who").min_w_0().truncate().child(name)).child(small(when).id("when").min_w_0().truncate().map(|mut d| { d.style().flex_shrink = Some(1000.); d }).when_some(says, |d, t| d.tooltip(tip(t)))),
            None => div().text_color(DIM).child(if s.poe2 {
                if c.pending || !c.looked { "Looking for your character's PoB import…".into() } else if s.me.name.is_empty() { "No PoB import of a character yet.".into() } else { format!("No PoB import of {} yet.", s.me.name) }
            } else if c.pending { "Reading your character…".into() } else { "Your character hasn't been read yet.".to_string() }),
        };
        let little = |d: gpui::Stateful<Div>| d.gap(px(5.));
        let (again, says) = if s.poe2 { ("Look again", "Look in the builds folder again, after importing or re-importing in Path of Building") } else { ("Read now", "Read your character from pathofexile.com") };
        let pending = c.pending;
        let read = little(button("read-now")).placed("read-now").ml_auto().when(pending, |d| d.opacity(0.5).cursor_default()).child(icon('\u{f2f1}', XS)).child(again).tooltip(tip(says))
            .on_click(cx.listener(move |this, _, _, _| if !pending { this.feature.act(Do::ReadCharacter) }));
        // Your character's own build, saved on each read, and not the one picked.
        let own = if s.poe2 { c.import.as_ref().map(|i| (i.rel.clone(), format!("Open {} in Path of Building, to re-import it there (Import/Export Build)", i.name))) }
            else { c.read.as_ref().filter(|_| c.signed_in && s.tool["characterLiveBuild"] != false).map(|r| { let p = woke_pob::live_path(&r.name); (p.clone(), format!("Open {} in Path of Building ({p})", r.name)) }) };
        let open = own.map(|(rel, says)| little(button("open-mine")).placed("open-mine").child(icon('\u{f35d}', XS)).child("Open in PoB").tooltip(tip(says)).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::OpenInPob(rel.clone())))));
        let mut out = div().placed("character").flex().flex_col().flex_none().child(div().flex().flex_none().items_center().gap(px(8.)).pt(px(4.)).child(head).child(read).children(open));
        if s.poe2 && c.others.len() > 1 {
            let picks = c.others.iter().map(|(rel, name)| (rel.clone(), SharedString::from(name.clone()))).collect();
            let feature = self.feature.clone();
            let now = c.import.as_ref().map_or(String::new(), |i| i.rel.clone());
            out = out.child(div().placed("which").flex().flex_none().items_center().gap(px(8.)).pt(px(4.)).child(small("Several builds came from this import:").flex_none())
                .child(choose("which-build", &now, picks, &self.at.popups, on(move |rel: String, _: &mut Window, _: &mut App| feature.act(Do::IsMe(rel))))));
        }
        out = out.children(c.error.clone().map(|e| dim(e).text_color(DOWN).pt(px(4.))));
        out = out.child(small(if !s.poe2 { "Kept apart from the build: reading your character never changes it.".into() }
            else if !there && c.looked && !pending { format!("In Path of Building (PoE 2): Import/Export Build › Import from website, pick {} and save. PoE 2's characters can only be read signed in, as PoB is, so the import stands in for your character. Re-import it there to bring it up to date.", if s.me.name.is_empty() { "your character" } else { &s.me.name }) }
            else { "Your character as PoB last imported it, kept apart from the build: this never changes either.".into() }).pt(px(4.)));
        if s.poe2 && c.import.as_ref().is_some_and(|i| i.rel == o.rel) {
            return out.child(div().pt(px(8.)).text_color(DIM).child("This build is your character's import: pick the build you follow to compare with it.")).into_any_element()
        }
        let Some(a) = c.against.clone().filter(|_| there) else { return out.into_any_element() };
        out.child(self.to_take(s, &a, cx)).children(a.defences.as_ref().map(|d| self.defences(s, o, d))).children(self.to_buy(s, &a, cx)).child(self.worn(s, &a)).child(self.socketed(s, o, &a)).into_any_element()
    }
    /// The passives to take and to refund, and which of them have names.
    fn to_take(&mut self, s: &Shown, a: &Against, cx: &mut Context<Self>) -> AnyElement {
        let out = div().placed("to-take").flex().flex_col().flex_none().child(caps(a.it.tree_title.as_ref().map_or("Passive tree".into(), |t| format!("Passive tree · {t}"))));
        let Some(d) = &a.it.tree else { return out.child(dim("The build has no passive tree to compare.")).into_any_element() };
        let open = s.tool["notablesOpen"] == true;
        let counts = [div().text_color(ACCENT).child(format!("{} to take", d.added)), div().text_color(DOWN).child(format!("{} to refund", d.removed))];
        let line = div().flex().items_center().gap(px(8.));
        let line = if d.added_names.is_empty() && d.removed_names.is_empty() { line.children(counts).into_any_element() } else {
            line.placed("notables").folds(open).cursor_pointer().reach_row().child(icon(if open { '\u{f078}' } else { '\u{f054}' }, XS).text_color(FAINT)).children(counts).tooltip(tip(if open { "Hide the notables" } else { "Show which notables" }))
                .on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Set("notablesOpen", json!(!open))))).into_any_element()
        };
        let show = a.it.tree_title.clone().map(|t| button("show-tree").placed("show-tree").ml_auto().gap(px(5.)).child(icon('\u{f542}', XS)).child("Show on tree").on_click(cx.listener(move |this, _, w, cx| this.open_tree(&t, true, w, cx))));
        let named = |word: &'static str, all: &[Arc<Node>], c: Rgba| (open && !all.is_empty()).then(|| {
            let more = all.len().saturating_sub(NAMED);
            let text = format!("{word}: {}{}", all.iter().take(NAMED).map(|n| n.name.as_str()).collect::<Vec<_>>().join(", "), if more > 0 { format!(" and {more} more") } else { String::new() });
            let looks = [(0..word.len() + 1, gpui::HighlightStyle { color: Some(FAINT.into()), ..Default::default() })];
            div().body(SM).pt(px(4.)).text_color(c).child(gpui::StyledText::new(text).with_highlights(looks))
        });
        out.child(div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).child(line).children(show)).children(named("Take", &d.added_names, ACCENT)).children(named("Refund", &d.removed_names, DOWN)).into_any_element()
    }
    fn defences(&mut self, s: &Shown, o: &Open, d: &Defences) -> AnyElement {
        let (now, then) = match d {
            Defences::One(d) => {
                let side = |x: &crate::defences::Defences| Side { attr: x.attr, res: (0..4).map(|n| (if x.res[n] > x.max[n] { format!("{}% ({})", x.max[n], x.res[n]) } else { format!("{}%", x.res[n]) }, tone(n, x.res[n], x.max[n]), Some(format!("Maximum {}%", x.max[n])))).collect() };
                (side(&d.now), d.with_build.as_ref().map(side))
            }
            Defences::Two(d) => {
                let side = |x: &crate::defences::Side| Side { attr: x.attr, res: (0..4).map(|n| {
                    let over = x.over[n] > 0.;
                    (if over { format!("{}% (+{})", x.res[n], x.over[n]) } else { format!("{}%", x.res[n]) }, tone(n, x.res[n], CAP), Some(if over { format!("{}% over the cap", x.over[n]) } else { format!("{} resistance", RESISTS[n]) }))
                }).collect() };
                (side(&d.now), d.with_build.as_ref().map(side))
            }
        };
        let col = |id: &'static str, words: &'static str, x: Side| div().flex().flex_col().flex_none().gap(px(1.)).child(small(words)).children(x.res.into_iter().enumerate().map(|(n, (t, c, says))| div().id((id, n)).num(MD).text_color(c).child(t).when_some(says, |d, t| d.tooltip(tip(t)))))
            .children(x.attr.iter().map(|v| div().num(MD).child(v.to_string())));
        let names = div().flex().flex_col().flex_none().gap(px(1.)).w(woke_ui::look::wide(96.)).child(small(" ")).children(RESISTS.iter().zip(INKS).map(|(r, c)| div().text_color(gpui::rgb(c)).child(*r))).children(ATTRIBUTES.iter().map(|a| div().text_color(DIM).child(*a)));
        let mut out = div().placed("defences").flex().flex_col().flex_none().child(caps("Resists and attributes"))
            .child(div().flex().flex_none().gap(px(16.)).child(names).child(col("you", "You", now)).children(then.map(|x| col("build", "With the build's gear", x))))
            .child(small(if s.poe2 { "As Path of Building worked them out when each file was saved." } else { "From your gear, tree, jewels and auras, after the acts' penalty. Pantheon, flasks, charges, abyss jewels in gear and other buffs aren't counted." }).pt(px(4.)));
        let row = || div().flex().flex_none().items_baseline().justify_between().gap(px(8.)).min_w_0();
        match d {
            Defences::One(d) if !d.needs.is_empty() => {
                out = out.child(caps("Can't use yet"));
                for (i, n) in d.needs.iter().enumerate() {
                    let gem = n.slot.is_none();
                    let name = if gem {
                        // "Fireball 20": the gem, and the level it's wanted at.
                        let (name, level) = n.what.rsplit_once(' ').and_then(|(a, l)| Some((a, l.parse::<f64>().ok()?))).map_or((n.what.as_str(), None), |(a, l)| (a, Some(l)));
                        self.gem(s, o, ("need", i), name, How { level, column: true, small: true, ..How::default() }).children(level.map(|l| div().flex_none().child(l.to_string()))).into_any_element()
                    } else { woke_ui::parts::item::names(div().placed(("need", i)).min_w_0().truncate().child(n.what.clone()), woke_ui::parts::item::Named::new(n.what.clone()), &self.at.popups, Vec::new).into_any_element() };
                    out = out.child(row().child(name).child(dim(format!("needs {}", n.short.join(", "))).flex_none().text_color(DOWN)));
                }
            }
            Defences::Two(d) if !d.needs.is_empty() => out = out.child(caps("Can't use yet")).children(d.needs.iter().map(|(attr, need, have)| row().child(div().min_w_0().child("The build's gear and skills, with your gear now")).child(dim(format!("need {need} {attr}, you have {have}")).min_w_0().text_color(DOWN)))),
            _ => {}
        }
        out.into_any_element()
    }
    /// What differs, the cheapest unique first.
    fn to_buy(&mut self, s: &Shown, a: &Against, cx: &mut Context<Self>) -> Option<AnyElement> {
        if a.get.rows.is_empty() { return None }
        let sum = (a.get.chaos > 0.).then(|| div().ml_auto().flex().items_center().gap(px(4.)).label(MD).spaced(0.).children(a.get.at_least.then_some("from")).child(price(Some(a.get.chaos), &s.rates, s.poe2)).child("to finish"));
        let mut out = div().placed("to-buy").flex().flex_col().flex_none().child(caps_row().child("Next to buy").children(sum));
        for (i, u) in a.get.rows.iter().enumerate() { out = out.child(self.buy(i, u, s, cx)) }
        Some(out.into_any_element())
    }
    fn buy(&mut self, i: usize, u: &Upgrade, s: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let (it, label) = (&u.item, u.item.label());
        let kind = if it.unique() { "" } else { match it.rarity.as_str() { "RARE" => "Rare ", "MAGIC" => "Magic ", _ => "" } };
        let end = match u.price {
            Some(p) => price_range(p, &s.rates, s.poe2),
            None if it.unique() && s.rates.divine.is_some() => div().child(price(None, &s.rates, s.poe2)),
            None => dim(if it.unique() { "pricing…" } else { "price check" }),
        };
        let row = self.to_check(("buy", i), it, format!("{kind}{label}"), cx).child(small(slot_label(&u.slot).to_string()).flex_none()).child(end.ml_auto());
        div().flex().flex_none().items_center().gap(px(6.)).min_w_0().child(div().flex_none().num(MD).text_color(FAINT).child(format!("{}.", i + 1))).child(div().flex_1().min_w_0().child(row)).into_any_element()
    }
    /// Gear and jewels, the build's beside yours.
    fn worn(&mut self, s: &Shown, a: &Against) -> AnyElement {
        let mut out = div().placed("worn").flex().flex_col().flex_none().child(caps("Gear"));
        if a.it.gear.is_empty() { out = out.child(dim("No gear in the build's item set.")) }
        for (i, r) in a.it.gear.iter().enumerate() { out = out.child(self.pair(("gear", i), div().text_color(FAINT).child(slot_label(&r.slot).to_string()).into_any_element(), &r.build, &r.worn, r.fit)) }
        if !a.it.jewels.is_empty() { out = out.child(caps("Jewels")) }
        for (i, r) in a.it.jewels.iter().enumerate() {
            let (short, says) = if r.socket.is_empty() { if s.poe2 { ("Socket".into(), "A jewel socket".into()) } else { ("Cluster".into(), "A socket on a cluster jewel".into()) } }
                else { let t = r.socket.strip_suffix("Jewel Socket").unwrap_or(&r.socket).trim(); (if t.is_empty() { "Socket".into() } else { t.to_string() }, r.socket.clone()) };
            out = out.child(self.pair(("jewel", i), div().text_color(FAINT).child(short).id("socket").truncate().tooltip(tip(says)).into_any_element(), &r.build, &r.worn, r.fit));
        }
        out.into_any_element()
    }
    fn pair(&mut self, id: (&'static str, usize), place: AnyElement, build: &Option<Arc<Item>>, worn: &Option<Arc<Item>>, fit: Fit) -> AnyElement {
        let mut side = |id: &'static str, i: &Option<Arc<Item>>, none: &'static str| {
            let d = div().flex_1().min_w_0();
            match i { Some(i) => { let name = i.name.clone(); d.child(self.item_name(id, i, name).text_color(ink(Some(i), FAINT))) } None => d.text_color(FAINT).child(none) }
        };
        let (build, worn) = (side("build", build, "—"), side("worn", worn, "empty"));
        let (word, c) = match fit { Fit::Match => ("match", UP), Fit::Base => ("same base", UP), Fit::Differs => ("differs", DOWN), Fit::Missing => ("missing", DOWN), Fit::Extra => ("not in build", FAINT) };
        div().placed(id).flex().flex_none().items_baseline().gap(px(6.)).py(px(1.)).min_w_0().child(div().flex_none().w(woke_ui::look::wide(88.)).child(place)).child(build).child(worn).child(div().flex().flex_none().justify_end().w(woke_ui::look::wide(72.)).body(XS).text_color(c).child(word)).into_any_element()
    }
    /// Each link's gems: those you have, those you miss and those you have too many.
    fn socketed(&mut self, s: &Shown, o: &Open, a: &Against) -> AnyElement {
        let out = div().placed("socketed").flex().flex_col().flex_none().child(caps(if s.poe2 { "Skills" } else { "Gems" }));
        if a.it.gems.is_empty() { return out.child(dim(if s.poe2 { "No skills in the build's skill set." } else { "No gem links in the build's skill set." })).into_any_element() }
        let row = |(i, g): (usize, &GemRow)| {
            let chip = |id: (&'static str, usize), name: &str, c: Option<Rgba>, dashed: bool, says: &'static str| {
                let how = How { note: Some(says.into()), struck: c == Some(DOWN), column: true, small: true, ..How::default() };
                self.gem(s, o, id, name.strip_suffix(" Support").unwrap_or(name), how).flex_none().px(px(4.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).when_some(c, |d, c| d.text_color(c)).when(dashed, |d| d.border_dashed().border_color(ACCENT))
            };
            div().placed(("link", i)).flex().flex_none().flex_wrap().items_center().gap(px(4.)).py(px(2.)).children((!s.poe2).then(|| small(slot_label(&g.slot).to_string())))
                .children(g.gems.iter().enumerate().map(|(n, (name, _, have))| match have {
                    true => chip(("have", n), name, None, false, if s.poe2 { "On your character" } else { "Socketed" }),
                    false => chip(("miss", n), name, Some(ACCENT), true, "Missing on your character"),
                }))
                .children(g.extra.iter().enumerate().map(|(n, name)| chip(("extra", n), name, Some(DOWN), false, if s.poe2 { "On your character with these, not in the build" } else { "Socketed with these, not in the build" })))
        };
        out.children(a.it.gems.iter().enumerate().map(row)).into_any_element()
    }
}
