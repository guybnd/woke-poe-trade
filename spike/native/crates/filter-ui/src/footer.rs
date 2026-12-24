//! What isn't saved yet, the file, and what saves it (FilterEditor.vue's foot).
use woke_ui::places::Placed as _;
use crate::level::{choice_label, copy_choices};
use crate::move_log::day_of;
use crate::nav::Tab;
use crate::pages::PageCx;
use crate::parts::bits::{Spot, ghost, info};
use crate::parts::on;
use crate::parts::popup::{Entry, item, menu};
use crate::model::Filter;
use crate::review::{day_label, time_text};
use gpui::{AnyElement, App, Context, Div, Entity, Stateful, Window, div, prelude::*, px};
use woke_loot::LEVEL_NAMES;
use crate::look::*;
use woke_ui::widgets::{button, tip};

const NO_APP: &str = "A frozen copy of your filter for when woke isn't running. Woke never rewrites it, and your woke filter stays as it is.\n- Keeps your changes, build rules and the safety net at today's prices.\n- Pick its Strictness as you save it: yours, or looser for weeks off as prices drift. League start's looser rules aren't in it.\n- Pick it in the game's item filter list. Back in woke, the loot filter icon offers Switch back.";

struct Changes(Vec<String>);
impl Render for Changes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let more = self.0.len().saturating_sub(12);
        div().flex().flex_col().w(px(320.)).gap(px(1.)).px(px(8.)).py(px(6.)).bg(TIP_BG).border_1().border_color(ACCENT).rounded(px(2.)).num(SM).text_color(FG)
            .child(div().text_color(DIM).child("Since your last save")).children(self.0.iter().take(12).cloned().map(|l| div().truncate().child(l)))
            .when(more > 0, |d| d.child(div().text_color(FAINT).child(format!("…and {more} more. Click for all of them"))))
    }
}

/// Opens where the filters are.
pub fn folder(filter: &Entity<Filter>, cx: &App) -> Stateful<Div> {
    let (dir, in_game) = { let f = filter.read(cx); (f.folder(), f.disk_in_game()) };
    ghost("folder").child(icon('\u{f07c}', SM)).on_click(move |_, _, cx| { if !in_game { let _ = std::fs::create_dir_all(&dir); } cx.reveal_path(&dir) })
}
pub fn footer(p: &PageCx, cx: &App) -> AnyElement {
    let f = p.filter.read(cx);
    let changes = f.unsaved();
    let dirty = f.dirty();
    let left = if dirty {
        let (n, nav) = (changes.len(), p.nav.clone());
        div().flex().items_center().gap(px(8.)).child(div().size(px(8.)).rounded_full().bg(ACCENT))
            .child(div().px(px(5.)).border_1().border_color(ACCENT).rounded(px(2.)).num(XS).semibold().text_color(GOLD_HI).child("UNSAVED"))
            .when(n > 0, |d| d.child(div().placed("changes").border_b_1().border_dashed().border_color(DIM).cursor_pointer().child(format!("{n} change{}", if n == 1 { "" } else { "s" }))
                .tooltip(move |_, cx| { let c = changes.clone(); cx.new(|_| Changes(c)).into() }).on_click(move |_, _, cx| nav.update(cx, |n, cx| n.go(Tab::History, None, cx)))))
    } else { div() };
    let copied = f.copied.as_ref().map(|x| format!("Saved {}, {}{}", x.name, LEVEL_NAMES[x.level], if x.no_start { " · League start: not included" } else { "" }));
    let saved = f.last_save().is_some();
    let file = div().flex().min_w_0().items_center().text_color(DIM).child(div().placed("file").truncate().child(f.file()).tooltip(tip("The file Save writes"))).map(|d| if dirty { d } else if f.waits_for_reload() {
        let how = if f.new_file_steps().is_some() { "To use it, in Options › Game, press Reload next to Item Filter, then press Reload now" } else { "Press Reload now to use it" };
        d.child(div().placed("waits").flex_none().whitespace_nowrap().child(" · not in game yet").tooltip(tip(how)))
    } else if saved { d.child(" · saved") } else { d });
    let undo = f.undo_label().map(|l| {
        let filter = p.filter.clone();
        ghost("undo").child(icon('\u{f0e2}', XS)).child("Undo").child(div().max_w(px(224.)).truncate().opacity(0.75).child(l.to_string())).child(div().num(XS).text_color(FAINT).child("Ctrl Z"))
            .tooltip(tip(format!("Undo: {l} (Ctrl + Z)"))).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.undo(cx)))
    });
    let discard = (dirty && saved).then(|| { let filter = p.filter.clone(); ghost("discard").text_color(DOWN).child("Discard").tooltip(tip("Back to what your last save wrote; Undo brings it all back")).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.discard(cx))) });
    let folder = folder(&p.filter, cx).tooltip(tip("Open the filter folder"));
    let old = Spot::default();
    let before = (!f.before.is_empty()).then(|| {
        let (popups, filter, at) = (p.popups.clone(), p.filter.clone(), old.clone());
        ghost("before").child(old.mark()).child(icon('\u{f1da}', SM)).when(!p.popups.read(cx).is_open("before"), |d| d.tooltip(tip("Filters that were in the game's folder before woke wrote over them. Pick one to put it back."))).on_click(move |_, _, cx| {
            let (filter, inner) = (filter.clone(), popups.clone());
            popups.update(cx, |p, cx| p.toggle("before", at.under(), cx, move |_, cx| {
                let now = crate::store::now();
                let lines = filter.read(cx).before.iter().map(|b| {
                    let (f, b2) = (filter.clone(), b.clone());
                    item(format!("{} · {}, {}", crate::new_file::listed_as(&b.name()), day_label(&day_of(b.at), now), time_text(b.at)), on(move |(), _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.put_file_back(&b2, cx))))
                        .sign('\u{f0e2}').title(format!("Kept before woke wrote over it. Goes back to {}", b.path.display())).into()
                });
                menu(&inner, std::iter::once(Entry::Head("Put an old filter back".into())).chain(lines).collect())
            }));
        })
    });
    let spot = Spot::default();
    let offline = {
        let (popups, filter, at) = (p.popups.clone(), p.filter.clone(), spot.clone());
        ghost("offline").when(!f.ready(), |d| d.opacity(0.5)).child(spot.mark()).child(crate::tour::mark("offline")).child("Offline copy").when(!p.popups.read(cx).is_open("offline"), |d| d.tooltip(tip("Save a copy: pick its Strictness"))).on_click(move |_, _, cx| {
            let (filter, inner) = (filter.clone(), popups.clone());
            popups.update(cx, |p, cx| p.toggle("offline", at.under(), cx, move |_, cx| {
                let level = filter.read(cx).level();
                menu(&inner, copy_choices(level).into_iter().map(|c| { let f = filter.clone(); Entry::from(item(choice_label(c), on(move |(), _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.offline_copy(c.0, cx))))) }).collect())
            }));
        })
    };
    // The game reads a filter only when told to.
    let can = f.reload();
    let copy = can.clone().zip(f.copied.clone().filter(|c| !c.created)).map(|(r, c)| ghost("use-copy").child("Use it now").tooltip(tip("Type /itemfilter in chat now to play on the offline copy")).on_click({ let dir = f.folder(); move |_, _, cx| r(&dir.join(&c.name), cx) }));
    let again = can.clone().filter(|_| saved && !dirty).map(|_| { let filter = p.filter.clone(); ghost("reload").child("Reload now").tooltip(tip("Type /itemfilter in chat now to reload the saved filter")).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.reload_now(cx))) });
    let offered = f.copied.is_none();
    let save = {
        let filter = p.filter.clone();
        button("save").border_color(ACCENT).text_color(GOLD_HI).when(f.saving || !f.ready(), |d| d.opacity(0.5)).child(if can.is_some() { "Save + reload" } else { "Save" }).child(div().pl(px(6.)).num(XS).opacity(0.7).child("Ctrl S"))
            .tooltip(tip("Ctrl + S")).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.save(cx)))
    };
    div().flex().flex_none().items_center().gap(px(8.)).min_h(px(38.)).px(px(12.)).py(px(5.)).border_t_1().border_color(LINE).num(SM).when(dirty, |d| d.bg(ca(0xc8a565, 0.12))).relative().child(crate::tour::mark("footer"))
        .child(left).child(file).children(copied.map(|t| div().text_color(UP).child(t))).child(div().flex_1())
        .children(undo).children(discard).child(folder).children(before).children(copy).when(offered, |d| d.child(offline).child(info("no-app", NO_APP))).children(again).child(save).into_any_element()
}
/// How the app has the game read a filter file, by name; none until it can.
pub mod woke_reload { /// The file, with its folder.
    pub type Reload = std::rc::Rc<dyn Fn(&std::path::Path, &mut gpui::App)>; }
