//! The profile in use, in the title bar, and its menu (ProfileSwitcher.vue).
use woke_ui::places::Placed as _;
use crate::model::Filter;
use crate::pages::PageCx;
use crate::parts::bits::{Spot, ghost};
use crate::parts::on;
use crate::parts::popup::{Entry, item, menu};
use crate::share_box::ShareBox;
use gpui::{AnyElement, App, Entity, Focusable, Window, div, prelude::*, px};
use woke_loot::LEVEL_NAMES;
use woke_ui::text_input::{Field, FieldEvent, well};
use crate::look::*;
use woke_ui::widgets::{button, tip};

/// Naming or removing one, asked in the title bar.
#[derive(Clone, PartialEq)]
pub enum Asking { New, Copy(String), Rename(u64), Remove(u64) }
pub struct Ask { now: Option<Asking>, field: Option<Entity<Field>>, problem: Option<String> }

pub fn new(cx: &mut App) -> Entity<Ask> { cx.new(|_| Ask { now: None, field: None, problem: None }) }
impl Ask {
    pub fn any(&self) -> bool { self.now.is_some() }
    pub fn stop(&mut self, cx: &mut gpui::Context<Self>) { (self.now, self.field, self.problem) = (None, None, None); cx.notify() }
}
fn start(ask: &Entity<Ask>, filter: &Entity<Filter>, what: Asking, name: &str, window: &mut Window, cx: &mut App) {
    let field = cx.new(|cx| { let mut f = Field::new("Name", window, cx); f.set(name, cx); f });
    let filter = filter.clone();
    ask.update(cx, |a, cx| {
        cx.subscribe_in(&field, window, move |a: &mut Ask, _, e: &FieldEvent, _, cx| if matches!(e, FieldEvent::Submit) { done(a, &filter, cx) }).detach();
        (a.now, a.field, a.problem) = (Some(what.clone()), Some(field.clone()), None);
        cx.notify();
    });
    if !matches!(what, Asking::Remove(_)) { let h = field.read(cx).focus_handle(cx); window.focus(&h, cx) }
}
fn done(a: &mut Ask, filter: &Entity<Filter>, cx: &mut gpui::Context<Ask>) {
    let name = a.field.as_ref().map(|f| f.read(cx).text().trim().to_string()).unwrap_or_default();
    let Some(now) = a.now.clone() else { return };
    let own = if let Asking::Rename(id) = now { Some(id) } else { None };
    if !matches!(now, Asking::Remove(_)) {
        a.problem = filter.read(cx).profiles.name_problem(&name, own);
        if a.problem.is_some() { return cx.notify() }
    }
    filter.update(cx, |f, cx| match now {
        Asking::New => f.add_profile(&name, false, cx),
        Asking::Copy(_) => f.add_profile(&name, true, cx),
        Asking::Rename(id) => f.rename_profile(id, &name, cx),
        Asking::Remove(id) => f.delete_profile(id, cx),
    });
    a.stop(cx);
}

fn chip() -> gpui::Stateful<gpui::Div> { div().placed("profile").flex().items_center().gap(px(6.)).max_w(px(224.)).px(px(9.)).py(px(1.)).rounded(px(2.)).border_1().border_color(ca(0xc8a565, 0.7)).bg(ca(0xc8a565, 0.18)).body(SM).text_color(c(0xf2d79e)) }

pub fn switcher(p: &PageCx, ask: &Entity<Ask>, share: &Entity<ShareBox>, cx: &App) -> AnyElement {
    let f = p.filter.read(cx);
    let a = ask.read(cx);
    let active = f.profiles.active();
    let name = f.profile_name(active);
    let stop = { let ask = ask.clone(); move || ghost("cancel").child("Cancel").on_click({ let ask = ask.clone(); move |_, _, cx| ask.update(cx, |a, cx| a.stop(cx)) }) };
    let go = |words: &'static str| { let (ask, filter) = (ask.clone(), p.filter.clone()); button("go").child(words).on_click(move |_, _, cx| ask.update(cx, |a, cx| done(a, &filter, cx))) };
    if let Some(Asking::Remove(id)) = &a.now {
        return div().flex().items_center().gap(px(6.)).body(SM).child(format!("Remove {}? Its file stays in your filter folder.", f.profile_name(*id))).child(go("Remove")).child(stop()).into_any_element();
    }
    if let (Some(now), Some(field)) = (&a.now, &a.field) {
        return div().flex().items_center().gap(px(6.)).body(SM).children(a.problem.clone().map(|t| div().text_color(WARN).child(t)))
            .child(well(true).flex().items_center().w(px(176.)).h(woke_ui::look::tall(24.)).px(px(7.)).child(field.clone()))
            .child(go(if matches!(now, Asking::Rename(_)) { "Rename" } else { "Add" })).child(stop()).into_any_element();
    }
    if f.switching {
        // Not to be picked again until it's in.
        return chip().opacity(0.6).child(icon('\u{f110}', XS)).child(div().min_w_0().truncate().child(name)).into_any_element();
    }
    let spot = Spot::default();
    let says = format!("{name} · Our filter · {}\nSaves to {}\nIn use. Click for your other profiles, or to add, rename, share or remove one.", LEVEL_NAMES[f.level()], f.file());
    let (popups, filter, ask, share, at) = (p.popups.clone(), p.filter.clone(), ask.clone(), share.clone(), spot.clone());
    let open = std::rc::Rc::new(move |cx: &mut App| {
            let (filter, ask, share, inner) = (filter.clone(), ask.clone(), share.clone(), popups.clone());
            popups.update(cx, |p, cx| p.toggle("profiles", at.under(), cx, move |_, cx| {
                let f = filter.read(cx);
                let (active, list) = (f.profiles.active(), f.profiles.list());
                let name = f.profile_name(active);
                let ask_for = |what: Asking, text: String| { let (ask, filter) = (ask.clone(), filter.clone()); on(move |(), w: &mut Window, cx: &mut App| start(&ask, &filter, what.clone(), &text, w, cx)) };
                let mut out: Vec<Entry> = list.iter().filter_map(|p| p["id"].as_u64()).map(|id| {
                    let filter = filter.clone();
                    item(f.profile_name(id), on(move |(), _: &mut Window, cx: &mut App| { filter.update(cx, |f, cx| { f.switch_profile(id, cx); }) })).sign('\u{f362}').checked(id == active).off(id == active)
                        .title(if id == active { "In use".to_string() } else { "Switch to it; the game loads it too.".into() }).into()
                }).collect();
                out.push(Entry::Line);
                out.push(item("New profile", ask_for(Asking::New, f.profiles.new_name())).sign('\u{f067}').into());
                out.push(item(format!("Copy of “{name}”"), ask_for(Asking::Copy(name.clone()), f.profiles.copy_name(&name))).sign('\u{f24d}').into());
                out.push(item(format!("Rename “{name}”"), ask_for(Asking::Rename(active), name.clone())).sign('\u{f304}').into());
                let shares = |import: bool| { let share = share.clone(); on(move |(), w: &mut Window, cx: &mut App| share.update(cx, |s, cx| s.start(import, w, cx))) };
                out.push(item(format!("Share “{name}”…"), shares(false)).sign('\u{f1e0}').into());
                out.push(item("Import a shared filter…", shares(true)).sign('\u{f56f}').into());
                out.push(item(format!("Remove “{name}”"), ask_for(Asking::Remove(active), String::new())).sign('\u{f2ed}').ink(DOWN).off(list.len() < 2).into());
                menu(&inner, out)
            }));
    });
    chip().cursor_pointer()
        .relative().child(crate::tour::mark("profiles")).child(spot.mark()).child(div().min_w_0().truncate().child(name)).child(icon('\u{f0d7}', XS)).when(!p.popups.read(cx).is_open("profiles"), |d| d.tooltip(tip(says)))
        .on_mouse_down(gpui::MouseButton::Right, { let open = open.clone(); move |_, _, cx| open(cx) }).on_click(move |_, _, cx| open(cx)).into_any_element()
}
