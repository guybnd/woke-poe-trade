//! A card's side: its sections, each with numbers to set, words, lines, a
//! table and how it is sorted, and its buttons.
use woke_ui::parts::moves::Folds as _;
use crate::SearchBox;
use crate::detail::{Detail, Whose};
use crate::draw::*;
use gpui::{AnyElement, App, Context, Div, SharedString, Window, div, prelude::*, px, relative};
use woke_panel::item_tip::GemView;
use woke_search::found::Entry;
use woke_search_rows::{Action, Card, Cell, Does, Head, Row, Rung, Section, Sort, Table, TableRow, Tip};
use woke_ui::look::{row_height, tall, wide as wider};
use woke_ui::parts::bits::{icon_button, text_width};
use woke_ui::parts::choose::plain_number;
use woke_ui::parts::item::{Named, art};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::states::chip;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{button, tip};

/// Between two columns.
const GAP: f32 = 8.;
/// A table with no fold scrolls in its own place from here on.
const TALL: f32 = 360.;

/// A label with nothing beside it reads as data that is missing.
fn says_something(r: &Row) -> bool { r.item.is_some() || r.action.is_some() || r.chaos.is_some() || r.note.is_some() || r.value.as_ref().is_none_or(|v| !v.trim().is_empty()) }
/// An item with a line of words or a long note beside it: its name stays whole.
fn wordy(r: &Row) -> bool {
    let long = |t: &Option<String>, n: usize| t.as_ref().is_some_and(|t| t.encode_utf16().count() > n);
    r.item.is_some() && (long(&r.value, 24) || long(&r.note, 20))
}
/// "15–25", "12–14 / 8–9": stays on one line.
fn is_number(t: &str) -> bool { !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || "-.–/".contains(c)) }

enum Slot<'a> { Price(Option<f64>), Cell(&'a Cell) }
fn slots<'a>(r: &'a TableRow, price_at: Option<usize>) -> Vec<Slot<'a>> {
    let mut out: Vec<Slot> = r.cells.iter().map(Slot::Cell).collect();
    if let Some(at) = price_at { out.insert(at.min(out.len()), Slot::Price(r.chaos)) }
    out
}
/// What a column takes, at least and at best, as a page lays out a table: more
/// room goes to each by what is in it, too little comes off what can wrap.
fn share(wants: &[(f32, f32)], room: f32) -> Vec<f32> {
    let (least, best): (f32, f32) = wants.iter().fold((0., 0.), |a, w| (a.0 + w.0, a.1 + w.1));
    if best <= room { return wants.iter().map(|w| w.1 + (room - best) * w.1 / best.max(1.)).collect() }
    let give = best - least;
    wants.iter().map(|w| w.0 + (room - least).max(0.) * if give > 0. { (w.1 - w.0) / give } else { 0. }).collect()
}

/// The row a PoE 2 item's card starts with.
const NINJA: &str = "poe.ninja";
/// A card's section without what the price table and the item's own tooltip say. `d`: with that tooltip drawn.
fn unsaid(i: usize, s: &Section, table: bool, d: Option<&Detail>) -> Option<Section> {
    let mut s = s.clone();
    if i == 0 {
        if table { s.rows.retain(|r| r.label != NINJA) }
        if d.is_some() { s.rows.retain(|r| r.label == NINJA) }
        let nothing = s.rows.is_empty() && s.text.is_empty() && s.table.is_none() && s.fields.is_empty() && s.tip.is_none() && s.sort.is_none();
        return (!nothing).then_some(s);
    }
    let Some(d) = d else { return Some(s) };
    let said = match (&d.whose, s.label.as_deref()) {
        (Some(Whose::Unique), Some(l)) => matches!(l, "Base" | "Bases" | "Implicit" | "Mods" | "Where it drops") || l.strip_prefix("On ").is_some_and(|b| d.unique.as_ref().is_some_and(|u| u.covered.iter().any(|c| c == b))),
        // Its flavour.
        (Some(Whose::Unique), None) => s.table.is_none() && s.rows.is_empty(),
        (Some(Whose::Base(_)), Some(l)) => l == "Implicit",
        _ => false,
    };
    (!said).then_some(s)
}
/// As wide as the longest name of a section's lines, with its picture.
fn names_width(rows: &[Row], pictures: bool, w: &Window) -> f32 {
    let size = f32::from(MD) * gpui::text_scale();
    rows.iter().filter(|r| r.value.is_some() || r.chaos.is_some() || r.note.is_some()).map(|r| text_width(&r.label, BODY, size, w)).fold(0., f32::max).ceil() + 2. + if pictures { MIDDLE + 8. } else { 0. }
}

impl SearchBox {
    /// The gem's own tooltip in the side, `room` wide. Kept while the same gem is shown, so its level is too.
    fn gem(&mut self, name: &str, room: f32, w: &mut Window, cx: &mut Context<Self>) -> Option<gpui::Entity<GemView>> {
        if let Some(g) = self.tip.as_ref().filter(|g| g.name == name && g.room == room) { return Some(g.view.clone()) }
        let view = GemView::in_place(name, room, w)?;
        let view = cx.new(|_| view);
        let _seen = cx.observe(&view, |_, _, cx| cx.notify());
        self.tip = Some(crate::Gem { name: name.into(), room, view: view.clone(), _seen });
        Some(view)
    }

    pub(crate) fn draw_card(&mut self, e: &Entry, c: &Card, d: Option<&Detail>, room: f32, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = self.title_or_none(e, None, d);
        let titled = !out.is_empty();
        let table = d.is_some_and(|d| d.priced.is_some());
        if let Some(d) = d.filter(|_| table) { out.push(self.price_rows(d, room, w, cx)); out.extend(d.conv.as_ref().map(|v| self.conv(v, e))) }
        let own = d.and_then(|d| self.own_tip(e, d, room, w, cx));
        // What the table and the tooltip already say isn't said again.
        let sections: Vec<(usize, Section)> = c.sections.iter().enumerate().filter_map(|(i, s)| Some((i, unsaid(i, s, table, d.filter(|_| own.is_some()))?))).collect();
        let price = |s: &Section| s.rows.first().is_some_and(|r| r.label == NINJA);
        // With no table its price still comes before the tooltip.
        let (mut own, mut under) = (own, d.and_then(|d| self.unique(d.unique.as_ref()?, d, e, cx)));
        let mut priced = out.len() > usize::from(titled);
        let level = c.sections.iter().find_map(|s| s.tip.as_ref()).filter(|t| t.own.is_none()).and_then(|t| self.gem(&t.name, room, w, cx)).and_then(|v| v.read(cx).level());
        for (i, s) in &sections {
            let i = *i;
            if !price(s) && let Some(t) = own.take() { out.push(t); out.extend(under.take()); priced = true }
            let mut part = div().flex().flex_col().flex_none().when(i > 0 || priced, |d| d.mt(px(8.))).children(s.label.as_ref().map(|l| caps(l.clone()).flex_none().pb(px(2.)).border_b_1().border_color(LINE)));
            // Margins that meet count once: the title's or the section's with its first words', and the last words' with a table's.
            let more = !s.rows.is_empty() || s.table.as_ref().is_some_and(|t| t.numeric);
            let first = s.label.is_none();
            if !s.fields.is_empty() { part = part.child(self.fields(e, s, w, cx).when(!first, |d| d.mt(px(4.))).when(more && s.text.is_empty() || s.tip.is_some(), |d| d.mb(px(4.)))) }
            part = part.children(s.tip.as_ref().and_then(|t| self.tip_in_place(t, room, w, cx)));
            // What an item does has the game's words, each explained.
            let words = |n: usize, t: SharedString| if c.item.is_some() { woke_panel::item_tip::explained_on(("text", i * 1000 + n), t, &s.text, self.model.poe2) } else { t.into_any_element() };
            part = part.children(s.text.iter().enumerate().map(|(n, t)| { let t: SharedString = t.clone().into(); div().relative().when(n > 0 || !first || !s.fields.is_empty() || s.tip.is_some(), |d| d.mt(px(4.))).when(n + 1 == s.text.len() && more, |d| d.mb(px(4.))).text_color(DIM).children(word(|| t.clone())).child(words(n, t)) }));
            let pictures = s.rows.iter().any(|r| r.item.is_some());
            let column = names_width(&s.rows, pictures, w);
            for (j, r) in s.rows.iter().enumerate().filter(|r| says_something(r.1)) { part = part.child(self.line(i, j, r, pictures, column, cx)) }
            if let Some(t) = &s.table { part = part.child(self.table(i, t, level, room, w, cx)) }
            part = part.children(s.sort.as_ref().map(|t| self.sort(i, t, cx)));
            out.push(part.into_any_element());
        }
        out.extend(own);
        out.extend(under);
        out
    }
    /// The buttons of a card that isn't an item.
    pub(crate) fn card_actions(&self, c: &Card, cx: &mut Context<Self>) -> Option<AnyElement> {
        if c.actions.is_empty() { return None }
        Some(div().flex().flex_1().min_w_0().flex_wrap().gap(px(4.)).children(c.actions.iter().enumerate().map(|(i, a)| self.action(button(("act", i)).child(a.label.clone()), a, cx))).into_any_element())
    }
    fn action(&self, b: gpui::Stateful<Div>, a: &Action, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let does = a.does.clone();
        b.on_click(cx.listener(move |b, _, _, cx| b.does(&does, cx)))
    }

    fn fields(&self, e: &Entry, s: &Section, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let me = cx.entity();
        div().flex().flex_none().flex_wrap().gap(px(8.)).children(s.fields.iter().map(|f| {
            let (me, f2) = (me.clone(), f.clone());
            let set = on(move |n: Option<f64>, _: &mut Window, cx: &mut App| {
                let n = n.map(|n| n.round()).filter(|n| *n > 0.).map(|n| n.min(f64::from(f2.max)));
                let text = match n { Some(n) => f2.with.replace("{n}", &woke_net::js::num(n)), None => f2.without.clone() };
                me.update(cx, |b, cx| b.number(&text, cx));
            });
            chip(f.value.is_some()).gap(px(6.)).placed(SharedString::from(format!("field {}", f.label))).child(f.label.clone()).child(plain_number(SharedString::from(format!("{} {}", e.id, f.label)), woke_ui::steps::Steps::within(1., f64::from(f.max)).at(f.value), "any", 3.2 * f32::from(MD), set, w, cx))
        }))
    }

    /// An item's tooltip in its place among the rest.
    fn tip_in_place(&mut self, t: &Tip, room: f32, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(own) = &t.own { return Some(div().flex().justify_center().child(own_words(&t.name, own)).into_any_element()) }
        let g = self.gem(&t.name, room, w, cx)?;
        Some(div().flex_none().child(g).into_any_element())
    }

    /// `column`: how wide the names of its section are, so what they say stands right beside them.
    fn line(&self, i: usize, j: usize, r: &Row, pictures: bool, column: f32, cx: &mut Context<Self>) -> AnyElement {
        let (money, wordy) = (self.money(), wordy(r));
        let label: SharedString = r.label.clone().into();
        let picture = pictures.then(|| match &r.item {
            Some(t) => art(&Named::new(t.name.clone()).kind(t.kind.clone()).variant(t.variant.clone()), MIDDLE, '\u{f128}'),
            None => div().flex_none().size(px(MIDDLE)).into_any_element(),
        });
        let name = div().flex().items_center().gap(px(8.)).min_w_0().map(|d| if r.value.is_none() && r.chaos.is_none() && r.note.is_none() { d.flex_1() } else { d.flex_none().w(px(column)).max_w(relative(0.55)) }).children(picture)
            .child(div().relative().min_w_0().truncate().when(r.dim, |d| d.text_color(DIM)).children(word(|| label.clone())).child(label.clone()));
        let say = |d: Div, t: &str| { let t: SharedString = t.to_string().into(); d.relative().children(word(|| t.clone())).child(t.clone()) };
        let note = r.note.as_ref().map(|n| {
            let d = div().body(SM).num(SM).text_color(DIM);
            if wordy { say(d.flex_1().min_w_0().truncate(), n).id(("note", i * 1000 + j)).tooltip_show_delay(std::time::Duration::ZERO).tooltip(tip(n.clone())).into_any_element() } else { say(d.flex_none(), n).into_any_element() }
        });
        let value = match (r.chaos, &r.value) {
            (Some(low), _) => Some(match r.high.filter(|h| *h != low) { Some(high) => money.range(low, high, false), None => money.price(Some(low), r.bulk) }.into_any_element()),
            (None, Some(v)) => Some(say(div().min_w_0().map(|d| if r.note.is_some() { d.flex_shrink(1.) } else { d.flex_1() }).when(r.dim, |d| d.text_color(DIM)), v).into_any_element()),
            _ => None,
        };
        let act = r.action.as_ref().map(|a| self.action(icon_button(("line-act", i * 1000 + j), if matches!(a.does, Does::Trade(_)) { '\u{f002}' } else { '\u{f061}' }, a.label.clone()), a, cx));
        let d = div().placed(("line", i * 1000 + j)).flex().flex_none().items_center().gap(px(12.)).min_h(row_height()).border_b_1().border_color(LINE_SOFT);
        maybe_about(d, r.item.as_ref(), &self.popups).child(name).children(value).children(note).children(act).into_any_element()
    }

    fn sort(&self, i: usize, s: &Sort, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_none().items_center().gap(px(4.)).mt(px(8.)).label(MD).text_color(GOLD).child("Sort:").children(s.options.iter().enumerate().map(|(n, o)| {
            let to = o.search.clone();
            div().flex().items_center().gap(px(4.)).when(n > 0, |d| d.child("·")).child(div().placed(SharedString::from(format!("sort {i} {}", o.label))).flex().items_center().gap(px(3.)).child(o.label.clone())
                .map(|d| if o.active { d.text_color(ACCENT).child(icon('\u{f0d8}', XS)) } else { d.text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).on_click(cx.listener(move |b, _, _, cx| b.does(&Does::Search(to.clone()), cx))) }))
        })).into_any_element()
    }

    // ---- a table ----

    fn table(&mut self, at: usize, t: &Table, level: Option<i64>, room: f32, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let at_level = |r: &TableRow| r.level.is_some_and(|l| Some(i64::from(l)) == level);
        let open = t.fold.is_none_or(|f| self.unfolded.contains(&at) || t.rows.iter().skip(f).any(at_level));
        let rows = if open { &t.rows[..] } else { &t.rows[..t.fold.unwrap_or(0).min(t.rows.len())] };
        let money = self.money();
        // How wide each column wants to be.
        let size = f32::from(MD) * gpui::text_scale();
        let small = f32::from(SM) * gpui::text_scale();
        let words = |t: &str, face: &'static str, size: f32| t.split_whitespace().map(|x| text_width(x, face, size, w)).fold(0., f32::max);
        let n = t.head.len();
        let mut wants = vec![(0f32, 0f32); n];
        let mut want = |k: usize, least: f32, best: f32| if let Some(x) = wants.get_mut(k) { *x = (x.0.max(least.min(best)), x.1.max(best)) };
        for (k, h) in t.head.iter().enumerate() {
            match h {
                Head::Text(h) => { let all = text_width(h, LABEL, size, w); want(k, if t.numeric { all } else { words(h, LABEL, size) }, all) }
                Head::Full { pre, text, title, sub } => {
                    let all = text_width(text, LABEL, size, w);
                    let em = size;
                    if title.is_some() && t.numeric { want(k, 5.5 * em, all.clamp(5.5 * em, 11. * em)) } else { want(k, words(text, LABEL, size), all) }
                    for s in [pre, sub].into_iter().flatten() { want(k, words(s, NUM, small), text_width(s, NUM, small, w).min(11. * em)) }
                }
            }
        }
        for r in rows {
            for (k, c) in slots(r, t.price_at).iter().enumerate() {
                let caret = if k == 0 && !r.ladder.is_empty() { 14. } else { 0. };
                match c {
                    Slot::Price(p) => { let x = p.map_or(12., |p| text_width(&money.text(p, false), NUM, size, w) + 26.); want(k, x, x) }
                    Slot::Cell(Cell::Text(s)) => { let all = text_width(s, BODY, size, w) + caret; want(k, if is_number(s) || t.numeric && k > 0 { all } else { words(s, BODY, size) + caret }, all) }
                    Slot::Cell(Cell::Full { text, sub, items, .. }) => {
                        let all = text_width(text, BODY, size, w) + caret;
                        want(k, if t.numeric && k > 0 { all } else { words(text, BODY, size) + caret }, all);
                        if let Some(s) = sub { want(k, words(s, BODY, small), text_width(s, BODY, small, w)) }
                        let each: Vec<f32> = items.iter().map(|i| text_width(&i.label, BODY, small, w) + SMALL + 3.).collect();
                        want(k, each.iter().copied().fold(0., f32::max), each.iter().sum::<f32>() + GAP * each.len().saturating_sub(1) as f32);
                    }
                }
            }
        }
        // A pixel more: what is measured and what is drawn differ by a hair.
        let wants: Vec<_> = wants.iter().enumerate().map(|(k, x)| { let gap = if k + 1 < n { GAP } else { 0. }; (x.0.ceil() + 1. + gap, x.1.ceil() + 1. + gap) }).collect();
        let wide = share(&wants, room);
        let right = |k: usize| t.price_at == Some(k) || t.numeric && k > 0;
        let place = |k: usize| div().flex().flex_col().flex_none().w(px(wide.get(k).copied().unwrap_or(40.))).when(k + 1 < n, |d| d.pr(px(GAP))).when(right(k), |d| d.items_end().text_right());

        let heads = div().flex().flex_none().items_end().mt(px(4.)).pb(px(2.)).border_b_1().border_color(LINE).label(MD).text_color(DIM).children(t.head.iter().enumerate().map(|(k, h)| match h {
            // No words, no line: nothing but the rule under it.
            Head::Text(h) => place(k).children((!h.is_empty()).then(|| h.clone())).into_any_element(),
            Head::Full { pre, text, title, sub } => place(k).id(("head", at * 100 + k)).when_some(title.clone(), |d, t| d.tooltip(tip(t))).children(pre.as_ref().map(|p| div().text_size(SM).opacity(0.7).child(p.clone()))).child(div().line_height(relative(1.2)).child(text.clone()))
                .children(sub.as_ref().map(|s| div().num(SM).text_color(GOLD).child(s.clone()))).into_any_element(),
        }));
        let mut body: Vec<AnyElement> = vec![];
        for (j, r) in rows.iter().enumerate() {
            let (opens, is_open) = (!r.ladder.is_empty(), self.ladders.contains(&(at, j)));
            let cells = slots(r, t.price_at).into_iter().enumerate().map(|(k, c)| {
                let caret = (opens && k == 0).then(|| div().flex_none().w(px(14.)).pt(px(3.)).text_color(DIM).child(icon(if is_open { '\u{f0d7}' } else { '\u{f0da}' }, XS)));
                let inner = match c {
                    Slot::Price(p) => money.price(p, false).into_any_element(),
                    Slot::Cell(Cell::Text(s)) => { let s: SharedString = s.clone().into(); div().relative().children(word(|| s.clone())).child(s.clone()).into_any_element() }
                    Slot::Cell(Cell::Full { text, sub, items, hi }) => div().flex().flex_col().min_w_0().when(!text.is_empty(), |d| d.child(div().when(*hi, |d| d.text_color(GOLD_HI)).child(text.clone())))
                        .children(sub.as_ref().map(|s| note(s.clone())))
                        .when(!items.is_empty(), |d| d.child(div().flex().flex_wrap().gap_x(px(GAP)).gap_y(px(2.)).body(SM).text_color(DIM).children(items.iter().enumerate().map(|(m, it)| {
                            about(div().placed(SharedString::from(format!("part {at} {j} {k} {m}"))), &Tip::of(&it.name), &self.popups).flex().flex_none().items_center().gap(px(3.)).child(art(&Named::new(it.name.clone()), SMALL, '\u{f128}')).child(it.label.clone())
                        })))).into_any_element(),
                };
                match caret { Some(c) => place(k).child(div().flex().items_start().child(c).child(inner)), None => place(k).child(inner) }
            });
            let line = div().placed(SharedString::from(format!("row {at} {j}"))).flex().flex_none().items_start().py(px(3.)).border_b_1().border_color(LINE_SOFT).when(at_level(r), |d| d.bg(ACCENT_SOFT)).children(cells)
                .when(opens, |d| d.folds(is_open).cursor(woke_ui::cursors::ROW).hover(|s| s.bg(ACCENT_SOFT)).on_click(cx.listener(move |b, _, _, cx| { if !b.ladders.remove(&(at, j)) { b.ladders.insert((at, j)); } cx.notify() })));
            body.push(line.into_any_element());
            if is_open && opens { body.push(ladder(&r.ladder).into_any_element()) }
        }
        let whole = div().flex().flex_col().flex_none().child(heads).children(body);
        let whole = match (t.numeric, t.fold) {
            (true, None) => div().id(("scrolls", at)).flex().flex_col().flex_none().max_h(px(TALL)).overflow_scroll().child(whole).into_any_element(),
            (true, Some(_)) => div().id(("scrolls", at)).flex().flex_col().flex_none().overflow_x_scroll().child(whole).into_any_element(),
            _ => whole.into_any_element(),
        };
        let fold = (!open).then(|| div().placed(("unfold", at)).flex().flex_none().items_center().gap(px(4.)).mt(px(4.)).py(px(2.)).body(SM).text_color(GOLD).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).child(t.fold_label.clone().unwrap_or_default()).child(icon('\u{f0da}', XS))
            .on_click(cx.listener(move |b, _, _, cx| { b.unfolded.insert(at); cx.notify() })));
        div().flex().flex_col().flex_none().child(whole).children(fold).into_any_element()
    }
}

/// A mod's tiers, best first.
fn ladder(all: &[Rung]) -> Div {
    let weighted = all.iter().any(|r| r.weight.is_some_and(|w| w > 0.));
    let num = woke_net::js::num;
    let column = |f: &dyn Fn(&Rung) -> String| div().flex().flex_col().gap(px(1.)).children(all.iter().map(|r| div().min_h(tall(15.)).whitespace_nowrap().child(f(r))));
    div().flex().flex_none().gap(px(12.)).pl(px(18.)).pt(px(2.)).pb(px(6.)).border_b_1().border_color(LINE_SOFT).body(SM).text_color(FAINT)
        .child(column(&|r| r.label.clone().unwrap_or_else(|| format!("T{}", r.tier))).flex_none().min_w(wider(18.)))
        .child(column(&|r| r.text.clone().unwrap_or_else(|| if r.min == r.max { num(r.min) } else { format!("{}–{}", num(r.min), num(r.max)) })).flex_1().min_w_0())
        .child(column(&|r| r.level.map_or(String::new(), |l| format!("ilvl {l}"))).flex_none())
        .when(weighted, |d| d.child(column(&|r| r.weight.filter(|w| *w > 0.).map_or(String::new(), |w| format!("weight {}", num(w)))).flex_none()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn columns_share_the_room() {
        assert_eq!(share(&[(10., 100.), (20., 100.)], 400.), [200., 200.]);
        assert_eq!(share(&[(50., 250.), (50., 50.)], 200.), [150., 50.]);
        // Too narrow for its longest words: it is as wide as they are.
        assert_eq!(share(&[(150., 250.), (100., 100.)], 200.), [150., 100.]);
        assert!(is_number("12–14 / 8–9") && !is_number("12 Life") && !is_number(""));
    }
    #[test]
    fn rows_with_nothing_to_say() {
        assert!(!says_something(&Row::new("Drops in").value(" ")) && says_something(&Row::new("Alone")) && says_something(&Row::new("Orb").value("").item("Orb of Chance")));
        assert!(wordy(&Row::new("a").item("a").note("a note of more than twenty")) && !wordy(&Row::new("a").note("a note of more than twenty")));
    }
}
