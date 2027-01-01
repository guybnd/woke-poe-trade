//! Hotkeys: all of them on their own page, and a tool's on the tool's.
use super::rows::Piece;
use super::{SettingsWindow, rows, told};
use crate::data::Data;
use crate::keys::{Key, Taken, all_keys, grouped};
use gpui::{AnyElement, Context, Div, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use serde_json::Value;
use woke_options::{Docs, Page, Row, See};
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::hotkey::{Rules, hotkey};
use woke_ui::parts::look::*;
use woke_ui::parts::moves::Folds as _;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, no_match, sign};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

/// How a key is called on its card, and its sign. Its whole name is what the search looks through.
const NAMES: &[(&str, &str, char)] = &[
    ("Show / hide the overlay", "Show or Hide", '\u{f06e}'), ("Hide all toolkit panels", "Hide All Windows", '\u{f070}'),
    ("Search items, prices, tools and settings", "Search Everything", '\u{f002}'),
    ("Price check", "Price Check", '\u{f002}'), ("Price check (closes when the mouse moves away)", "Quick Price Check", '\u{f0e7}'), ("Price check: pin open / unpin", "Pin", '\u{f08d}'),
    ("Price check: Deselect All", "Deselect All", '\u{f0c8}'), ("Price check: Select Best", "Select Best", '\u{f14a}'),
    ("Item info", "Item Info", '\u{f05a}'), ("Open item on the wiki", "Open Wiki", '\u{f02d}'), ("Open item on poedb", "Open PoEDB", '\u{f1c0}'), ("Open item on Craft of Exile", "Open Craft of Exile", '\u{f6e3}'), ("Search similar items in stash", "Find in Stash", '\u{f466}'), ("Open bookmarks", "Bookmarks", '\u{f02e}'),
    ("Campaign: keep the card open", "Keep Guide Open", '\u{f08d}'), ("Campaign: step back", "Step Back", '\u{f060}'), ("Campaign: step done", "Step Done", '\u{f00c}'),
    ("Run timer: pause / resume", "Pause Timer", '\u{f04c}'), ("Run timer: show / hide splits", "Show Splits", '\u{f0ae}'),
    ("Check the hovered map", "Check Map", '\u{f279}'), ("Paste the map regex", "Paste Map Regex", '\u{f0ea}'),
    ("Craft: what each currency can do to the hovered item", "Open Craft", '\u{f6e3}'),
    ("Essence scan on / off", "Toggle Essence Scan", '\u{f06e}'), ("Read every essence once", "Scan Essences Once", '\u{f030}'),
    ("Expedition mode on / off", "Toggle Expedition", '\u{f06e}'), ("Read the screen once: rune chart or island", "Scan Expedition", '\u{f030}'), ("Expedition Solver: the rune under the mouse is carried", "Carry Rune", '\u{f466}'), ("Expedition Solver: new run", "New Run", '\u{f2f9}'),
    ("Lab layout in the overlay", "Lab Layout", '\u{f279}'), ("Lab layout in your browser", "Browser Layout", '\u{f0ac}'),
    ("Loot filter rule for the hovered item", "Show Item Rule", '\u{f002}'), ("Open the loot filter editor", "Open Editor", '\u{f0b0}'), ("Reload the saved loot filter in game", "Reload Filter", '\u{f2f1}'), ("Loot filter one step stricter", "Stricter", '\u{f062}'), ("Loot filter one step looser", "Looser", '\u{f063}'),
    ("Net worth: open your Faustus listings", "Faustus Listings", '\u{f54e}'), ("Net worth: show / hide", "Show or Hide", '\u{f06e}'),
    ("Show / hide the challenge guide", "Show or Hide", '\u{f06e}'), ("Draw the build (or atlas strategy) on the game's tree", "Draw Tree", '\u{f542}'),
    ("Trade: busy reply", "Busy Reply", '\u{f017}'), ("Trade: next step for the top offer", "Next Step", '\u{f061}'), ("Trade: skip to the next offer", "Skip Offer", '\u{f051}'),
];
fn named(k: &Key) -> Option<&'static (&'static str, &'static str, char)> { NAMES.iter().find(|n| n.0 == k.label) }
pub(super) fn short(k: &Key) -> String {
    if let Some(n) = named(k) { return n.1.into() }
    let first = |s: &str| s.split(' ').next().unwrap_or("").trim_end_matches('s').to_lowercase();
    match k.label.split_once(": ") { Some((of, rest)) if first(of) == first(&k.group) => woke_base::text::capital(rest), _ => k.label.clone() }
}
fn sign_of(k: &Key) -> Option<char> { named(k).map(|n| n.2) }
fn tint(ink: Rgba, a: f32) -> Rgba { Rgba { a, ..ink } }

impl SettingsWindow {
    fn key_row(&mut self, k: &Key, taken: &Taken, see: &See, list: bool, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let said = taken.of(k, see);
        // In the list the row says it, elsewhere the key.
        let wrong = !said.wrong.is_empty();
        let bad = wrong && !k.off && !list;
        let cell = super::Cell { key: format!("key-{}", k.id).into(), tool: None };
        let label: SharedString = k.label.clone().into();
        // What is wrong with it, or good to know, under it: a name and a key fill the line.
        let status = match said.with.first() {
            Some(other) => {
                let to = other.clone();
                let more = said.with.len() - 1;
                let text = format!("also {other}{}", if more > 0 { format!(" + {more} more") } else { String::new() });
                Some(div().flex().justify_end().body(XS).text_color(DOWN).child(div().placed(SharedString::from(format!("also-{}", k.id))).relative().flex().min_w_0().items_center().gap(px(4.)).px(px(8.)).line_height(woke_ui::look::tall(18.)).border_1().border_color(tint(DOWN, 0.6)).rounded(px(2.)).bg(tint(DOWN, 0.1)).cursor_pointer().reach().hover(|s| s.bg(tint(DOWN, 0.2))).children(word(|| text.clone())).child(div().min_w_0().truncate().child(text)).child(icon('\u{f061}', XS))
                    .tooltip(tip(said.wrong.clone())).on_click(cx.listener(move |this, _, _, cx| { this.key_field.update(cx, |f, cx| f.set("", cx)); this.clashes = false; if this.page != "hotkeys" { this.turn_to("hotkeys", cx) } this.show(&to, cx) }))))
            }
            // Those of a module that's off stand under words that say so.
            None => Some(if wrong { said.wrong } else if k.off && list { String::new() } else { said.note }).filter(|t| !t.is_empty()).map(|text| div().relative().text_right().body(XS).text_color(if wrong { DOWN } else { DIM }).children(word(|| text.clone())).child(text)),
        };
        let set = { let (cell, at, label) = (cell.clone(), k.at.clone(), label.clone()); told(cx, move |this, v: Option<String>, _, cx| {
            // On the page of all keys it goes to those that are set, or to the rest: it's shown where it is then.
            this.put(&cell, &at, v.clone().map_or(Value::Null, Value::from), label.clone(), false, cx);
            if this.page == "hotkeys" {
                this.show(&label, cx);
                if let Some(t) = &mut this.target { t.key = Some(v) }
            }
        }) };
        let hold = k.hold.clone().map(|at| {
            let (now, cell, label) = (see.get(&at), cell.clone(), label.clone());
            let now = if now == "Alt" { "Alt" } else { "Ctrl" };
            let lit: Rgba = GOLD_HI;
            segmented(SharedString::from(format!("hold-{}", k.id)), now, &[("Ctrl", "Ctrl", None, lit), ("Alt", "Alt", None, lit)], told(cx, move |this, v: &'static str, _, cx| this.put(&cell, &at, v.into(), label.clone(), false, cx)))
        });
        let first = k.first;
        let changed = (!first.is_empty() && k.now(see).as_deref() != Some(first)).then(|| rows::Back { says: first.into(), act: { let (cell, at, label) = (cell.clone(), k.at.clone(), label.clone()); told(cx, move |this, (), _, cx| this.put(&cell, &at, first.into(), label.clone(), false, cx)) } });
        let now = k.now(see);
        let help = k.help(self.poe2);
        let sign = self.signs.then(|| rows::signed(div().children(sign_of(k).map(|s| icon(s, px(12.)).text_color(c(0xb08d4c))))));
        let name = div().id(SharedString::from(format!("name-{}", k.id))).relative().flex().flex_none().max_w_full().items_center().gap(px(8.)).text_size(LG).line_height(gpui::relative(1.33)).text_color(if k.off { DIM } else { FG }).children(word(|| k.label.clone())).children(sign).child(div().min_w_0().child(if self.whole_names { k.label.clone() } else { short(k) }));
        let name = if help.is_empty() { name } else { name.hover(|s| s.text_color(GOLD_HI)).child(div().placed(SharedString::from(format!("help-{}", k.id))).absolute().inset_0().tooltip(woke_ui::widgets::help_tip(help.to_string()))) };
        rows::frame(self, &cell, &k.label, changed, false, false).flex_col().py(px(3.)).when(wrong && list, |d| d.bg(tint(DOWN, 0.1))).children(word(|| format!("= {}", k.whole(see).unwrap_or_default()))).child(
            div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).w_full().child(name)
                .child(div().flex().flex_none().ml_auto().items_center().gap(px(6.)).children(hold.map(|h| div().flex().flex_none().items_center().gap(px(6.)).child(h).child(div().text_color(DIM).child("+"))))
                    .child(hotkey(SharedString::from(format!("box-{}", k.id)), now.as_deref(), Rules { required: k.required, alone: k.hold.is_some(), bad }, set, w, cx))))
            .children(status).into_any_element()
    }
    /// The keys of a tool, in a card under its name. `rest`: those of it without one, behind a line.
    fn key_card(&mut self, name: &str, of: &[&Key], rest: &[&Key], taken: &Taken, see: &See, w: &mut Window, cx: &mut Context<Self>) -> Piece {
        let page = of.iter().chain(rest).find_map(|k| k.page).filter(|_| name != "Clashes").filter(|p| *p != "hotkeys").and_then(|p| self.info(p));
        let sign = match page { Some(p) => super::art(&p.icon, 17., false), None => icon(if name == "Clashes" { '\u{f071}' } else { '\u{f2d0}' }, px(12.)).text_color(ACCENT).into_any_element() };
        let title = rows::card_title(Some(sign), name.to_string()).when_some(page, |d, p| d.child(div().flex_1()).child(icon_button(SharedString::from(format!("open-{name}")), '\u{f013}', format!("{} Settings", p.name)).on_click(cx.listener(|this, _, _, cx| this.turn_to(&p.id, cx)))));
        let fold = SharedString::from(format!("keys-{name}"));
        let open = self.open.contains(&fold);
        self.signs = of.iter().chain(rest).all(|k| sign_of(k).is_some());
        // Those of many tools together: a short name wouldn't say whose it is.
        self.whole_names = name == "Clashes";
        let shown: Vec<&Key> = of.iter().chain(rest.iter().filter(|_| open)).copied().collect();
        let tall = 1.6 + shown.len() as f32 + if rest.is_empty() { 0. } else { 1. };
        let rows: Vec<AnyElement> = shown.into_iter().map(|k| self.key_row(k, taken, see, true, w, cx)).collect();
        (self.signs, self.whole_names) = (false, false);
        let more = (!rest.is_empty()).then(|| self.fold_line(fold, if open { "Hide unset hotkeys".into() } else { format!("{} more without a hotkey", rest.len()) }, open, cx));
        Piece::Card(rows::card().child(title).children(rows).children(more).into_any_element(), tall)
    }
    /// The row looked for is a key's: only the one with that very name is it. One just set is brought in again once it's saved, in its new place.
    fn key_looked_for(&mut self, all: &[Key], see: &See) {
        let Some(t) = &mut self.target else { return };
        let Some(k) = all.iter().find(|k| k.label.to_lowercase() == t.label) else { return };
        t.exact = true;
        if t.key.as_ref().is_some_and(|v| k.now(see) == *v) { (t.key, t.there) = (None, false) }
    }
    /// A line that shows more, or less.
    fn fold_line(&self, key: SharedString, says: String, open: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        div().placed(key.clone()).relative().folds(open).flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::tall(28.)).body(MD).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI))
            .child(rows::signed(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, XS))).children(word(|| says.clone())).child(says)
            .on_click(cx.listener(move |this, _, _, cx| { if !this.open.remove(&key) { this.open.insert(key.clone()); } cx.notify() }))
    }
    /// Those that read the screen, as rows of a page.
    pub(super) fn scan_keys(&self, docs: &Docs) -> Page {
        let see = See { docs, tool: None, poe2: self.poe2 };
        let rows: Vec<Row> = all_keys(&see, docs.app["stashReader"] == true).into_iter().filter(|k| k.scan).map(|k| {
            let r = Row::key(k.id.clone(), short(&k), k.at.clone());
            match named(&k) { Some(n) => r.sign(n.2).words(n.0), None => r }.shown(move |_| if k.off { "Module off.".into() } else { String::new() })
        }).collect();
        let tools: Vec<&str> = Data::of(self.poe2).modules.iter().filter(|m| m.needs.iter().any(|n| n == "ocr")).map(|m| m.name.as_str()).collect();
        let none = format!("Turn on {} above. Keys show here the next time settings opens.", tools.join(" or "));
        Page::new("").part("Hotkeys", if rows.is_empty() { vec![Row::note("no-keys", "No scan keys yet").shown(move |_| none.clone())] } else { rows }).sign('\u{f11c}')
    }
    /// Those of a page's tools. None: it has none.
    pub(super) fn keys_of(&mut self, page: &str, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Option<Piece> {
        let see = See { docs, tool: None, poe2: self.poe2 };
        let all = all_keys(&see, docs.app["stashReader"] == true);
        let taken = Taken::new(&all, &see);
        let mine: Vec<&Key> = all.iter().filter(|k| k.page == Some(page)).collect();
        if mine.is_empty() { return None }
        self.key_looked_for(&all, &see);
        self.signs = mine.iter().all(|k| sign_of(k).is_some());
        let tall = 1.6 + mine.len() as f32;
        let rows: Vec<AnyElement> = mine.into_iter().map(|k| self.key_row(k, &taken, &see, false, w, cx)).collect();
        self.signs = false;
        Some(Piece::Card(rows::card().child(rows::card_title(Some(icon('\u{f11c}', px(12.)).text_color(ACCENT).into_any_element()), "Hotkeys")).children(rows).into_any_element(), tall))
    }
    /// Your keys first: a card per tool with those that are set. The rest waits behind a line, and what is looked for shows all of it.
    pub(super) fn all_keys(&mut self, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Vec<Piece> {
        let see = See { docs, tool: None, poe2: self.poe2 };
        let all = all_keys(&see, docs.app["stashReader"] == true);
        self.key_looked_for(&all, &see);
        let taken = Taken::new(&all, &see);
        let problems = taken.count(&all, &see);
        let typed = self.key_field.read(cx).text().trim().to_string();
        let (small, tight) = (typed.to_lowercase(), typed.to_lowercase().replace(' ', ""));
        let wrong = |k: &Key| !taken.of(k, &see).wrong.is_empty();
        let left: Vec<&Key> = all.iter().filter(|k| (!self.clashes || !k.off && wrong(k)) && (typed.is_empty() || k.label.to_lowercase().contains(&small) || short(k).to_lowercase().contains(&small) || k.group.to_lowercase().contains(&small) || k.whole(&see).is_some_and(|w| w.to_lowercase().replace(' ', "").contains(&tight)))).collect();
        let chip = chip_button("clashes", self.clashes).when(problems > 0, |c| c.text_color(DOWN).border_color(tint(DOWN, 0.6))).children(word(|| "Clashes")).child(if problems > 0 { format!("Clashes · {problems}") } else { "Clashes".into() })
            .tooltip(tip(if problems > 0 { format!("{problems} key{} with a problem: only one action on a key works", if problems > 1 { "s" } else { "" }) } else { "Show only keys with a problem".into() }))
            .on_click(cx.listener(|this, _, _, cx| { this.clashes = !this.clashes; cx.notify() }));
        let mut out = vec![Piece::Wide(div().flex().items_center().gap(px(8.)).child(search(&self.key_field, 352., w, cx)).child(chip).into_any_element())];
        if left.is_empty() {
            let field = self.key_field.clone();
            out.push(Piece::Wide(if !typed.is_empty() && !self.clashes { no_match(&typed, None, on(move |(), _, cx| field.update(cx, |f, cx| f.set("", cx)))).into_any_element() } else { empty_with(Some(sign('\u{f11c}')), if self.clashes && typed.is_empty() { "No clashes. Every key does one thing." } else { "Nothing matches." }, vec![]).into_any_element() }));
            return out
        }
        if self.clashes || !typed.is_empty() {
            for (name, of) in grouped(&left, wrong) { out.push(self.key_card(&name, &of, &[], &taken, &see, w, cx)) }
            return out
        }
        let has = |k: &Key| k.whole(&see).is_some();
        let (off, on_): (Vec<&Key>, Vec<&Key>) = left.into_iter().partition(|k| k.off);
        let (mut mine, mut none) = (vec![], vec![]);
        for (name, of) in grouped(&on_, wrong) {
            let (set, rest): (Vec<&Key>, Vec<&Key>) = of.into_iter().partition(|k| has(k));
            if set.is_empty() { none.push((name, rest)) } else { mine.push((name, set, rest)) }
        }
        let off = grouped(&off, |_| false);
        // The row looked for may be behind a line.
        if let Some(t) = self.target.as_ref().filter(|t| !t.heading) {
            let behind = |of: &[&Key]| of.iter().any(|k| k.label.to_lowercase() == t.label);
            let folds: Vec<SharedString> = mine.iter().filter(|m| behind(&m.2)).map(|m| format!("keys-{}", m.0).into()).chain(none.iter().any(|n| behind(&n.1)).then(|| "no-key".into())).chain(off.iter().any(|n| behind(&n.1)).then(|| "off-keys".into())).collect();
            self.open.extend(folds);
        }
        for (name, set, rest) in &mine { out.push(self.key_card(name, set, rest, &taken, &see, w, cx)) }
        for (key, groups, what) in [("no-key", none, "without a hotkey, in other tools"), ("off-keys", off, "in modules that are off")] {
            let n: usize = groups.iter().map(|g| g.1.len()).sum();
            if n == 0 { continue }
            let open = self.open.contains(key);
            out.push(Piece::Wide(rows::card().w_full().py(px(2.)).child(self.fold_line(key.into(), format!("{n} {what}"), open, cx)).into_any_element()));
            if open { for (name, of) in &groups { out.push(self.key_card(name, of, &[], &taken, &see, w, cx)) } }
        }
        out
    }
}
