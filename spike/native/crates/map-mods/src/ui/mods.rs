//! The lists of mods to rate: PoE 1's Maps, Heist and Charts, PoE 2's Waystones, Tablets, Juice, Trials and Expedition.
use woke_ui::parts::moves::Folds as _;
use super::bits::*;
use super::rows::{Cell, FOUND, Found, Mod, Row, Trial, by_rating};
use super::{Filter, MapModsWindow, Now, Tab, View, key_of};
use crate::bonus::{self, Bonus, RowBonus};
use crate::entry::{next_preset, shared_rating};
use crate::feature::{Do, List, One};
use crate::poe2::{Reward, Tip, expedition, juice, tablet_tip, trials, waystone_tip};
use crate::search::Number;
use crate::texts::{PRESETS, Preset, WAYSTONE_PRESETS};
use crate::token::Search;
use gpui::{AnyElement, App, Context, Div, Rgba, SharedString, Window, div, prelude::*, px};
use regex::Regex;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use woke_price::maps::num;
use woke_price::maps::poe2::Family;
use woke_price::maps::settings::{Mode, Rating, Ratings};
use woke_ui::parts::bits::toggle;
use woke_ui::parts::choose::{choose, segmented};
use woke_ui::parts::item::{Named, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, no_match, sign};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

const MOST: usize = 200;
const COLUMN: f32 = 30.;
const MORE: f32 = 49.;
/// PoE 1's columns, before "More".
const NUMBERS: [Bonus; 3] = [Bonus::Drops, Bonus::Rarity, Bonus::Pack];
const SORTS: [Bonus; 6] = [Bonus::Drops, Bonus::Rarity, Bonus::Pack, Bonus::Currency, Bonus::Maps, Bonus::Threads];
const WANT_ALL: &str = "Rates every unrated mod with this bonus as want; your own ratings stay. The stash search can't tell a T17 mod from a regular one on the same line.";

/// Mods that hurt the player, not those that add monsters or rewards.
fn is_danger(m: &str) -> bool {
    static HURTS: LazyLock<Regex> = LazyLock::new(|| Regex::new("^(Monsters|Players|Rare Monsters|Unique Boss|Monster |Buffs on Players|Auras)").unwrap());
    static GIVES: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?i)(more Quantity|Pack size|Rarity of Items)").unwrap());
    HURTS.is_match(m) && !GIVES.is_match(m)
}
fn found(s: &Search, key: &str) -> Found { match s.token(key) { Some(t) => Found::By(t.to_owned().into()), None if s.dropped.iter().any(|d| d == key) => Found::Trimmed, None => Found::Not } }
/// Over the numbers: the mod, what it adds, and what the search types for it.
fn heads(columns: Vec<AnyElement>) -> Div {
    div().flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(3.)).body(XS).text_color(FAINT).bg(PANEL_2).border_b_1().border_color(LINE)
        .child(div().flex_none().w(px(CHIP))).child(div().flex_1().child("Mod")).child(div().flex().flex_none().gap(px(8.)).children(columns))
        .child(div().id("search-column").flex_none().w(px(FOUND)).child("Search").tooltip(tip("What the stash search types for the mod")))
}
fn tools() -> Div { div().flex().flex_col().flex_none().gap(px(6.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE) }
fn wrap() -> Div { div().flex().flex_wrap().w_full().items_center().gap(px(4.)) }

impl MapModsWindow {
    // ---- which rows ----

    fn view(&self, n: &Now, tab: Tab, cx: &App) -> View {
        View {
            tab, filter: self.filter, sort: self.sort.filter(|_| tab == Tab::Mods(List::Maps)), typed: self.find.read(cx).text().trim().to_lowercase(), t17: !n.own.options(Mode::Maps).hide_t17, profile: n.own.set.active_profile,
            tablet: n.own.raw["poe2"]["tablet"]["type"].as_str().filter(|t| !t.is_empty()).map(Into::into), goal: n.own.raw["poe2"]["juice"]["goal"].as_str().unwrap_or("").into(),
        }
    }
    /// Makes the tab's rows, when anything they are made of is new.
    fn fresh(&mut self, n: &Now, tab: Tab, ratings: &Ratings, cx: &App, make: impl FnOnce(&mut Self, &View) -> Vec<Row>) -> View {
        let view = self.view(n, tab, cx);
        let anew = self.anew.as_ref().is_some_and(|was| !Arc::ptr_eq(was, &n.own));
        if anew { self.anew = None }
        if anew || self.view.as_ref() != Some(&view) { self.order = ratings.clone(); self.view = Some(view.clone()); self.made = None }
        if !self.made.as_ref().is_some_and(|m| Arc::ptr_eq(&m.0, &n.s) && m.1 == view) {
            let rows = make(self, &view);
            self.rows.set(rows);
            self.made = Some((n.s.clone(), view.clone()));
        }
        view
    }
    fn one_rows(&mut self, n: &Now, b: &One, mode: Mode, s: &Search, view: &View) -> Vec<Row> {
        let ratings = n.own.set.profile().ratings(mode);
        let mut all = b.lists.shown(mode, ratings, !view.t17);
        self.counts = (all.len(), all.iter().filter(|m| ratings.get(m).is_some()).count());
        all.retain(|m| (view.typed.is_empty() || m.to_lowercase().contains(&view.typed)) && match view.filter {
            Filter::Rated => ratings.get(m).is_some(), Filter::Danger => is_danger(m), Filter::Rewards => !is_danger(m), Filter::Trimmed => s.dropped.contains(m), _ => true,
        });
        let bonuses = b.bonuses.as_ref().filter(|_| mode == Mode::Maps);
        self.wantable = vec![];
        let of: HashMap<String, Vec<&bonus::Mod>> = bonuses.map(|x| all.iter().map(|m| (m.clone(), x.of_line(&b.lists, m, view.t17))).collect()).unwrap_or_default();
        if let Some(by) = view.sort && bonuses.is_some() {
            let worth: HashMap<&str, f64> = of.iter().map(|(m, mods)| (m.as_str(), bonus::sort_value(mods, by))).collect();
            all.sort_by(|a, b| worth[b.as_str()].total_cmp(&worth[a.as_str()]));
            self.wantable = all.iter().filter(|m| ratings.get(m).is_none() && bonus::wants(&of[*m], by)).cloned().collect();
        }
        let kind = |m: &str| match mode { Mode::Heist => "Contract mod", Mode::Charts => "Chart mod", Mode::Maps if b.lists.t17.contains(m) => "T17 map mod", Mode::Maps => "Map mod" };
        let mods = all.into_iter().map(|m| {
            let from = of.get(&m).filter(|f| !f.is_empty());
            let adds = from.and_then(|f| RowBonus::new(f));
            let note = from.zip(bonuses).map(|(f, x)| bonus::tip(f, &x.built));
            let cells = if bonuses.is_none() { vec![] } else {
                let title: SharedString = note.clone().unwrap_or_else(|| "This mod adds none of these".into()).into();
                let number = |v: Option<f64>| Cell { text: v.map_or("".into(), |v| num(v).into()), pic: None, ink: FG, light: v.unwrap_or(0.) as f32, wide: COLUMN, title: title.clone() };
                let more = adds.as_ref().and_then(|a| a.shown(view.sort).copied());
                let last = Cell {
                    text: more.map_or(if adds.is_some() { "·".into() } else { "".into() }, |x| format!("+{}", num(x.pct)).into()), pic: more.map(|x| bonus_pic(x.what)), ink: if more.is_some() { ACCENT } else { FAINT },
                    light: 1., wide: MORE, title: adds.as_ref().map_or(title.clone(), |a| a.more_words(view.sort).into()),
                };
                vec![number(adds.as_ref().map(|a| a.drops)), number(adds.as_ref().map(|a| a.rarity)), number(adds.as_ref().map(|a| a.pack)), last]
            };
            Mod {
                name: None, text: m.clone().into(), tag: (mode == Mode::Maps && b.lists.t17.contains(&m)).then(|| ("T17".into(), WARN, true)), tip: Tip { head: kind(&m).into(), text: vec![m.clone()], notes: note.into_iter().collect() },
                rating: ratings.get(&m).unwrap_or_default(), cells, found: Some(found(s, &m)), tablets: None, rewards: vec![], second: false, key: m,
            }
        }).collect();
        let mut rows = by_rating(mods, |m| self.order.get(m).unwrap_or_default(), MOST);
        // Brighter the bigger it is, against the biggest in its column.
        for c in 0..3 {
            let mods = || rows.iter().filter_map(|r| if let Row::Mod(m) = r { m.cells.get(c) } else { None });
            let most = mods().map(|c| c.light).fold(1., f32::max);
            for r in &mut rows { if let Row::Mod(m) = r && let Some(c) = m.cells.get_mut(c) { c.light = 0.45 + 0.55 * c.light / most } }
        }
        rows
    }
    fn two_rows(&mut self, families: &[Family], list: List, ratings: &Ratings, s: &Search, view: &View) -> Vec<Row> {
        let tablets = list == List::Tablets;
        let mods = families.iter().filter(|m| {
            (!tablets || view.tablet.as_ref().is_none_or(|t| m.tablets.as_ref().is_none_or(|all| all.contains(t))))
                && match view.filter { Filter::Rated => ratings.get(m.key()).is_some(), Filter::Trimmed => s.dropped.iter().any(|d| d == m.key()), _ => true }
                && (view.typed.is_empty() || m.lines.join(" ").to_lowercase().contains(&view.typed))
        }).map(|m| {
            let tag = if tablets { m.tablets.as_ref().filter(|t| !t.is_empty() && view.tablet.is_none()).map(|t| t.join(", ")) } else { m.desecrated().then(|| "Desecrated".into()) };
            let cells = if tablets { vec![] } else {
                Reward::ALL.into_iter().map(|r| { let v = r.from(m); let any = v > 0.; Cell { text: if any { num(v).into() } else { "·".into() }, pic: None, ink: if any { reward_ink(r) } else { FAINT }, light: 1., wide: COLUMN, title: if any { format!("{}% more {}", num(v), r.word()).into() } else { format!("No more {}", r.word()).into() } } }).collect()
            };
            Mod {
                key: m.key().into(), name: None, text: m.lines.join(", ").into(), tag: tag.map(|t| (t.into(), FAINT, false)), tip: if tablets { tablet_tip(m) } else { waystone_tip(m) }, rating: ratings.get(m.key()).unwrap_or_default(),
                cells, found: Some(found(s, m.key())), tablets: None, rewards: vec![], second: false,
            }
        }).collect();
        by_rating(mods, |m| self.order.get(m).unwrap_or_default(), usize::MAX)
    }

    // ---- the tools over the list ----

    fn finder(&self, hint: String, filters: Vec<(Filter, SharedString)>, w: &mut Window, cx: &mut Context<Self>) -> Div {
        self.find.update(cx, |f, _| f.set_placeholder(hint));
        let me = cx.weak_entity();
        let all: Vec<_> = filters.into_iter().map(|(f, words)| (f, words, None, GOLD_HI)).collect();
        let row = div().flex().w_full().items_center().gap(px(8.)).child(div().placed("find").flex_1().min_w_0().child(search(&self.find, 0., w, cx)));
        if all.is_empty() { return row }
        row.child(segmented("filter", self.filter, &all, on(move |f: Filter, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.filter = f; cx.notify() }); })))
    }
    /// The filters every list of mods has.
    fn filters(&self, rated: usize, s: &Search, more: &[(Filter, &'static str)]) -> Vec<(Filter, SharedString)> {
        let mut all: Vec<(Filter, SharedString)> = vec![(Filter::All, "All".into()), (Filter::Rated, format!("Rated {rated}").into())];
        all.extend(more.iter().map(|(f, w)| (*f, (*w).into())));
        if !s.dropped.is_empty() { all.push((Filter::Trimmed, format!("Trimmed {}", s.dropped.len()).into())) }
        all
    }
    /// Groups of mods rated together. Folded, only those in use.
    fn presets(&self, n: &Now, all: &'static [Preset], list: List, ratings: &Ratings, leave: Option<&str>, cx: &mut Context<Self>) -> Div {
        let open = n.s.presets;
        let all: Vec<(&Preset, Rating)> = all.iter().filter(|p| Some(p.id) != leave).map(|p| (p, shared_rating(ratings, p.mods))).collect();
        let shown: Vec<_> = all.iter().filter(|p| open || p.1 != Rating::Ok).collect();
        let hidden = all.len() - shown.len();
        let look = |id: String, r: Rating| div().placed(SharedString::from(id)).flex_none().px(px(8.)).py(px(1.)).body(SM).rounded(px(2.)).border_1().whitespace_nowrap().cursor_pointer().reach()
            .map(|d| if r == Rating::Ok { d.text_color(DIM).border_color(LINE).bg(PANEL_2).hover(|s| s.text_color(FG)) } else { d.text_color(ink(r)).border_color(Rgba { a: 0.45, ..ink(r) }).bg(Rgba { a: 0.13, ..ink(r) }) });
        let (fold, unfold) = (n.tell.clone(), n.tell.clone());
        wrap().min_w_0()
            .child(div().placed("presets").folds(open).flex().flex_none().items_center().gap(px(5.)).mr(px(2.)).body(XS).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(FG)).child("Presets").child(icon(if open { '\u{f077}' } else { '\u{f078}' }, px(9.)))
                .tooltip(tip("Groups of mods rated together")).on_click(move |_, _, _| fold(Do::Fold(!open))))
            .children(shown.into_iter().map(|&(p, r)| {
                let words = if p.why.is_empty() { "Click: Care → Bad → off".to_owned() } else { format!("{}. Click: Care → Bad → off", p.why) };
                look(format!("preset-{}", p.id), r).child(p.label).tooltip(tip(words)).on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(n) = this.now() { this.sort_after(&n.own); (n.tell)(Do::Rate(list, p.mods.iter().map(|m| (*m).into()).collect(), next_preset(r))) }
                    cx.notify();
                }))
            }))
            .when(hidden > 0, |d| d.child(look("more-presets".into(), Rating::Ok).child(format!("+{hidden}")).on_click(move |_, _, _| unfold(Do::Fold(true)))))
    }
    /// The rows, or why there are none.
    fn listed(&self, n: &Now, tab: Tab, cx: &mut Context<Self>) -> AnyElement {
        if !self.rows.is_empty() { return self.rows.draw(self.does(n, tab)) }
        let typed = self.find.read(cx).text().to_owned();
        if typed.trim().is_empty() { return empty_with(Some(sign('\u{f002}')), "No mods here.", vec![]).into_any_element() }
        let me = cx.weak_entity();
        no_match(&typed, None, on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.find.update(cx, |f, cx| f.set("", cx))); })).into_any_element()
    }

    // ---- the tabs ----

    pub(super) fn mods(&mut self, n: &Now, list: List, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let tab = Tab::Mods(list);
        let Some((book, s)) = n.s.book.clone().zip(n.s.search(list).cloned()) else { return waiting(n.s.failed || n.s.book.is_some(), if list == List::Tablets { "the tablet mods" } else if list == List::Waystones { "the waystone mods" } else { "the map mods" }, &n.tell).into_any_element() };
        // Nothing is left out any more: no empty list of it.
        if self.filter == Filter::Trimmed && s.dropped.is_empty() { self.filter = Filter::All }
        let col = div().flex().flex_col().flex_1().min_h_0();
        if let Some(b) = book.one() {
            let mode = list.mode();
            let p = n.own.set.profile();
            let ratings = p.ratings(mode);
            let view = self.fresh(n, tab, ratings, cx, |this, v| this.one_rows(n, b, mode, &s, v));
            let maps = mode == Mode::Maps;
            let filters = self.filters(self.counts.1, &s, if maps { &[(Filter::Danger, "Danger"), (Filter::Rewards, "Rewards")] } else { &[] });
            let noun = match mode { Mode::Maps => "map", Mode::Heist => "heist", Mode::Charts => "chart" };
            let mut top = tools().child(self.finder(format!("Filter {} {noun} mods", self.counts.0), filters, w, cx));
            if maps {
                top = top.child(self.presets(n, &PRESETS, list, ratings, (!view.t17).then_some("t17-killers"), cx)).child(self.sorting(n, b, view.t17, cx));
            } else { top = top.child(hint(if mode == Mode::Heist { "These ratings also set the verdict when you check a contract or blueprint." } else { "These ratings also set the verdict when you check a chart." })) }
            if maps && !view.t17 && ratings.iter().any(|r| b.lists.t17.contains(r.0)) { top = top.child(hint("T17 picks are kept but left out of the search. Checking a T17 map still flags them.").text_color(WARN)) }
            let head = (maps && b.bonuses.is_some()).then(|| {
                let mut all: Vec<AnyElement> = NUMBERS.iter().map(|c| div().id(c.key()).flex().flex_none().justify_end().w(px(COLUMN)).child(bonus_pic(*c).draw(15.)).tooltip(tip(c.label())).into_any_element()).collect();
                all.push(div().id("more").flex().flex_none().justify_end().w(px(MORE)).child("More").tooltip(tip("More currency, maps, threads, div cards or scarabs from a T17 mod")).into_any_element());
                heads(all)
            });
            return col.child(top).children(head.map(|h| h.pr(px(PAD) + self.rows.bar()))).child(self.listed(n, tab, cx)).into_any_element();
        }
        let Some(mods) = book.two().and_then(|b| b.mods.as_ref()) else { return waiting(true, "the waystone mods", &n.tell).into_any_element() };
        let tablets = list == List::Tablets;
        let (families, ratings) = if tablets { (&mods.tablet.mods, &n.own.set.poe2.tablet.ratings) } else { (&mods.waystone.mods, &n.own.set.poe2.waystone.ratings) };
        let view = self.fresh(n, tab, ratings, cx, |this, v| this.two_rows(families, list, ratings, &s, v));
        let here = |m: &&Family| !tablets || view.tablet.as_ref().is_none_or(|t| m.tablets.as_ref().is_none_or(|all| all.contains(t)));
        let filters = self.filters(families.iter().filter(here).filter(|m| ratings.get(m.key()).is_some()).count(), &s, &[]);
        let top = tools().child(self.finder(if tablets { "Find a tablet mod".into() } else { "Find a waystone mod".into() }, filters, w, cx));
        let top = if tablets {
            let mut kinds: Vec<&String> = families.iter().filter_map(|m| m.tablets.as_ref()).flatten().collect();
            kinds.sort();
            kinds.dedup();
            let chip = |kind: Option<&String>| {
                let (tell, to) = (n.tell.clone(), kind.cloned());
                chip_button(SharedString::from(format!("type-{}", kind.map_or("All", String::as_str))), view.tablet.as_ref() == kind).children(kind.map(|k| woke_ui::parts::item::art(&Named::new(format!("{k} Tablet")), 15., '\u{f5fd}'))).child(kind.cloned().unwrap_or_else(|| "All".into()))
                    .tooltip(tip(kind.map_or_else(|| "Mods on every tablet type".into(), |k| format!("Mods that roll on a {k} Tablet")))).on_click(move |_, _, _| tell(Do::Tablet(to.clone())))
            };
            top.child(wrap().child(chip(None)).children(kinds.into_iter().map(|k| chip(Some(k)))))
        } else { top.child(self.presets(n, &WAYSTONE_PRESETS, list, ratings, None, cx)) };
        let head = (!tablets).then(|| heads(Reward::ALL.iter().map(|r| div().id(r.key()).flex().flex_none().justify_end().w(px(COLUMN)).child(reward_pic(*r).draw(14.)).tooltip(tip(r.word())).into_any_element()).collect()));
        col.child(top).children(head.map(|h| h.pr(px(PAD) + self.rows.bar()))).child(self.listed(n, tab, cx)).into_any_element()
    }
    fn sorting(&self, n: &Now, b: &One, t17: bool, cx: &mut Context<Self>) -> Div {
        let me = cx.weak_entity();
        let all = std::iter::once((None, "Rated first".into())).chain(SORTS.iter().map(|b| (Some(*b), b.label().into()))).collect();
        let sort = choose("sort", &self.sort, all, &self.at.popups, on(move |to: Option<Bonus>, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.sort = to; cx.notify() }); }));
        let row = div().flex().w_full().items_center().gap(px(8.)).body(SM).text_color(DIM).child("Sort").child(sort.tooltip(tip("Order the list by what each mod adds to a map")));
        let row = row.when(b.bonuses.is_none(), |d| {
            let tell = n.tell.clone();
            d.child(pill("no-rewards", Some(WARN)).child(warn()).child("No reward numbers").tooltip(tip("The file with what each mod adds to a map didn't load"))).child(small("read-again", Some('\u{f01e}'), "Try again", false).on_click(move |_, _, _| tell(Do::Again)))
        });
        let tell = n.tell.clone();
        let row = row.child(toggle("t17-mods", t17, "T17 mods", on(move |on: bool, _: &mut Window, _: &mut App| tell(Do::HideT17(!on))))).child(div().flex_1());
        let Some(by) = self.sort.filter(|_| !self.wantable.is_empty()) else { return row };
        row.child(small("want-all", Some('\u{f00c}'), format!("Want all {} with {}", self.wantable.len(), by.label().to_lowercase()), false).tooltip(tip(WANT_ALL)).on_click(cx.listener(|this, _, _, cx| {
            if let Some(n) = this.now() { this.sort_after(&n.own); (n.tell)(Do::Rate(List::Maps, this.wantable.clone(), Rating::Good)) }
            cx.notify();
        })))
    }
    pub(super) fn juice(&mut self, n: &Now, cx: &mut Context<Self>) -> AnyElement {
        let goal = juice::goal(n.own.raw["poe2"]["juice"]["goal"].as_str().unwrap_or(""));
        let chips = wrap().gap(px(4.)).children(juice::GOALS.iter().map(|g| {
            let tell = n.tell.clone();
            let pic = match g.id { "rarity" => reward_pic(Reward::Rarity), "pack" => reward_pic(Reward::Pack), "waystones" => reward_pic(Reward::Waystones), "monsters" => reward_pic(Reward::Monsters), "encounters" => Pic::Sign('\u{f49e}', DIM), "gold" => Pic::Sign('\u{f51e}', reward_ink(Reward::Rarity)), _ => Pic::Sign('\u{f062}', DIM) };
            let art = g.tablet.map_or_else(|| pic.draw(14.), |t| woke_ui::parts::item::art(&Named::new(format!("{t} Tablet")), 15., '\u{f5fd}'));
            chip_button(SharedString::from(format!("goal-{}", g.id)), g.id == goal.id).child(art).child(g.label).tooltip(tip(format!("Mods that give {}", g.label.to_lowercase()))).on_click(move |_, _, _| tell(Do::Juice(g.id)))
        }));
        let col = div().flex().flex_col().flex_1().min_h_0().child(tools().child(chips));
        let Some(book) = n.s.book.clone() else { return col.child(waiting(n.s.failed, "the tablet and waystone mods", &n.tell)).into_any_element() };
        let Some(data) = book.two().and_then(|b| b.mods.as_ref()) else { return col.child(waiting(true, "the tablet and waystone mods", &n.tell)).into_any_element() };
        let set = &n.own.set.poe2;
        self.fresh(n, Tab::Juice, &Ratings::default(), cx, |_, _| {
            let (tablet, waystone) = juice::mods(goal, data);
            let head = |what: &str, n: usize| Row::Head(format!("{what} · {n}").into(), DIM);
            let mut rows = vec![head("Tablet mods", tablet.len())];
            rows.extend(tablet.iter().map(|m| Row::Mod(Box::new(Mod {
                key: m.key().into(), name: Some(juice::name(m).into()), text: juice::tablet_line(m).into(), tag: Some((if m.prefix() { "Prefix" } else { "Suffix" }.into(), FAINT, false)), tip: tablet_tip(m), rating: set.tablet.ratings.get(m.key()).unwrap_or_default(),
                cells: vec![], found: None, tablets: Some(m.tablets.iter().flatten().map(|t| t.clone().into()).collect()), rewards: vec![], second: false,
            }))));
            if tablet.is_empty() { rows.push(Row::Words("No tablet mod gives this.".into())) }
            if !waystone.is_empty() { rows.push(head("Waystone mods", waystone.len())) }
            rows.extend(waystone.iter().map(|m| Row::Mod(Box::new(Mod {
                key: m.key().into(), name: None, text: juice::waystone_line(m).into(), tag: m.desecrated().then(|| ("Desecrated".into(), FAINT, false)), tip: waystone_tip(m), rating: set.waystone.ratings.get(m.key()).unwrap_or_default(),
                cells: vec![], found: None, tablets: None, rewards: goal.reward.map(|r| (r, r.from(m))).into_iter().collect(), second: true,
            }))));
            rows
        });
        col.child(self.rows.draw(self.does(n, Tab::Juice))).into_any_element()
    }
    pub(super) fn trials(&mut self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let col = div().flex().flex_col().flex_1().min_h_0().child(tools().child(self.finder("Find a trial modifier or affliction".into(), vec![], w, cx)));
        let Some(book) = n.s.book.clone() else { return col.child(waiting(n.s.failed, "the trial modifiers", &n.tell)).into_any_element() };
        let Some(data) = book.two().and_then(|b| b.trials.as_ref()) else { return col.child(waiting(true, "the trial modifiers", &n.tell)).into_any_element() };
        let own = &n.own.raw["poe2"]["trials"]["ratings"];
        self.fresh(n, Tab::Trials, &Ratings::default(), cx, |_, v| {
            let fits = |t: &Trial| v.typed.is_empty() || format!("{} {}", t.name, t.line).to_lowercase().contains(&v.typed);
            let chaos: Vec<Trial> = data.chaos.iter().map(|f| Trial { key: f.key(), name: f.name.clone().into(), line: f.line().into(), tag: None, tip: f.tip(), new: f.danger(f.top().tier), own: trials::own(own, &f.key()).filter(|_| !f.wager()) }).filter(fits).collect();
            let named: Vec<Trial> = data.named.iter().map(|a| Trial { key: a.key(), name: a.name.clone().into(), line: a.line().into(), tag: Some(if a.major { "Major" } else { "Minor" }), tip: a.tip(), new: a.danger(), own: trials::own(own, &a.key()) }).filter(fits).collect();
            let mut rows = vec![];
            for (what, none, all) in [("Trial of Chaos", "No Trial of Chaos modifier matches.", chaos), ("Trial of the Sekhemas", "No affliction matches.", named)] {
                rows.push(Row::Head(format!("{what} · {}", all.len()).into(), DIM));
                if all.is_empty() { rows.push(Row::Words(none.into())) }
                rows.extend(all.into_iter().map(|t| Row::Trial(t.into())));
            }
            rows
        });
        col.child(self.rows.draw(self.does(n, Tab::Trials))).into_any_element()
    }
    pub(super) fn expedition(&mut self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let col = div().flex().flex_col().flex_1().min_h_0();
        let Some(book) = n.s.book.clone() else { return waiting(n.s.failed, "the remnant mods", &n.tell).into_any_element() };
        let Some(data) = book.two().and_then(|b| b.remnants.as_ref()) else { return waiting(true, "the remnant mods", &n.tell).into_any_element() };
        let ratings = &n.own.set.poe2.expedition.ratings;
        let rated = data.remnant.iter().filter(|m| ratings.get(&expedition::key(m)).is_some()).count();
        self.fresh(n, Tab::Expedition, ratings, cx, |this, v| {
            let mods = data.remnant.iter().filter(|m| match v.filter { Filter::Down => !expedition::upside(m), Filter::Up => expedition::upside(m), Filter::Rated => ratings.get(&expedition::key(m)).is_some(), _ => true })
                .filter(|m| v.typed.is_empty() || m.lines.join(" ").to_lowercase().contains(&v.typed)).map(|m| {
                    let key = expedition::key(m);
                    let r = ratings.get(&key).unwrap_or_default();
                    Mod { name: None, text: m.lines.join(", ").into(), tag: expedition::upside(m).then(|| ("Upside".into(), UP, false)), tip: expedition::tip(m, r), rating: r, cells: vec![], found: None, tablets: None, rewards: vec![], second: false, key }
                }).collect();
            by_rating(mods, |m| this.order.get(m).unwrap_or_default(), usize::MAX)
        });
        let filters = vec![(Filter::All, "All".into()), (Filter::Down, "Downsides".into()), (Filter::Up, "Upsides".into()), (Filter::Rated, format!("Rated {rated}").into())];
        col.child(tools().child(self.finder("Find a remnant mod".into(), filters, w, cx))).child(self.listed(n, Tab::Expedition, cx)).into_any_element()
    }
    /// What a Logbook and the Sagas do, and the mods an island can have.
    pub(super) fn expedition_side(&self, n: &Now) -> AnyElement {
        let name = |s: &'static str| tipped(div().placed(s).body(SM).text_color(CURRENCY).children(word(|| s)).child(s), Named::new(s));
        let small = || div().body(SM).line_height(px(15.5));
        let logbooks = part(true).child(group("Logbooks")).child(div().flex().child(name(expedition::LOGBOOK)))
            .child(small().child("Reveals an Ocean Biome on the Atlas, with at least one Grand Expedition. It has no mods to check: the danger is the remnants you meet there."))
            .child(div().flex().flex_wrap().items_center().gap(px(4.)).body(SM).text_color(DIM).child("Bad and Care remnant mods show on its price check").children(key_of(&n.own.raw["hotkey"]).map(|k| div().flex().items_center().gap(px(4.)).child("and the").child(k).child("card"))));
        let sagas = part(false).child(group("Sagas")).child(hint("Active in your inventory, a Saga changes your next Logbook reveal."))
            .children(expedition::SAGAS.map(|s| div().flex().flex_col().child(div().flex().child(name(s))).child(small().text_color(DIM).child(woke_price::maps::poe2::saga(s).unwrap_or_default()))));
        let island = n.s.book.as_ref().and_then(|b| b.two()).and_then(|b| b.remnants.as_ref()).map(|r| {
            // The bosses' lines never roll: the Sagas have them.
            let all: Vec<_> = r.island.iter().filter(|m| m.boss.is_none()).collect();
            part(false).gap(px(4.)).child(group(format!("Island mods · {}", all.len()))).child(hint("What a revealed island can have, shown when you hover it on the Atlas."))
                .children(all.into_iter().enumerate().map(|(i, m)| small().id(("island", i)).py(px(1.)).border_t_1().border_color(LINE_SOFT).child(m.lines.join(", ")).tooltip(woke_panel::mod_tip("Logbook island mod", &m.lines.join("\n"), Vec::<SharedString>::new()))))
        });
        div().flex().flex_col().child(logbooks).child(sagas).children(island).into_any_element()
    }
    /// What the numbers of a waystone are drawn with, for its minimums too.
    pub(super) fn number_words(n: Number) -> Div { div().flex().items_center().gap(px(5.)).child(number_pic(n).draw(14.)).child(n.word()) }
}
