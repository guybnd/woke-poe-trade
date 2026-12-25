//! The Filter, Notes and Trades tabs: what your loot filter, your own notes,
//! the Regex library and the Trade searches keep of a build.
use super::BuildsWindow;
use super::bits::{caps, caps_row, dim, small};
use super::detail::name_of;
use crate::change::regex_folder;
use crate::feature::{Build, Do, Shown};
use crate::open::Open;
use crate::others::{Regex, folders, searches_in};
use gpui::{AnyElement, App, ClipboardItem, Context, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px};
use std::time::Duration;
use woke_base::time::now_ms;
use woke_net::prices::units::ago_phrase;
use woke_pob::in_use::{Loadout, real};
use woke_pob::model::note_runs;
use woke_searches::feature::{Do as Search, Where};
use woke_tree::paths;
use woke_ui::parts::bits::{icon_button, info, keys, switch};
use woke_ui::parts::choose::choose;
use woke_ui::parts::entry::lines_box;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, open_menu};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{empty_with, sign};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};

/// Your notes are saved this long after the last key.
const TYPED: Duration = Duration::from_millis(600);

impl BuildsWindow {
    // ---- the loot filter ----

    pub(super) fn rules(&mut self, s: &Shown, o: &Open, l: &Loadout, used: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(r) = &s.others.filter else { return empty_with(Some(sign('\u{f0b0}')), "Add the Loot filter editor to put rules for this build into your loot filter.", vec![]).into_any_element() };
        let from = (!used).then(|| div().placed("rules-from").text_color(DIM).child(format!("· from {}", s.active().map_or("no build", name_of))).tooltip(tip(Self::use_hint(s, used))));
        let head = caps_row().child("Loot filter rules").children(from).child(info("rules-info", "Rules from the build in use go at the top of your saved filter copy. Save in the loot filter editor to write them."))
            .children(r.hotkey.as_ref().map(|k| div().id("rules-key").ml_auto().child(keys(k)).tooltip(tip("Opens the loot filter editor, where Save writes them"))));
        let (skills, gear) = (l.skills.as_ref().map(|x| &x.item.title), l.gear.as_ref().map(|x| &x.item.title));
        let sets = skills.filter(|_| used && real(&o.d.skill_sets).len() > 1).map(|t| div().pb(px(4.)).text_color(DIM).child(format!("Uses {t}{}.", gear.filter(|g| *g != t).map_or(String::new(), |g| format!(" and {g}")))));
        div().placed("rules").flex().flex_col().flex_none().child(head).children(sets).children(r.all.iter().map(|&(key, words, lit)| {
            div().placed(key).flex().flex_none().items_center().justify_between().gap(px(12.)).py(px(4.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().reach().hover(|s| s.bg(LINE_SOFT))
                .child(words).child(switch("switch", lit)).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Rule(key, !lit))))
        })).into_any_element()
    }

    // ---- notes ----

    /// What was typed last goes to the settings now.
    pub(super) fn keep_notes(&mut self) { if let Some((rel, text, _)) = self.typed.take() { self.feature.act(Do::Notes { poe2: self.at.poe2, rel, text }) } }
    pub(super) fn notes(&mut self, s: &Shown, o: &Open, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.typed.as_ref().is_some_and(|t| t.0 != o.rel) { self.keep_notes() }
        let now = self.typed.as_ref().map_or_else(|| s.mine()["myNotes"][&o.rel].as_str().unwrap_or("").to_string(), |t| t.1.clone());
        let (me, rel) = (cx.weak_entity(), o.rel.clone());
        let set = on(move |text: String, _: &mut Window, cx: &mut App| {
            let _ = me.update(cx, |this, cx| {
                let wait = cx.spawn(async move |this, cx| { cx.background_executor().timer(TYPED).await; let _ = this.update(cx, |this, _| this.keep_notes()); });
                this.typed = Some((rel.clone(), text, wait));
            });
        });
        let mine = lines_box(SharedString::from(format!("notes {}", o.rel)), &now, "What to buy next, what to swap at which act…", set, w, cx);
        let raw = if o.d.notes_raw.is_empty() { &o.d.notes } else { &o.d.notes_raw };
        let out = div().placed("notes").flex().flex_col().flex_none().child(caps_row().child("Your notes").child(info("notes-info", "Kept by this app, not in the build file: PoB rewrites the whole file when it saves.")))
            .child(div().placed("my-notes").child(mine)).child(caps("Regex")).child(self.regexes(s, &o.rel, w, cx));
        if o.d.notes.is_empty() { return out.child(small("No notes in the build file.").pt(px(8.))).into_any_element() }
        out.child(caps("From the build")).child(div().placed("build-notes").text_color(DIM).child(coloured(raw))).into_any_element()
    }
    fn regexes(&mut self, s: &Shown, rel: &str, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let all = s.others.regexes(rel);
        let none = all.is_empty();
        let rows = all.into_iter().enumerate().map(|(i, r)| self.one_regex(i, r, rel, cx)).collect::<Vec<_>>();
        let mut out = div().placed("regexes").flex().flex_col().flex_none().gap(px(4.)).children(rows);
        // Another build's: closed.
        self.regex.take_if(|r| r.0 != rel);
        if let Some((_, name, text)) = self.regex.clone() {
            let boxed = |f: &gpui::Entity<Field>, w: &Window, cx: &App| well(f.read(cx).is_focused(w)).flex().flex_1().min_w_0().items_center().h(woke_ui::look::tall(24.)).px(px(6.)).child(div().flex_1().min_w_0().child(f.clone()));
            let empty = text.read(cx).text().trim().is_empty();
            out = out.child(div().flex().child(boxed(&name, w, cx))).child(div().flex().items_center().gap(px(4.)).child(boxed(&text, w, cx))
                .child(button("regex-add").h(woke_ui::look::tall(24.)).when(empty, |d| d.opacity(0.5)).child("Add").on_click(cx.listener(|this, _, _, cx| this.add_regex(cx)))));
        }
        if !s.others.regexes_on { return out.child(small("Turn on the Regex library in Settings › Modules to keep regexes here.")).into_any_element() }
        let place = regex_folder(rel).split('/').collect::<Vec<_>>().join(" › ");
        let to = rel.to_string();
        out.child(div().flex().flex_none().items_center().gap(px(8.)).child(small(format!("{}In the Regex library under {place}", if none { "None yet. " } else { "" })).min_w_0().truncate())
            .children(self.regex.is_none().then(|| button("regex-new").h(woke_ui::look::tall(22.)).ml_auto().gap(px(5.)).child(icon('+', XS)).child("Add").on_click(cx.listener(move |this, _, w, cx| {
                let (name, text) = (cx.new(|cx| Field::new("Name, e.g. Gear to buy", w, cx)), cx.new(|cx| Field::new("\"t: \\+([5-9]\\d)% to f\"", w, cx)));
                cx.subscribe(&text, |this: &mut Self, _, e, cx| if matches!(e, FieldEvent::Submit) { this.add_regex(cx) } else { cx.notify() }).detach();
                w.focus(&gpui::Focusable::focus_handle(name.read(cx), cx), cx);
                this.regex = Some((to.clone(), name, text));
                cx.notify();
            }))))).into_any_element()
    }
    fn add_regex(&mut self, cx: &mut Context<Self>) {
        let Some((rel, name, text)) = &self.regex else { return };
        let (name, text) = (name.read(cx).text().trim().to_string(), text.read(cx).text().trim().to_string());
        if text.is_empty() { return }
        self.feature.act(Do::AddRegex(rel.clone(), name, text));
        self.regex = None;
        cx.notify();
    }
    fn one_regex(&mut self, i: usize, r: Regex, rel: &str, cx: &mut Context<Self>) -> AnyElement {
        let (copy, look, menu, id, rel) = (r.text.clone(), r.text.clone(), r.text.clone(), r.id, rel.to_string());
        let name = r.shown().to_string();
        div().placed(("regex", i)).flex().flex_none().items_center().gap(px(6.)).min_w_0().border_b_1().border_color(LINE_SOFT)
            .child(div().id("name").flex_none().max_w(gpui::relative(0.4)).truncate().child(name.clone()).tooltip(tip(name)))
            .child(div().id("text").flex_1().min_w_0().truncate().num(XS).text_color(DIM).child(r.text.clone()).tooltip(tip(r.text.clone())))
            .child(icon_button("copy", '\u{f0c5}', "Copy").on_click(cx.listener(move |_, _, _, cx| copied(&copy, cx))))
            .child(icon_button("search", '\u{f002}', "Type it into the in-game search box").on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::SearchStash(look.clone())))))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                let (a, b, rel) = (menu.clone(), menu.clone(), rel.clone());
                let all: Vec<Entry> = vec![
                    this.says("Copy", '\u{f0c5}', cx, move |_, _, cx| copied(&a, cx)).into(),
                    this.says("Search with it", '\u{f002}', cx, move |this, _, _| this.feature.act(Do::SearchStash(b.clone()))).into(),
                    Entry::Line,
                    this.says("Remove", '\u{f1f8}', cx, move |this, _, _| this.feature.act(Do::RemoveRegex(rel.clone(), id))).ink(DOWN).into(),
                ];
                open_menu("regex-menu", all, e.position, &this.at.popups, cx)
            })).into_any_element()
    }

    // ---- trade searches ----

    pub(super) fn trades(&mut self, s: &Shown, o: &Open, b: &Build, cx: &mut Context<Self>) -> AnyElement {
        let Some(kept) = &s.others.searches else { return empty_with(Some(sign('\u{f002}')), "Add the Trade searches window to keep this build's searches here.", vec![]).into_any_element() };
        let all = folders(kept);
        let folder = Some(paths::clean(s.mine()["tradeFolders"][&o.rel].as_str().unwrap_or(""))).filter(|f| all.contains(f));
        let mut picks: Vec<(String, SharedString)> = vec![(String::new(), "No folder".into())];
        picks.extend(all.into_iter().map(|f| (f.clone(), f.into())));
        let (feature, rel) = (self.feature.clone(), o.rel.clone());
        let pick = choose("trade-folder", &folder.clone().unwrap_or_default(), picks, &self.at.popups, on(move |f: String, _: &mut Window, _: &mut App| feature.act(Do::Trades(rel.clone(), (!f.is_empty()).then_some(f)))));
        let out = div().placed("trades").flex().flex_col().flex_none().gap(px(2.)).child(div().flex().items_center().gap(px(8.)).pt(px(4.)).pb(px(6.)).child(dim("Folder")).child(div().id("folder").flex_1().min_w_0().child(pick.w_full()).tooltip(tip("The saved-searches folder for this build"))));
        let Some(folder) = folder else {
            let (rel, name) = (o.rel.clone(), b.e.name.clone());
            let make = button("new-trades").child(format!("New folder \"{name}\"")).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::NewTrades(rel.clone(), name.clone()))));
            return out.child(empty_with(Some(sign('\u{f0c1}')), "Pick a saved-searches folder for this build, or make one named after it.", vec![make.into_any_element()])).into_any_element()
        };
        let found = searches_in(kept, &folder);
        if found.is_empty() { return out.child(empty_with(Some(sign('\u{f07c}')), format!("No searches in {folder} or its folders yet. Save one from the price check into this folder."), vec![])).into_any_element() }
        out.children(found.into_iter().enumerate().filter_map(|(i, (id, sub))| {
            let x = kept.get(id)?;
            let name: SharedString = if x.name.is_empty() { "Untitled search".into() } else { x.name.clone().into() };
            let open = |at: Where| cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, _| this.search(id, at));
            let inside = (!sub.is_empty()).then(|| div().id("sub").flex().items_center().gap(px(4.)).min_w_0().max_w(gpui::relative(0.4)).num(XS).text_color(FAINT).child(icon('\u{f07b}', px(9.))).child(div().min_w_0().truncate().child(sub.clone())).tooltip(tip(format!("In {folder}/{sub}"))));
            Some(div().placed(("search", i)).flex().flex_none().items_center().gap(px(4.)).border_b_1().border_color(LINE_SOFT).hover(|s| s.bg(ACCENT_SOFT))
                .child(div().placed("open-search").flex().flex_1().items_center().gap(px(6.)).min_w_0().px(px(4.)).py(px(5.)).cursor_pointer().reach().children(x.pinned.then(|| icon('\u{f08d}', XS).text_color(FAINT)))
                    .child(div().min_w_0().truncate().children(word(|| name.clone())).child(name.clone())).children(inside)
                    .child(small(ago_phrase(x.opened.map(|t| t as f64), now_ms() as f64)).ml_auto().flex_none().whitespace_nowrap()).tooltip(tip(format!("Open {} in the trade window", if x.name.is_empty() { "this search" } else { &x.name }))).on_click(open(Where::Here)))
                .child(icon_button("search-out", '\u{f35d}', "Open in your browser").on_click(open(Where::Browser)))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let all: Vec<Entry> = vec![
                        this.says("Open in the trade window", '\u{f002}', cx, move |this, _, _| this.search(id, Where::Here)).into(),
                        this.says("Open in your browser", '\u{f35d}', cx, move |this, _, _| this.search(id, Where::Browser)).into(),
                    ];
                    open_menu("search-menu", all, e.position, &this.at.popups, cx)
                })))
        })).into_any_element()
    }
    fn search(&self, id: i64, at: Where) { if let Some(h) = &self.searches { h.act(Search::Open(id, at)) } }
}
fn copied(text: &str, cx: &mut Context<BuildsWindow>) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
    cx.emit(woke_window::Say::Note("Copied".into(), None));
}
/// The build's own notes, in PoB's colours.
fn coloured(raw: &str) -> gpui::StyledText {
    let (mut text, mut looks) = (String::new(), vec![]);
    for (t, c) in note_runs(raw) {
        let from = text.len();
        text.push_str(&t);
        if let Some(c) = c { looks.push((from..text.len(), gpui::HighlightStyle { color: Some(gpui::rgb(c).into()), ..Default::default() })) }
    }
    gpui::StyledText::new(text).with_highlights(looks)
}
