//! Hotkeys: all of them on their own page, and a tool's on the tool's.
use super::{SettingsWindow, hint, rows, told};
use crate::data::Data;
use crate::keys::{Key, Taken, all_keys, grouped};
use gpui::{AnyElement, Context, Div, Rgba, SharedString, Window, div, prelude::*, px};
use serde_json::Value;
use woke_options::{Docs, Page, Row, See};
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::hotkey::{Rules, hotkey};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, no_match, sign};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

fn tint(ink: Rgba, a: f32) -> Rgba { Rgba { a, ..ink } }

impl SettingsWindow {
    fn key_row(&mut self, k: &Key, taken: &Taken, see: &See, list: bool, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let said = taken.of(k, see);
        // In the list the row says it, elsewhere the key.
        let wrong = !said.wrong.is_empty();
        let bad = wrong && !k.off && !list;
        let cell = super::Cell { key: format!("key-{}", k.id).into(), tool: None };
        let label: SharedString = k.label.clone().into();
        let tight = said.with.is_empty();
        let mut status = div().flex().map(|d| if tight { d.min_w_0().max_w(woke_ui::look::wide(320.)) } else { d.flex_1().min_w_0() }).justify_end().body(XS).text_color(if !wrong { DIM } else { DOWN });
        status = match said.with.first() {
            Some(other) => {
                let to = other.clone();
                let more = said.with.len() - 1;
                let text = format!("also {other}{}", if more > 0 { format!(" + {more} more") } else { String::new() });
                status.child(div().placed(SharedString::from(format!("also-{}", k.id))).relative().flex().min_w_0().items_center().gap(px(4.)).px(px(8.)).line_height(woke_ui::look::tall(18.)).border_1().border_color(tint(DOWN, 0.6)).rounded(px(2.)).bg(tint(DOWN, 0.1)).cursor_pointer().reach().hover(|s| s.bg(tint(DOWN, 0.2))).children(word(|| text.clone())).child(div().min_w_0().truncate().child(text)).child(icon('\u{f061}', XS))
                    .tooltip(tip(said.wrong.clone())).on_click(cx.listener(move |this, _, _, cx| { this.key_field.update(cx, |f, cx| f.set("", cx)); this.clashes = false; if this.page != "hotkeys" { this.turn_to("hotkeys", cx) } this.show(&to, cx) })))
            }
            None => { let text = if said.wrong.is_empty() { said.note } else { said.wrong }; if text.is_empty() { status } else { status.children(word(|| text.clone())).child(div().min_w_0().truncate().child(text)) } }
        };
        let set = { let (cell, at, label) = (cell.clone(), k.at.clone(), label.clone()); told(cx, move |this, v: Option<String>, _, cx| this.put(&cell, &at, v.map_or(Value::Null, Value::from), label.clone(), false, cx)) };
        let hold = k.hold.clone().map(|at| {
            let (now, cell, label) = (see.get(&at), cell.clone(), label.clone());
            let now = if now == "Alt" { "Alt" } else { "Ctrl" };
            let lit: Rgba = GOLD_HI;
            segmented(SharedString::from(format!("hold-{}", k.id)), now, &[("Ctrl", "Ctrl", None, lit), ("Alt", "Alt", None, lit)], told(cx, move |this, v: &'static str, _, cx| this.put(&cell, &at, v.into(), label.clone(), false, cx)))
        });
        let page = k.page.filter(|p| list && self.info(p).is_some());
        let first = k.first;
        let changed = (!first.is_empty() && k.now(see).as_deref() != Some(first)).then(|| rows::Back { says: first.into(), act: { let (cell, at, label) = (cell.clone(), k.at.clone(), label.clone()); told(cx, move |this, (), _, cx| this.put(&cell, &at, first.into(), label.clone(), false, cx)) } });
        let now = k.now(see);
        rows::frame(self, &cell, &k.label, changed, false, true).py(px(2.)).px(px(4.)).when(wrong && list, |d| d.bg(tint(DOWN, 0.1))).children(word(|| format!("= {}", k.whole(see).unwrap_or_default()))).child(
            div().flex().items_center().gap(px(12.)).w_full()
                .child(div().relative().flex().map(|d| if tight { d.flex_1().min_w_0() } else { d.flex_none().max_w(gpui::relative(0.62)) }).items_center().gap(px(8.)).text_color(if k.off { DIM } else { FG }).children(word(|| k.label.clone())).child(div().min_w_0().truncate().child(k.label.clone())).children(hint(SharedString::from(format!("help-{}", k.id)), k.help(self.poe2))))
                .child(status).children(self.tick_of(&cell)).children(hold.map(|h| div().flex().flex_none().items_center().gap(px(6.)).child(h).child(div().text_color(DIM).child("+"))))
                .child(hotkey(SharedString::from(format!("box-{}", k.id)), now.as_deref(), Rules { required: k.required, alone: k.hold.is_some(), bad }, set, w, cx))
                .when(list, |d| d.child(div().flex().flex_none().w(px(20.)).children(page.map(|p| icon_button(SharedString::from(format!("open-{}", k.id)), '\u{f061}', format!("Open {} settings", k.group)).on_click(cx.listener(move |this, _, _, cx| this.turn_to(p, cx))))))))
            .into_any_element()
    }
    /// Those that read the screen, as rows of a page.
    pub(super) fn scan_keys(&self, docs: &Docs) -> Page {
        let see = See { docs, tool: None, poe2: self.poe2 };
        let rows: Vec<Row> = all_keys(&see, docs.app["stashReader"] == true).into_iter().filter(|k| k.scan).map(|k| Row::key(k.id, k.label, k.at).shown(move |_| if k.off { "Module off.".into() } else { String::new() })).collect();
        let tools: Vec<&str> = Data::of(self.poe2).modules.iter().filter(|m| m.needs.iter().any(|n| n == "ocr")).map(|m| m.name.as_str()).collect();
        let none = format!("Turn on {} above. Keys show here the next time settings opens.", tools.join(" or "));
        Page::new("").part("Keys", if rows.is_empty() { vec![Row::note("no-keys", "No scan keys yet").shown(move |_| none.clone())] } else { rows })
    }
    /// Those of a page's tools. None: it has none.
    pub(super) fn keys_of(&mut self, page: &str, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let see = See { docs, tool: None, poe2: self.poe2 };
        let all = all_keys(&see, docs.app["stashReader"] == true);
        let taken = Taken::new(&all, &see);
        let mine: Vec<&Key> = all.iter().filter(|k| k.page == Some(page)).collect();
        if mine.is_empty() { return None }
        Some(div().flex().flex_col().children(mine.into_iter().map(|k| self.key_row(k, &taken, &see, false, w, cx)).collect::<Vec<_>>()))
    }
    pub(super) fn all_keys(&mut self, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let see = See { docs, tool: None, poe2: self.poe2 };
        let all = all_keys(&see, docs.app["stashReader"] == true);
        let taken = Taken::new(&all, &see);
        let problems = taken.count(&all, &see);
        let typed = self.key_field.read(cx).text().trim().to_string();
        let (small, tight) = (typed.to_lowercase(), typed.to_lowercase().replace(' ', ""));
        let wrong = |k: &Key| !taken.of(k, &see).wrong.is_empty();
        let left: Vec<&Key> = all.iter().filter(|k| (!self.clashes || !k.off && wrong(k)) && (typed.is_empty() || k.label.to_lowercase().contains(&small) || k.group.to_lowercase().contains(&small) || k.whole(&see).is_some_and(|w| w.to_lowercase().replace(' ', "").contains(&tight)))).collect();
        let groups = grouped(&left, wrong);
        let chip = chip_button("clashes", self.clashes).when(problems > 0, |c| c.text_color(DOWN).border_color(tint(DOWN, 0.6))).children(word(|| "Clashes")).child(if problems > 0 { format!("Clashes · {problems}") } else { "Clashes".into() })
            .tooltip(tip(if problems > 0 { format!("{problems} key{} with a problem: only one action on a key works", if problems > 1 { "s" } else { "" }) } else { "Show only keys with a problem".into() }))
            .on_click(cx.listener(|this, _, _, cx| { this.clashes = !this.clashes; cx.notify() }));
        let mut out = div().flex().flex_col().gap(px(16.)).child(div().flex().items_center().gap(px(8.)).child(search(&self.key_field, 352., w, cx)).child(chip));
        let field = self.key_field.clone();
        if groups.is_empty() {
            return out.child(if !typed.is_empty() && !self.clashes { no_match(&typed, None, on(move |(), _, cx| field.update(cx, |f, cx| f.set("", cx)))) } else { empty_with(Some(sign('\u{f11c}')), if self.clashes && typed.is_empty() { "No clashes. Every key does one thing." } else { "Nothing matches." }, vec![]) })
        }
        for (name, of) in groups {
            let rows: Vec<AnyElement> = of.into_iter().map(|k| self.key_row(k, &taken, &see, true, w, cx)).collect();
            out = out.child(div().flex().flex_col().child(rows::section_title(self.in_setup, name)).children(rows));
        }
        let _ = Data::of(self.poe2);
        out
    }
}
