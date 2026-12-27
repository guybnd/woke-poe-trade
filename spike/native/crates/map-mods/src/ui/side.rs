//! Beside the list: the stash search you take into the game (MapSearchCard.vue), and what you want from a map.
use woke_ui::parts::moves::Folds as _;
use super::bits::*;
use super::{Filter, MapModsWindow, Now, key_of};
use crate::feature::{Do, List};
use crate::library;
use crate::search::{Number, biggest};
use crate::token::{MAX_SEARCH, Min, Search, cost};
use gpui::{AnyElement, App, Context, Div, Entity, Rgba, SharedString, Subscription, Window, div, prelude::*, px};
use woke_price::maps::settings::Mode;
use woke_ui::parts::bits::{ghost, info};
use woke_ui::parts::choose::{number_or_none, segmented};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::tip;

/// The box that asks what to save a search as.
pub(super) struct Saving { name: Entity<Field>, /** What the very same search is saved as already. */ existing: Option<String>, /** The saved ones are listed. */ open: bool, text: String, folder: &'static str, _heard: Subscription }

const MINS: [Min; 8] = [Min::Quantity, Min::Rarity, Min::PackSize, Min::Currency, Min::Scarabs, Min::Maps, Min::DivCards, Min::Quality];
const REWARDS: &str = "What you want from a map.\n- **Map must have**: the lowest roll you accept, like 40 under More currency. Blank: no minimum.\n- **Must meet every / any one**: all the minimums you set, or just one of them.\n- The [[Alt + M]] card ticks each minimum; the stash search lights only maps that meet them.\n- **Juice score**: the [[Alt + M]] card scores maps 0 to 100; the squares set how much each stat counts. None lit: ignored.\n- Click a square to set it, the last lit one to lower it. The score never changes the search.";
const NUMBERS: &str = "What a waystone must have.\n- Minimums apply to Waystones to run: the stash search lights up only waystones that meet every one.\n- The map check card ([[Alt + M]] by default) shows them.\n- While the search lights up Waystones to skip, the minimums are off.";

/// The search's own text, to be read: it wraps anywhere, and scrolls when it's long.
pub(super) fn code(text: &str, none: &str) -> gpui::Stateful<Div> {
    let shown: SharedString = if text.is_empty() { none.to_owned() } else { text.to_owned() }.into();
    div().id("search-text").max_h(px(88.)).overflow_y_scroll().mono(SM).line_height(px(16.)).text_color(if text.is_empty() { DIM } else { FG }).children(word(|| shown.clone())).child(shown)
}

impl MapModsWindow {
    pub(super) fn mods_side(&mut self, n: &Now, list: List, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(s) = n.s.search(list).cloned() else { return vec![] };
        let card = self.search_card(n, list, &s, w, cx);
        let more = match list { List::Maps => Some(self.rewards(n, w, cx)), List::Waystones => Some(self.numbers(n, w, cx)), _ => None };
        std::iter::once(card).chain(more).map(|d| d.flex_none().into_any_element()).collect()
    }
    fn search_card(&mut self, n: &Now, list: List, s: &Search, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let (bad, trim) = if list.poe2() { let k = if list == List::Tablets { "tablet" } else { "waystone" }; (n.own.bad(k), n.own.trim(k)) } else { let o = n.own.options(list.mode()); (o.bad, o.trim) };
        let folder = match list { List::Maps => "Maps", List::Heist => "Heist", List::Charts => "Charts", List::Waystones => "Waystones", List::Tablets => "Tablets" };
        // Another search is another thing to save, and another tab another folder.
        if self.saving.as_ref().is_some_and(|x| x.text != s.text || x.folder != folder) { self.saving = None }
        let sides: [(bool, &'static str, Option<char>, Rgba); 2] = match list {
            List::Waystones => [(false, "Waystones to run", None, GOLD_HI), (true, "Waystones to skip", None, GOLD_HI)],
            List::Tablets => [(false, "Tablets to use", None, GOLD_HI), (true, "Tablets to skip", None, GOLD_HI)],
            _ => [(false, "Maps to run", None, GOLD_HI), (true, "Maps to skip", None, GOLD_HI)],
        };
        let light = { let tell = n.tell.clone(); segmented("highlight", bad, &sides, on(move |to: bool, _: &mut Window, _: &mut App| tell(Do::Bad(list, to)))) };
        let none = if matches!(list, List::Maps | List::Waystones) { "Rate mods or set a minimum" } else { "Rate mods to build a search" };
        let tone = if s.too_long { DOWN } else { UP };
        let long = s.len();
        let bar = div().flex().items_center().gap(px(8.)).num(XS).child(meter(long as f32 / MAX_SEARCH as f32, 3., tone))
            .child(div().id("length").flex_none().text_color(if s.too_long { DOWN } else { DIM }).child(format!("{long}/{MAX_SEARCH}")).tooltip(tip(format!("{long} of the {MAX_SEARCH} characters the stash search box takes"))));
        let text = well(false).placed("stash-search").flex().flex_col().gap(px(5.)).px(px(8.)).pt(px(6.)).pb(px(4.)).when(s.too_long, |d| d.border_color(Rgba { a: 0.6, ..DOWN })).child(code(&s.text, none)).child(bar);
        part(true).child(div().flex().flex_col().items_start().gap(px(5.)).child(group("Stash search")).child(light)).child(text).children(self.problems(list, s, cx))
            .child(if self.saving.is_some() { self.save_box(n, w, cx).into_any_element() } else { self.actions(n, list, s, trim, folder, cx).into_any_element() })
    }
    /// What doesn't fit, and what can't be found.
    fn problems(&self, list: List, s: &Search, cx: &mut Context<Self>) -> Option<Div> {
        if !s.too_long && s.dropped.is_empty() && s.missing.is_empty() { return None }
        let row = div().flex().flex_wrap().items_center().gap(px(5.));
        let row = if s.too_long {
            row.child(pill("too-long", Some(DOWN)).child(format!("+{} too long", s.len() - MAX_SEARCH))).child(div().body(SM).text_color(DIM).child("Biggest")).children(biggest(s).into_iter().enumerate().map(|(i, (key, token))| {
                let key = key.to_owned();
                pill(("biggest", i), None).cursor_pointer().reach_row().hover(|s| s.text_color(FG).border_color(LINE_STRONG)).child(div().min_w_0().max_w(px(150.)).truncate().child(key.replace('#', "N"))).child(div().num(XS).child(cost(token).to_string()))
                    .tooltip(tip(format!("{key}\nSearched as \"{token}\", {} characters. Click to show it in the list", cost(token))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        // The search has the ratings of every kind of tablet.
                        if list == List::Tablets { this.feature.act(Do::Tablet(None)) }
                        this.list_all(&key, cx);
                    }))
            }))
        } else if !s.dropped.is_empty() {
            row.child(pill("trimmed", Some(WARN)).cursor_pointer().reach_row().child(icon('\u{f0c4}', XS)).child(format!("{} trimmed", s.dropped.len())).tooltip(tip(format!("Left out to fit:\n{}\n\nClick to list them", s.dropped.join("\n"))))
                .on_click(cx.listener(|this, _, _, cx| { this.filter = Filter::Trimmed; cx.notify() })))
        } else { row };
        Some(row.when(!s.missing.is_empty(), |d| d.child(pill("missing", Some(WARN)).child(warn()).child(format!("{} can't be searched", s.missing.len())).tooltip(tip(format!("No unique text found for:\n{}", s.missing.join("\n")))))))
    }
    fn actions(&self, n: &Now, list: List, s: &Search, trim: bool, folder: &'static str, cx: &mut Context<Self>) -> Div {
        let off = s.is_empty();
        let (copy, paste, save) = (s.text.clone(), s.text.clone(), s.text.clone());
        let (tell, trimmed) = (n.tell.clone(), n.tell.clone());
        // PoE 1's key types the maps' search, whichever tab is open.
        let key = key_of(&n.own.raw["regexHotkey"]).filter(|_| list.poe2() || list == List::Maps);
        let how = if list.poe2() { "When the search is too long, leave out wanted mods first, then avoided ones, longest first" } else { "When the search is too long, leave out wanted mods first, then avoided mods that aren't in a preset, longest first" };
        let words = format!("Trim to fit: {}. {how}", if trim { "on" } else { "off" });
        let name = if list.poe2() { folder.to_owned() } else { let p = &n.own.set.profile().name; format!("{folder}: {}", if p.is_empty() { "Unnamed" } else { p }) };
        // With a key on Paste they are too wide for one line.
        div().flex().flex_wrap().items_center().gap(px(6.))
            .child(small("copy", Some(if self.copied.is_some() { '\u{f00c}' } else { '\u{f0c5}' }), "Copy", off).when(!off, |d| d.on_click(cx.listener(move |this, _, _, cx| this.copy(&copy, cx)))))
            .child(small("paste", Some('\u{f002}'), "Paste", off).children(key).tooltip(tip("Paste in stash: type it into the open stash's search box")).when(!off, |d| d.on_click(move |_, _, _| tell(Do::Paste(paste.clone())))))
            .child(ghost("save").child(icon('\u{f02e}', XS)).child("Save…").tooltip(tip("Keep this search in the Regex library")).when(off, |d| d.opacity(0.45).cursor_default()).when(!off, |d| d.on_click(cx.listener(move |this, _, w, cx| this.start_save(&save, &name, folder, w, cx)))))
            .child(div().placed("trim").ml_auto().flex().flex_none().items_center().justify_center().w(px(26.)).h(px(24.)).rounded(px(2.)).border_1().cursor_pointer().reach_row().map(|d| if trim { d.text_color(GOLD_HI).bg(CHIP_ON).border_color(FRAME_HI) } else { d.text_color(DIM).bg(CHIP_GROUND).border_color(CHIP_LINE) })
                .hover(|s| s.border_color(FRAME_HI)).child(icon('\u{f0c4}', XS)).tooltip(tip(words)).on_click(move |_, _, _| trimmed(Do::Trim(list, !trim))))
    }

    // ---- into the Regex library ----

    fn start_save(&mut self, text: &str, name: &str, folder: &'static str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(n) = self.now() else { return };
        let existing = library::name_of(&n.s.settings, self.at.poe2, text);
        let first = existing.clone().unwrap_or_else(|| name.into());
        let field = cx.new(|cx| { let mut f = Field::new("Name", w, cx); f.set(first, cx); f.select_all_text(cx); f });
        w.focus(&gpui::Focusable::focus_handle(field.read(cx), cx), cx);
        let heard = cx.subscribe(&field, |this, _, e: &FieldEvent, cx| match e { FieldEvent::Submit => this.save(cx), FieldEvent::Changed => cx.notify(), _ => {} });
        self.saving = Some(Saving { name: field, existing, open: false, text: text.into(), folder, _heard: heard });
        cx.notify();
    }
    /// The saved searches of the folder, and the one of the name typed: that one is overwritten.
    fn saved(&self, n: &Now, x: &Saving, cx: &App) -> (Vec<library::Entry>, Option<library::Entry>) {
        if x.existing.is_some() { return (vec![], None) }
        let all = library::within(&n.s.settings, self.at.poe2, x.folder);
        let typed = x.name.read(cx).text().trim().to_lowercase();
        let hit = all.iter().find(|e| !typed.is_empty() && e.name.trim().to_lowercase() == typed).cloned();
        (all, hit)
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        let (Some(n), Some(x)) = (self.now(), self.saving.as_ref()) else { return };
        let name = x.name.read(cx).text().trim().to_owned();
        if name.is_empty() { return }
        let over = self.saved(&n, x, cx).1;
        let text = x.text.clone();
        (n.tell)(if x.existing.is_some() { Do::Rename { text, name } } else if let Some(at) = over { Do::Overwrite(at, text) } else { Do::Save { name, text, folder: x.folder } });
        self.saving = None;
        cx.notify();
    }
    fn save_box(&self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(x) = &self.saving else { return div() };
        let (all, over) = self.saved(n, x, cx);
        let (what, verb) = if x.existing.is_some() { ("Rename", "Rename") } else if over.is_some() { ("Overwrite", "Overwrite") } else { ("Save as", "Save") };
        let empty = x.name.read(cx).text().trim().is_empty();
        let words = match (&x.existing, &over) {
            (Some(e), _) => format!("Already saved as \"{e}\"."),
            (_, Some(o)) => format!("Replaces the search saved as \"{}\". Its notes and hotkey stay.", o.name),
            _ if !all.is_empty() => format!("Goes into the Regex library under {}. The arrow picks a saved one to overwrite.", x.folder),
            _ => format!("Goes into the Regex library under {}. Enter saves.", x.folder),
        };
        let focused = x.name.read(cx).is_focused(w);
        let open = x.open;
        let form = div().placed("save-box").flex().flex_wrap().items_center().gap(px(6.)).px(px(6.)).py(px(5.)).rounded(px(2.)).border_1().border_color(ACCENT).bg(ACCENT_SOFT)
            .child(div().flex_none().body(SM).text_color(ACCENT).child(what))
            .child(well(focused).flex().flex_1().min_w(px(140.)).items_center().h(woke_ui::look::tall(24.)).px(px(6.)).child(div().flex_1().min_w_0().child(x.name.clone())))
            .when(!all.is_empty(), |d| d.child(ghost("saved-ones").folds(open).arrow_row().child(icon(if open { '\u{f077}' } else { '\u{f078}' }, XS)).tooltip(tip("Pick a saved search to overwrite")).on_click(cx.listener(move |this, _, _, cx| { if let Some(x) = &mut this.saving { x.open = !open } cx.notify() }))))
            .child(div().flex().ml_auto().gap(px(6.)).child(small("save-it", None, verb, empty).when(!empty, |d| d.on_click(cx.listener(|this, _, _, cx| this.save(cx))))).child(ghost("cancel").child("Cancel").on_click(cx.listener(|this, _, _, cx| { this.saving = None; cx.notify() }))));
        let picks = (open && !all.is_empty()).then(|| div().id("saved").flex().flex_col().max_h(px(160.)).overflow_y_scroll().border_1().border_color(LINE).rounded(px(2.)).bg(PANEL).children(all.into_iter().enumerate().map(|(i, e)| {
            let name = e.name.clone();
            div().placed(("saved", i)).flex().flex_none().items_center().gap(px(8.)).px(px(8.)).py(px(4.)).body(SM).border_b_1().border_color(LINE_SOFT).cursor_pointer().reach_row().hover(|s| s.bg(PANEL_2)).when(over.as_ref() == Some(&e), |d| d.text_color(ACCENT))
                .child(div().flex_1().min_w_0().truncate().child(e.name)).child(div().flex_1().min_w_0().truncate().mono(XS).text_color(FAINT).child(e.text.clone())).tooltip(tip(e.text))
                .on_click(cx.listener(move |this, _, _, cx| { if let Some(x) = &mut this.saving { x.open = false; let n = name.clone(); x.name.update(cx, |f, cx| f.set(n, cx)) } cx.notify() }))
        })));
        div().flex().flex_col().gap(px(7.)).child(form).children(picks).child(div().body(SM).text_color(FAINT).child(words))
    }

    // ---- what you want from a map ----

    fn rewards(&self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let any = n.own.options(Mode::Maps).any;
        let set = MINS.iter().filter(|m| n.own.min(**m) > 0.).count();
        let tell = n.tell.clone();
        let meet = segmented("must-meet", any, &[(false, "Every", None, GOLD_HI), (true, "Any one", None, GOLD_HI)], on(move |to: bool, _: &mut Window, _: &mut App| tell(Do::Any(to))));
        // Its words may stand on two lines, but none is broken.
        let head = div().flex().items_center().gap(px(8.)).child(group("Rewards")).child(info("rewards-help", REWARDS)).child(div().flex_1().min_w_0())
            .child(div().id("must-meet-words").min_w(woke_ui::look::wide(32.)).line_height(px(13.)).body(SM).text_color(DIM).child("Must meet").tooltip(tip(format!("{set} {} set", if set == 1 { "minimum" } else { "minimums" })))).child(meet);
        let cols = || div().flex().items_center().gap(px(8.)).px(px(4.));
        let table = div().flex().flex_col()
            .child(cols().pb(px(3.)).body(XS).text_color(DIM).child(div().flex_1()).child(div().id("must-have").w(px(80.)).child("Map must have").whitespace_nowrap().tooltip(tip("Leave blank for no minimum"))).child(div().w(px(104.)).pl(px(8.)).child("Juice score")))
            .children(MINS.map(|m| {
                let v = Some(n.own.min(m)).filter(|v| *v > 0.);
                let weight = if m == Min::Quality { 0. } else { n.own.raw["weights"][m.key()].as_f64().unwrap_or(0.) };
                // Any weight lights one: none lit is always "off".
                let lit = if weight > 0. { ((weight / 0.5).round() as usize).clamp(1, 4) } else { 0 };
                let tell = n.tell.clone();
                let min = number_or_none(format!("min-{}", m.key()), v, "–", "%", 80., on(move |to: Option<f64>, _: &mut Window, _: &mut App| tell(Do::Min(m, to))), w, cx);
                let pic = min_pic(m).map_or_else(|| div().flex().justify_center().w(px(15.)).body(XS).text_color(DIM).child("Q").into_any_element(), |p| p.draw(15.));
                let squares = if m == Min::Quality { div().text_color(FAINT).child("–") } else {
                    div().flex().items_center().gap(px(3.)).children((1..=4usize).map(|i| {
                        let (tell, on) = (n.tell.clone(), lit >= i);
                        div().placed(SharedString::from(format!("weight-{}-{i}", m.key()))).flex_none().size(px(12.)).rounded(px(2.)).border_1().cursor_pointer().reach().map(|d| if on { d.bg(ACCENT).border_color(ACCENT) } else { d.bg(PANEL_3).border_color(LINE_STRONG).hover(|s| s.border_color(ACCENT)) })
                            .tooltip(tip(format!("Counts {weight:.1}× toward the juice score. Click the last lit square to lower it"))).on_click(move |_, _, _| tell(Do::Weight(m.key(), if lit == i { i - 1 } else { i } as f64 * 0.5)))
                    })).child(div().ml(px(4.)).body(XS).text_color(FAINT).child(["off", "low", "normal", "high", "max"][lit]))
                };
                cols().py(px(3.)).border_t_1().border_color(LINE_SOFT).body(SM).text_color(if weight == 0. && v.is_none() { DIM } else { FG })
                    .child(div().flex().flex_1().min_w_0().items_center().gap(px(5.)).child(pic).child(div().truncate().child(m.label()))).child(min).child(div().w(px(104.)).pl(px(8.)).child(squares))
            }));
        part(false).when(self.flash.is_some(), |d| d.bg(ACCENT_SOFT)).child(head).child(table)
    }
    fn numbers(&self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let off = n.own.bad("waystone");
        let set = n.own.numbers();
        let head = div().flex().items_center().gap(px(8.)).child(group("Rewards")).child(info("numbers-help", NUMBERS)).child(div().flex_1())
            .when(off, |d| d.child(pill("numbers-off", None).child(icon('\u{f023}', XS)).child("Off while lighting Waystones to skip").tooltip(tip("Minimums apply to Waystones to run, so they are off while the search lights up Waystones to skip"))));
        let rows = Number::ALL.map(|k| {
            let v = set.iter().find(|x| x.0 == k).map(|x| x.1);
            let unit = if k == Number::Revives { "" } else { "%" };
            let field = if off { well(false).flex().justify_center().items_center().w(px(80.)).h(woke_ui::look::tall(22.)).num(SM).text_color(DIM).child(v.map_or("–".into(), |v| format!("{v}{unit}"))).into_any_element() } else {
                let tell = n.tell.clone();
                number_or_none(format!("min-{}", k.key()), v, "–", unit, 80., on(move |to: Option<f64>, _: &mut Window, _: &mut App| tell(Do::Number(k, to))), w, cx)
            };
            div().flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).border_t_1().border_color(LINE_SOFT).body(SM).child(div().id(k.word()).flex_1().child(Self::number_words(k)).tooltip(tip(k.title()))).child(field)
        });
        part(false).when(self.flash.is_some(), |d| d.bg(ACCENT_SOFT)).child(head).child(div().flex().flex_col().when(off, |d| d.opacity(0.45)).children(rows))
    }
}
