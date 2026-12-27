//! The search over every page: a page by its name, a setting by its words, a hotkey by
//! what it does or by the key itself.
use super::{SettingsWindow, What, art};
use crate::data::PageInfo;
use crate::keys;
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use woke_options::{Docs, See};
use woke_ui::parts::bits::keys as caps;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey;
use woke_ui::places::{Placed as _, word};

const MOST: usize = 40;

#[derive(Clone)]
pub(super) struct Hit { pub page: &'static PageInfo, pub label: String, /** What it is now. */ pub value: String, /** A hotkey's, as caps. */ pub key: Option<String>, /** A row of the page, not the page itself. */ pub row: bool }

/// Where the typed letters are in it.
fn cut<'a>(label: &'a str, typed: &str) -> (&'a str, &'a str, &'a str) {
    // By letters: a capital can be longer or shorter than its small one.
    let small: Vec<(usize, char)> = label.char_indices().collect();
    let want: Vec<char> = typed.chars().collect();
    let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    let at = (0..small.len()).find(|i| want.len() <= small.len() - i && want.iter().zip(&small[*i..]).all(|(w, (_, c))| same(*w, *c)));
    let Some(i) = at.filter(|_| !want.is_empty()) else { return (label, "", "") };
    let (from, to) = (small[i].0, small.get(i + want.len()).map_or(label.len(), |c| c.0));
    (&label[..from], &label[from..to], &label[to..])
}

impl SettingsWindow {
    /// `typed`: in small letters.
    pub(super) fn search(&mut self, typed: &str, docs: &Docs) -> Vec<Hit> {
        let has = |s: &str| s.to_lowercase().contains(typed);
        let see = See { docs, tool: None, poe2: self.poe2 };
        let tight = typed.replace(' ', "");
        let all = keys::all_keys(&see, docs.app["stashReader"] == true);
        let mut out: Vec<Hit> = vec![];
        for page in self.pages(docs).collect::<Vec<_>>() {
            let of = self.switched(page);
            if has(&page.name) || has(&page.about) {
                let value = if of.is_empty() { "" } else if self.is_off(page, docs) { "Off" } else { "On" };
                out.push(Hit { page, label: page.name.clone(), value: value.into(), key: None, row: false });
            }
            let mut seen: Vec<String> = vec![page.name.to_lowercase()];
            for b in self.blocks(&page.id, docs) {
                let (What::Switches(p, _) | What::Rows(p)) = &b.what else { continue };
                let see = See { docs, tool: b.cell.tool, poe2: self.poe2 };
                for part in p.parts.iter().filter(|p| p.when.as_ref().is_none_or(|f| f(&see))) {
                    for r in &part.rows {
                        // One without words of its own goes by its heading's.
                        let label = if r.label.is_empty() { &part.title } else { &r.label };
                        if label.is_empty() || !(has(label) || !r.words.is_empty() && has(r.words)) || label.chars().count() > 90 || !r.here(&see) || seen.contains(&label.to_lowercase()) { continue }
                        seen.push(label.to_lowercase());
                        let value = r.at().map_or(String::new(), |at| r.says(&see.get(at), &see));
                        out.push(Hit { page, label: label.to_string(), value, key: None, row: true });
                    }
                }
            }
            // Other words for what is there, and for what comes with a tool once it's placed.
            for f in page.find.iter().filter(|f| has(f)) {
                if seen.contains(&f.to_lowercase()) { continue }
                seen.push(f.to_lowercase());
                out.push(Hit { page, label: f.clone(), value: String::new(), key: None, row: true });
            }
            if page.id != "hotkeys" { continue }
            for k in &all {
                let now = k.whole(&see).unwrap_or_default();
                if !has(&k.label) && !(now.to_lowercase().replace(' ', "").contains(&tight)) { continue }
                out.push(Hit { page, label: k.label.clone(), value: if now.is_empty() { "Not set".into() } else { String::new() }, key: Some(now).filter(|k| !k.is_empty()), row: true });
            }
        }
        out.truncate(MOST);
        out
    }
    pub(super) fn results(&mut self, typed: &str, docs: &Docs, cx: &mut Context<Self>) -> Div {
        let small = typed.to_lowercase();
        let hits = self.search(&small, docs);
        let head = |under: Div| div().flex().flex_col().flex_none().pb(px(8.)).child(div().relative().label(px(20.7)).line_height(px(25.)).text_color(super::rows::TITLE).children(word(|| "page Search")).child("Search")).child(under);
        if hits.is_empty() { return head(div().body(SM).text_color(DIM).child("Nothing matches. Try a shorter word.")) }
        self.lit = self.lit.min(hits.len() - 1);
        let mut out = div().flex().flex_col().flex_none().child(head(div().flex().flex_none().items_center().gap(px(5.)).body(SM).text_color(DIM)
            .child(format!("{} match{} ·", hits.len(), if hits.len() > 1 { "es" } else { "" })).child(caps("Up")).child(caps("Down")).child("move ·").child(caps("Enter")).child("open")));
        let mut last = "";
        for (i, h) in hits.into_iter().enumerate() {
            if h.page.id != last {
                last = &h.page.id;
                let group = super::GROUPS.iter().find(|g| g.0 == h.page.group).map_or("", |g| g.1);
                out = out.child(div().flex().flex_none().items_center().gap(px(8.)).mt(px(6.)).px(px(8.)).pt(px(8.)).pb(px(2.)).border_b_1().border_color(LINE).label(MD).text_color(GOLD).child(art(&h.page.icon, 16., false)).child(h.page.name.as_str())
                    .child(div().ml_auto().body(SM).text_color(FAINT).child(group)));
            }
            let (a, b, c) = cut(&h.label, &small);
            let (a, b, c) = (a.to_string(), b.to_string(), c.to_string());
            let lit = i == self.lit;
            let go = h.clone();
            out = out.child(div().placed(SharedString::from(format!("hit-{i}"))).relative().flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::row_height()).px(px(8.)).rounded(px(2.)).body(MD).text_color(FG).cursor_pointer().reach()
                .hover(|s| s.bg(ACCENT_SOFT)).when(lit, |d| d.bg(CHIP_ON).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(GOLD_HI)))
                .children(word(|| h.label.clone())).children(self.lit_seek.as_ref().filter(|_| lit).map(woke_ui::parts::bits::Spot::mark))
                .child(div().flex().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().child(a).child(div().text_color(GOLD_HI).underline().child(b)).child(c))
                .children(h.key.as_deref().map(caps))
                .children((!h.value.is_empty()).then(|| div().flex_none().max_w(px(260.)).truncate().num(SM).text_color(GOLD).children(word(|| h.value.clone())).child(h.value.clone())))
                .on_click(cx.listener(move |this, _, w, cx| this.go_to(&go, w, cx))));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::cut;
    #[test]
    fn the_letters_typed_are_found_in_the_words() {
        assert_eq!(cut("Put back the Clipboard", "clip"), ("Put back the ", "Clip", "board"));
        assert_eq!(cut("İstanbul", "stan"), ("İ", "stan", "bul"));
        assert_eq!(cut("Theme", "poe"), ("Theme", "", ""));
    }
}
