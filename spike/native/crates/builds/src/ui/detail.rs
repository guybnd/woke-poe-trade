//! The build that's looked at: its head, what PoB worked out, which of its
//! sets are used, and its tabs (BuildDetail.vue).
use super::bits::small;
use super::{BuildsWindow, PAD, Tab};
use crate::change::{Pick, picked, unlinked, without_xml};
use crate::defences::CAP;
use crate::feature::{Build, Do, Look, Shown};
use crate::open::Open;
use gpui::{AnyElement, App, ClickEvent, Context, Rgba, SharedString, Window, div, prelude::*, px};
use woke_pob::in_use::{Loadout, real};
use woke_pob::model::{Cell, stat_cells};
use woke_ui::parts::bits::{ghost, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, menu, opener};
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{Tone, banner, skeleton};
use woke_ui::parts::tabs::{tab, tabs};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{button, tip};

const LIFE: [(&str, u32); 3] = [("Fire", 0xe05a3a), ("Cold", 0x5aa8e8), ("Lightning", 0xe8c84a)];

/// How a set came to be used.
#[derive(Clone, Copy, PartialEq)]
enum Mode { ByHand, ByLevel, Plain }
/// One strip of sets, one of them lit.
struct Strip { label: &'static str, mode: Mode, sets: Vec<(String, bool, &'static str, Go)> }
#[derive(Clone)]
enum Go { Pick(Pick), Tree(String) }

fn hint(used: bool, by_hand: bool, by_stage: bool) -> &'static str {
    match (used, by_hand, by_stage) {
        (false, ..) => "Use this loadout in every window",
        (_, true, _) => "Picked by hand. Click to go back to following your level",
        (_, _, true) => "Picked from your level. Click to keep this one",
        _ => "The set active in PoB. Click to keep this one",
    }
}
/// Which strips there are, whether gems and gear could move together, and whether they do.
fn strips(s: &Shown, o: &Open, l: &Loadout) -> (Vec<Strip>, bool, bool) {
    let (skills, gear, trees) = (real(&o.d.skill_sets), real(&o.d.item_sets), o.trees());
    let (p, linked) = (picked(s.mine(), &o.rel), !unlinked(s.mine(), &o.rel));
    let names = |t: Vec<&str>| { let mut t = t; t.sort(); t.join("\n") };
    let can = skills.len() > 1 && gear.len() > 1 && names(skills.iter().map(|x| &*x.title).collect()) == names(gear.iter().map(|x| &*x.title).collect());
    let (now_skills, now_gear) = (l.skills.as_ref().map(|x| x.item), l.gear.as_ref().map(|x| x.item));
    let staged = (l.skills.as_ref().is_some_and(|x| x.by_stage), l.gear.as_ref().is_some_and(|x| x.by_stage));
    let is = |a: &Option<String>, t: &str| a.as_deref() == Some(t);
    // A second click on what you picked lets go of it again.
    let of_skills = || skills.iter().map(|x| {
        let (t, used) = (x.title.clone(), now_skills.is_some_and(|n| std::ptr::eq(n, *x)));
        let to = if linked && can { if is(&p.skills, &t) && p.gear.is_none() { Pick::default() } else { Pick { skills: Some(t.clone()), gear: None } } }
        else if is(&p.skills, &t) { Pick { skills: None, ..p.clone() } }
        // Picked apart the gear stays as it is, or it would go along with its namesake.
        else { Pick { skills: Some(t.clone()), gear: p.gear.clone().or_else(|| now_gear.filter(|_| can).map(|g| g.title.clone())) } };
        (t.clone(), used, hint(used, is(&p.skills, &t), staged.0), Go::Pick(to))
    }).collect::<Vec<_>>();
    let of_gear = || gear.iter().map(|x| {
        let (t, used) = (x.title.clone(), now_gear.is_some_and(|n| std::ptr::eq(n, *x)));
        let to = Pick { gear: if is(&p.gear, &t) { None } else { Some(t.clone()) }, ..p.clone() };
        (t.clone(), used, hint(used, is(&p.gear, &t), staged.1), Go::Pick(to))
    }).collect::<Vec<_>>();
    let mode = |hand: bool, stage: bool| if hand { Mode::ByHand } else if stage { Mode::ByLevel } else { Mode::Plain };
    let any = p != Pick::default();
    let mut out = vec![];
    if if can { linked } else { skills.len() < 2 || gear.len() < 2 } {
        if skills.len() > 1 { out.push(Strip { label: "", mode: mode(any, staged.0), sets: of_skills() }) }
        else if gear.len() > 1 { out.push(Strip { label: "", mode: mode(any, staged.1), sets: of_gear() }) }
    } else {
        let all = !can || linked;
        out.push(Strip { label: "Gems", mode: mode(if all { any } else { p.skills.is_some() }, staged.0), sets: of_skills() });
        out.push(Strip { label: "Gear", mode: mode(if all { any } else { p.gear.is_some() }, staged.1), sets: of_gear() });
    }
    if trees.len() > 1 && l.tree.map(|t| &t.title) != now_skills.map(|x| &x.title) {
        out.push(Strip { label: "Tree", mode: Mode::Plain, sets: trees.iter().map(|t| {
            let used = l.tree.is_some_and(|n| std::ptr::eq(n, *t));
            (t.title.clone(), used, if used { "The tree your passive points are on. Click to open it" } else { "Open this tree" }, Go::Tree(t.title.clone()))
        }).collect() })
    }
    (out, can, linked)
}

impl BuildsWindow {
    pub(super) fn open_tree(&mut self, _title: &str, _yours: bool, cx: &mut Context<Self>) { cx.notify() }
    /// What Use build does, or why there is nothing to do.
    pub(super) fn use_hint(s: &Shown, used: bool) -> String {
        if used { return "Other windows use this build".into() }
        let now = s.active().map_or("no build".into(), |r| format!("\"{}\"", name_of(r)));
        format!("Preview: other windows use {now}. Use build to make them use this one")
    }
    pub(super) fn detail(&mut self, s: &Shown, b: &Build, look: &Look, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (rel, used) = (b.e.rel_path.clone(), s.active() == Some(&b.e.rel_path));
        let feature = self.feature.clone();
        let act = move |what: Do| { let feature = feature.clone(); move |_: &ClickEvent, _: &mut Window, _: &mut App| feature.act(what.clone()) };
        let hint = Self::use_hint(s, used);
        let name: SharedString = b.e.name.clone().into();
        let head = div().flex().flex_none().items_center().gap(px(6.)).h(px(32.)).pl(px(PAD)).pr(px(8.)).border_b_1().border_color(LINE)
            .child(div().placed("build-name").min_w_0().truncate().label(LG).text_color(GOLD).children(word(|| name.clone())).child(name))
            .children((!used).then(|| div().placed("preview").flex_none().label(XS).text_color(FAINT).child("preview").tooltip(tip(hint.clone()))))
            .child(div().ml_auto().child(icon_button("detail-close", '\u{f00d}', "Close").on_click(act(Do::Pick(None)))));
        let open = if let Look::Is(o) = look { Some(o.clone()) } else { None };
        let use_it = button("use-build").placed("use-build").h(woke_ui::look::tall(22.)).gap(px(5.)).tooltip(tip(hint))
            .map(|d| if used { d.opacity(0.6).child(icon('\u{f058}', XS)).child("In use") } else { d.bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).shadow(vec![shadow(0., 0., 0., 1., ACCENT, false), shadow(0., 0., 10., 0., Rgba { a: 0.55, ..ACCENT }, false)]).child("Use build").on_click(act(Do::Use(rel.clone()))) });
        let out = || icon('\u{f35d}', XS);
        let tree = open.as_ref().and_then(|o| { let l = o.loadout(); l.tree.or(o.trees().first().copied()).map(|t| t.title.clone()) });
        let entries = self.more_menu(s, &rel, cx);
        let row = div().flex().flex_none().items_center().gap(px(6.)).px(px(PAD)).pt(px(8.)).pb(px(6.)).child(use_it)
            .child(button("open-pob").placed("open-pob").h(woke_ui::look::tall(22.)).gap(px(5.)).child(out()).child("Open in PoB").on_click(act(Do::OpenInPob(rel.clone()))))
            .children(tree.map(|t| button("open-tree").placed("open-tree").h(woke_ui::look::tall(22.)).child(icon('\u{f542}', XS)).tooltip(tip("This loadout's passive tree")).on_click(cx.listener(move |this, _, _, cx| this.open_tree(&t, false, cx)))))
            .child(ghost("more").relative().child(self.more.mark()).child(icon('\u{f141}', XS)).tooltip(tip("More")).on_click(opener(&self.more, &self.at.popups, "more".into(), move |p| menu(p, entries.clone()))));

        let mut all = vec![tab(Tab::Levelling, "Leveling"), tab(Tab::Gear, "Gear")];
        if s.others.filter_tab { all.push(tab(Tab::Filter, "Filter")) }
        all.push(tab(Tab::Notes, "Notes"));
        if s.others.trades_tab { all.push(tab(Tab::Trades, "Trades")) }
        // PoE 1: only with the stash reader on, which reads your character.
        let own = s.poe2 || s.character.signed_in;
        if own { all.push(tab(Tab::Character, "Character")) }
        // Its tab went, with a sign-out or a switch in Settings.
        if match self.tab { Tab::Character => !own, Tab::Filter => !s.others.filter_tab, Tab::Trades => !s.others.trades_tab, _ => false } { self.tab = Tab::Levelling }
        let me = cx.weak_entity();
        let pick = on(move |t: Tab, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.keep_notes(); this.tab = t; this.detail.set_offset(Default::default()); cx.notify() }); });
        let bar = tabs("build-tabs", &self.tab, all, woke_ui::look::art(s.poe2), pick, w, cx);

        let who: Vec<&str> = s.mine()["followChars"].as_object().into_iter().flatten().filter(|(_, r)| **r == *rel).map(|(n, _)| n.as_str()).collect();
        let said = match &s.trouble {
            Some(t) => Some(div().placed("trouble").text_color(DOWN).child(t.clone())),
            None if !who.is_empty() => Some(div().placed("followers").text_color(DIM).child(format!("Active while {} {} up", who.join(", "), if who.len() > 1 { "level" } else { "levels" }))),
            None => None,
        };
        let unread = if let Look::Unread(e) = look {
            Some(banner(Tone::Error, format!("Couldn't read this build. {e}"), vec![
                button("again").child("Try again").on_click(act(Do::Pick(Some(rel.clone())))).into_any_element(),
                ghost("unread-pob").child(out()).child("Open in PoB").on_click(act(Do::OpenInPob(rel.clone()))).into_any_element(),
            ]))
        } else { None };
        let mut body = div().placed("detail-body").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(&self.detail).px(px(PAD)).pt(px(4.)).pb(px(10.));
        if matches!(look, Look::Reading) { body = body.child(div().mx(px(-PAD)).child(skeleton("build-loading", 8))) }
        if let Some(o) = &open {
            let l = o.loadout();
            body = body.children(o.old_tree.clone().map(|t| div().placed("old-tree").flex_none().num(XS).text_color(WARN).child(t))).children(self.stats(o, &l));
            if matches!(self.tab, Tab::Levelling | Tab::Gear) { body = body.children(self.strips(s, o, &l, cx)) }
            body = body.child(match self.tab {
                Tab::Levelling => self.levelling(s, o, &l, cx),
                Tab::Gear => self.gear(s, o, &l, cx),
                Tab::Filter => self.rules(s, o, &l, used, cx),
                Tab::Notes => self.notes(s, o, w, cx),
                Tab::Trades => self.trades(s, o, b, cx),
                Tab::Character => self.character(s, o, cx),
            });
        }
        div().placed("detail").flex().flex_col().flex_1().min_w_0().min_h_0().body(MD).border_l_1().border_color(LINE).child(head).child(row).child(div().flex_none().px(px(PAD)).child(bar))
            .children(said.map(|d| div().flex_none().px(px(PAD)).pt(px(4.)).num(XS).child(d))).children(unread).child(body).into_any_element()
    }
    fn more_menu(&self, s: &Shown, rel: &str, cx: &mut Context<Self>) -> Vec<Entry> {
        let act = |what: Do| move |this: &mut Self, _: &mut Window, _: &mut Context<Self>| this.feature.act(what.clone());
        let mut out: Vec<Entry> = vec![self.says("Show file", '\u{f07c}', cx, act(Do::ShowFile(rel.into()))).into()];
        if !s.poe2 {
            out.push(self.says("Jewel searcher: Megalomaniac", '\u{e4e2}', cx, act(Do::JewelSearch(rel.into(), false))).into());
            out.push(self.says("Jewel searcher: Forbidden Flame and Flesh", '\u{f06d}', cx, act(Do::JewelSearch(rel.into(), true))).into());
        }
        let name = &s.me.name;
        if !name.is_empty() {
            let mine = s.mine()["followChars"][name] == *rel;
            out.push(self.says(if mine { format!("Stop following {name}") } else { format!("Follow {name}") }, if mine { '\u{f127}' } else { '\u{f0c1}' }, cx, act(Do::Follow(rel.into(), !mine))).into());
        }
        out
    }
    /// What PoB worked out when it saved the file, for the sets that were on then.
    fn stats(&self, o: &Open, l: &Loadout) -> Option<AnyElement> {
        let cells = stat_cells(&o.d.summary.stats);
        if cells.is_empty() { return None }
        let set = &o.d.stats_set;
        let elsewhere = !set.is_empty() && real(&o.d.skill_sets).len() > 1 && l.skills.as_ref().is_none_or(|x| x.item.title != *set);
        let one = |label: &'static str, v: AnyElement| div().flex().flex_col().flex_none().whitespace_nowrap().child(v).child(div().label(SM).text_color(FAINT).child(label));
        Some(div().placed("stats").flex().flex_none().flex_wrap().gap_x(px(16.)).gap_y(px(2.)).pt(px(2.)).pb(px(6.)).border_b_1().border_color(LINE_SOFT).children(cells.into_iter().map(|c| match c {
            Cell::Number(k, v) => one(k, div().num(MD).when(k == "Life", |d| d.text_color(gpui::rgb(0xe0675a))).when(k == "ES", |d| d.text_color(gpui::rgb(0x8fb4e8))).child(v).into_any_element()),
            Cell::Resists(r) => one("Res", div().flex().num(MD).children(LIFE.iter().zip(r).enumerate().flat_map(|(i, ((name, ink), v))| {
                let low = v < CAP;
                [(i > 0).then(|| div().px(px(3.)).text_color(FAINT).child("/").into_any_element()),
                 Some(div().id(*name).text_color(gpui::rgb(*ink)).when(low, |d| d.border_b_2().border_color(WARN)).child(v.to_string()).tooltip(tip(if low { format!("{name} {v}%: under {CAP}%") } else { format!("{name} {v}%") })).into_any_element())]
            }).flatten()).into_any_element()),
        })).children(elsewhere.then(|| small(format!("Saved for {set}")).w_full()))
            .tooltip(tip(if set.is_empty() { "Saved in PoB".into() } else { format!("Saved in PoB for {set}") })).into_any_element())
    }
    fn strips(&self, s: &Shown, o: &Open, l: &Loadout, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (all, can, linked) = strips(s, o, l);
        all.into_iter().enumerate().map(|(n, x)| {
            let rel = o.rel.clone();
            let mark = |d: gpui::Div| d.flex().flex_none().items_center().justify_center().w(px(22.)).border_r_1().border_color(LINE_STRONG);
            let mode = match x.mode {
                Mode::ByHand => { let rel = rel.clone(); Some(mark(div()).placed("by-hand").text_color(ACCENT).cursor_pointer().reach().hover(|s| s.bg(LINE_SOFT)).child(icon('\u{f08d}', px(10.))).tooltip(tip("Picked by hand. Click to follow your level again"))
                    .on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::SetPick(rel.clone(), Pick::default()))))) }
                Mode::ByLevel => Some(mark(div()).placed("by-level").text_color(DIM).child(icon('\u{f3bf}', px(10.))).tooltip(tip("Follows your level. Click a set to keep it"))),
                Mode::Plain => None,
            };
            let last = x.sets.len().saturating_sub(1);
            let sets = x.sets.into_iter().enumerate().map(|(i, (title, lit, hint, go))| {
                let (rel, text) = (rel.clone(), SharedString::from(title));
                div().placed(("set", i)).flex_none().max_w_full().truncate().px(px(9.)).py(px(2.)).label(SM).cursor_pointer().reach().when(i < last, |d| d.border_r_1().border_color(LINE_SOFT))
                    .map(|d| if lit { d.bg(ACCENT).text_color(gpui::rgb(0x1a1208)) } else { d.text_color(DIM).hover(|s| s.text_color(FG).bg(LINE_SOFT)) }).children(word(|| text.clone())).child(text).tooltip(tip(hint))
                    .on_click(cx.listener(move |this, _, _, cx| match &go { Go::Pick(p) => this.feature.act(Do::SetPick(rel.clone(), p.clone())), Go::Tree(t) => this.open_tree(t, false, cx) }))
            }).collect::<Vec<_>>();
            let link = (can && n == 0).then(|| { let rel = rel.clone(); icon_button("link-sets", if linked { '\u{f0c1}' } else { '\u{f127}' }, if linked { "Gems and gear move together. Click to pick them apart" } else { "Gems and gear are picked apart. Click to move them together" })
                .when(linked, |d| d.text_color(ACCENT)).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Unlink(rel.clone(), linked)))) });
            div().placed(("strip", n)).flex().flex_none().items_center().gap(px(6.)).pt(px(4.)).min_w_0()
                .children((!x.label.is_empty()).then(|| div().flex_none().w(woke_ui::look::wide(38.)).label(SM).text_color(FAINT).child(x.label)))
                .child(div().flex().flex_wrap().min_w_0().border_1().border_color(LINE_STRONG).rounded(px(2.)).overflow_hidden().bg(PANEL_2).children(mode).children(sets)).children(link).into_any_element()
        }).collect()
    }
}
/// A build's name, by its file.
pub fn name_of(rel: &str) -> &str { let r = without_xml(rel); r.rsplit_once('/').map_or(r, |x| x.1) }
