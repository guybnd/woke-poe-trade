//! The item of the tooltip look: its name plate, its lines in the game's order, and the Corrupted line with what
//! stands at its ends while Alt is held.
use super::frame::text_width;
use super::header::rarity_colour;
use super::item_tip::text::{LINE_FACE, Span, brighter, span};
use super::list::paint;
use super::magic_menu::Scope;
use super::motion::{Spot, frame, framed, spotted};
use super::numbers::Num;
use super::row::{kind_colour, word_colour};
use super::tooltip::{LineId, Pop};
use woke_ui::beside::Beside as _;
use super::tooltip_add::{GroupBox, PREFIX, SUFFIX};
use super::tooltip_line::{LINE, Lead, TIER, Tag, TipRow, chip_width, num_width, tag_chip};
use super::Panel;
use gpui::{AnyElement, Bounds, Context, Hsla, MouseButton, Rgba, Window, canvas, div, prelude::*, px};
use woke_core::parser::item::ItemRarity;
use woke_price::actions::{Fracture, is_total, rarity::{self, Step}};
use woke_price::filters::item_filters::{can_be_fractured, has_rarity_chip};
use woke_price::look::kind;
use woke_price::look::order::{AffixSide, SideSlots, is_empty_row};
use woke_price::look::text::{self, Part as Piece};
use woke_price::look::tooltip::{Part, TipLine, Tone, Words};
use woke_choices::Ranges;
use woke_price::*;
use woke_ui::parts::{item_bar, moves::Folds as _};
use super::tooltip::Marked as _;
use woke_ui::places;
use woke_ui::text_input::{show_number, wheel};
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip};
use woke_price::filters::presets::VIRTUAL;

const LABEL_INK: Rgba = c(0x8f8778);
const VALUE: Rgba = c(0xffffff);
const RAISED: Rgba = c(0x8888ff);
const DPS: Rgba = c(0xe8e2d6);
const PLATE: f32 = 54.;
const SANCTIFIED: Rgba = c(0xf2dc96);

/// The colour of a number's name. The elements and chaos stay grey, as their numbers have the colour.
fn name_ink(key: &str) -> Rgba {
    match key {
        "phys" => c(0xe6cfa2), "crit" => c(0x45c8ee), "aps" | "reload" => c(0xa9d8a0), "armour" => c(0xd9a066),
        "evasion" => c(0x8fd08a), "es" => c(0x7fe6f0), _ => LABEL_INK,
    }
}
fn tone(t: Tone) -> Rgba { match t { Tone::White => VALUE, Tone::Raised => RAISED, Tone::Of(p) => paint(p) } }
/// A mod's words in the app's own colours.
pub(crate) fn inked(pieces: Vec<(String, Piece)>, ink: Rgba, not: bool) -> Vec<Span> {
    pieces.into_iter().map(|(t, p)| span(t, LINE_FACE, match p { _ if not => BAD_FG, Piece::Word(w) => word_colour(w), Piece::Range => super::tooltip_range::RANGE_INK, _ => ink })).collect()
}
/// A word of the item that is a choice: framed while it's on.
pub(crate) fn word(id: &'static str, on: bool) -> gpui::Stateful<gpui::Div> {
    div().marked(id).flex().items_center().px(px(5.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(ca(0xd4a64a, 0.12)))
        .relative().when(on, |d| d.child(frame()))
}
/// What the folds are kept under.
const RUNES: &str = "runes";
/// How wide the arrow beside the sockets is to click, and a rune there.
const FOLD_ARROW: f32 = 14.;
const RUNE: f32 = 20.;
/// "3 mods" and whether they are shown, to click.
fn mods_fold(d: gpui::Stateful<gpui::Div>, n: usize, open: bool, ink: Rgba, w: &Window) -> (f32, gpui::Stateful<gpui::Div>) {
    let words = if n == 1 { "1 mod".to_owned() } else { format!("{n} mods") };
    (num_width(&words, 11., w) + 13., d.flex().items_center().gap(px(4.)).num(XS).semibold().text_color(ink).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).whitespace_nowrap()
        .child(div().w(px(9.)).flex().justify_center().child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.)))).child(words)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()))
}
/// A word's colour, brighter while it's on.
fn lit(ink: Rgba, on: bool) -> Hsla { match on { true if ink == LABEL_INK => c(0xddd3bf).into(), true => brighter(ink.into()), false => ink.into() } }

impl Panel {
    pub(crate) fn tip_wide(&self) -> f32 { self.frame.inner() + 32. }

    pub(crate) fn tooltip_item(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (tip_now, alt, wide) = (self.tip(), self.alt_held(window), self.tip_wide());
        let gone = self.tooltip.gone.clone();
        self.tooltip.tier_line = None;
        self.tooltip.under_box.clear();
        // What a granted skill does, for its tooltip.
        if self.data.is_poe2() && !self.tooltip.skills_asked && tip_now.sections.iter().any(|s| s.0 == Part::Skills) {
            self.tooltip.skills_asked = true;
            cx.background_spawn(async { super::item_tip::named::read(true) }).detach();
        }
        let tablet = self.tablet_tip();
        // A tablet's mods are lines of its search, and its sides aren't searched.
        let slots = tip_now.slots.filter(|_| tablet.is_none());
        let gem = self.gem_tip();
        let listed = self.picked_lines();
        self.find_map_rows();
        self.tooltip.cells.borrow_mut().clear();
        // Each section's rows, a side with each.
        let mut sections: Vec<(Part, Vec<(Option<AffixSide>, Drawn)>)> = vec![];
        if let Some(f) = &tablet {
            let rows = self.tablet_rows(f, &tip_now, alt, window, cx);
            sections.extend([Part::Implicits, Part::Mods, Part::Mods].into_iter().zip(rows).filter(|s| !s.1.is_empty()).map(|(p, rows)| (p, rows.into_iter().map(|r| (None, Drawn::Line(Box::new(r)))).collect())));
        }
        if let Some(g) = &gem {
            let rows = self.gem_rows(g, alt, window, cx);
            sections.extend(rows.into_iter().map(|(p, rows)| (p, rows.into_iter().map(|r| (None, Drawn::Line(Box::new(r)))).collect())));
        }
        let mut legacies_in = false;
        for (part, lines) in tip_now.sections.iter().filter(|_| tablet.is_none()) {
            let mut rows = vec![];
            for l in lines {
                // A Mageblood's legacies are lines to click, where the first one stands.
                if let Words::Line(t) = &l.words && l.row.is_none() && super::legacies::is_legacy(t) && self.preset().filters.mageblood.is_some() {
                    if !std::mem::replace(&mut legacies_in, true) { rows.extend(cx.part_if_any(self, window, |t, w, cx| t.legacies(wide, w, cx)).map(|el| (None, Drawn::Whole(el)))) }
                    continue;
                }
                let f = l.row.map(|at| self.stats()[at].head().clone());
                if f.as_ref().is_some_and(|f| gone.contains(&f.id) || f.out) { continue }
                // A gem's own numbers are drawn above; what else it says isn't searched.
                if gem.is_some() && f.as_ref().is_none_or(woke_price::vaal_gem::is_gem_sockets) { continue }
                if f.is_none() && let Words::Line(t) = &l.words && (listed.contains(&super::picker::only_words(t)) || self.is_picked_line(&tip_now, t)) { continue }
                let side = l.side;
                if l.words != Words::Group && let Some(FilterOrGroup::Group(g)) = l.row.map(|at| self.stats()[at].clone()) {
                    rows.extend(self.leader_lines(l, &g, *part, alt, window, cx).into_iter().map(|r| (side, Drawn::Line(Box::new(r)))));
                    continue;
                }
                if l.words == Words::Group && let Some(FilterOrGroup::Group(g)) = l.row.map(|at| self.stats()[at].clone()) { rows.push((side, Drawn::Whole(self.stat_group(&g, false, window, cx)))); continue }
                rows.push((side, Drawn::Line(Box::new(self.tip_row(l, f.as_ref(), *part, alt, window, cx)))));
            }
            if !rows.is_empty() { sections.push((*part, rows)) }
        }
        // Its sockets, over the runes in them.
        let asked: Vec<RowId> = self.stats().iter().map(|s| s.head()).filter(|f| f.origin == Some(Origin::Rune) && !f.disabled && !f.out).map(|f| f.id).collect();
        self.tooltip.runes_out.extend(asked);
        if let Some(mut row) = self.sockets_line(cx).filter(|_| !self.known_by_name()) {
            let enchants = sections.iter_mut().find(|s| s.0 == Part::Enchants);
            // Only what the runes give folds: the item's own enchantments stay.
            let of_rune = |r: &(Option<AffixSide>, Drawn)| match &r.1 { Drawn::Line(l) => match l.id { Some(LineId::Row(id)) => Some(id).filter(|id| self.is_rune(*id)), _ => None }, _ => None };
            let runes: Vec<RowId> = enchants.iter().flat_map(|s| s.1.iter().filter_map(of_rune)).collect();
            if !runes.is_empty() { let (w, fold) = self.runes_fold(&runes, window, cx); row.lead = Some((w, Some(fold))) }
            let line = (None, Drawn::Line(Box::new(row)));
            match enchants {
                Some(s) => { s.1.retain(|r| !matches!(&r.1, Drawn::Line(l) if matches!(l.id, Some(LineId::Row(id)) if self.folded_away(id)))); s.1.insert(0, line) }
                None => { let at = sections.iter().take_while(|s| s.0 == Part::Props).count(); sections.insert(at, (Part::Enchants, vec![line])) }
            }
        }
        let as_lines = |rows: Vec<TipRow>| rows.into_iter().map(|r| (None, Drawn::Line(Box::new(r)))).collect::<Vec<_>>();
        if self.adds_quality() && let Some(q) = self.named_line(Num::Quality, "Quality") {
            match sections.iter_mut().find(|s| s.0 == Part::Props) { Some(s) => s.1.splice(0..0, as_lines(vec![q])).for_each(drop), None => sections.insert(0, (Part::Props, as_lines(vec![q]))) }
        }
        if self.known_by_name() {
            let rows = as_lines(self.named_rows(cx));
            let at = sections.iter().take_while(|s| s.0 == Part::Props).count();
            if !rows.is_empty() { sections.insert(at, (Part::Props, rows)) }
        }
        self.make_weights(window, cx);
        let (added, boxes) = if tablet.is_some() { (vec![], vec![]) } else { self.added_lines(alt, window, cx) };
        let mut open: Vec<_> = if tablet.is_some() { vec![] } else { self.picked_slots(&tip_now) }.into_iter().chain(added).map(|r| (None, Drawn::Line(Box::new(r)))).chain(boxes.into_iter().map(|b| (None, Drawn::Group(Box::new(b))))).collect();
        // Under the suffixes there is room for their heading, held Alt or not: no line moves with it.
        if !open.is_empty() && slots.is_some() { open.insert(0, (None, Drawn::Whole(div().h(px(17.)).into_any_element()))) }
        let more: Vec<_> = self.gone_line(cx).into_iter().chain(self.more_filters(if tablet.is_some() || gem.is_some() { 0 } else { tip_now.hidden }, cx)).map(|el| (None, Drawn::Whole(el))).collect();
        if !open.is_empty() || !more.is_empty() {
            match sections.iter_mut().find(|s| s.0 == Part::Mods) { Some(s) => s.1.extend(open.into_iter().chain(more)), None => sections.push((Part::Mods, open.into_iter().chain(more).collect())) }
        }
        // What is picked from a list stands where the item says it.
        let legacies = if legacies_in { None } else { cx.part_if_any(self, window, |t, w, cx| t.legacies(wide, w, cx)) };
        let lists: Vec<AnyElement> = legacies.into_iter().chain(cx.part_if_any(self, window, |t, w, cx| t.picker_box(w, cx))
            .map(|el| div().marked("tip-list").px(px(12.)).py(px(3.)).child(el).into_any_element())).collect();
        if !lists.is_empty() {
            let lists = lists.into_iter().map(|el| (None, Drawn::Whole(el)));
            match sections.iter_mut().find(|s| s.0 == Part::Mods) { Some(s) => s.1.extend(lists), None => sections.push((Part::Mods, lists.collect())) }
        }
        let facts = self.picked_facts();
        let rows: Vec<&TipRow> = sections.iter().flat_map(|s| &s.1).flat_map(|r| match &r.1 { Drawn::Line(l) => vec![&**l], Drawn::Group(g) => std::iter::once(&g.head).chain(&g.rows).collect(), _ => vec![] }).chain(&facts).collect();
        self.tooltip.box_wide = super::tooltip_range::box_width(&rows, window);
        let mut parts: Vec<AnyElement> = vec![];
        let mods_first = sections.first().is_some_and(|s| s.0 == Part::Mods) && slots.is_some();
        for (part, rows) in sections {
            // The prefixes and the suffixes stand apart where the item tells them.
            let sides = part == Part::Mods && slots.is_some();
            let mut group: Vec<(Option<AffixSide>, Vec<AnyElement>)> = vec![];
            for (side, row) in rows {
                let side = side.filter(|s| sides && *s != AffixSide::Both);
                let el = match row { Drawn::Whole(el) => el, Drawn::Line(l) => self.drawn_line(*l, wide, window, cx), Drawn::Group(g) => self.drawn_group(*g, wide, window, cx) };
                match group.last_mut() { Some(g) if g.0 == side => g.1.push(el), _ => group.push((side, vec![el])) }
            }
            let mut heads = slots.filter(|_| alt && sides).map(|s| (Some(s.prefix), Some(s.suffix)));
            let suffix = group.iter().rposition(|g| g.0 == Some(AffixSide::Suffix));
            let rows = div().relative().flex().flex_col().children(group.into_iter().enumerate().map(|(i, (side, rows))| {
                let head = heads.as_mut().and_then(|h| match side { Some(AffixSide::Prefix) => h.0.take(), Some(AffixSide::Suffix) if Some(i) == suffix => h.1.take(), _ => None });
                self.side_box(side.filter(|_| alt), head, tip_now.empty, rows, cx)
            }));
            // A side without a mod has its open slot all the same.
            let rows = rows.children(heads.map(|h| [(AffixSide::Prefix, h.0), (AffixSide::Suffix, h.1)].into_iter().filter_map(|(s, h)| Some(self.side_head_line(s, h?, tip_now.empty, cx))).collect::<Vec<_>>()).unwrap_or_default());
            parts.push(rows.into_any_element());
        }
        let last = div().flex().flex_col().children(self.corrupted_line(alt, window, cx)).children(self.state_line(alt, cx)).children(facts.into_iter().map(|r| self.drawn_line(r, wide, window, cx)).collect::<Vec<_>>()).into_any_element();
        parts.push(last);
        let kind = self.plate_kind();
        let (poe2, edge) = (self.data.is_poe2(), c(kind.1));
        let sep = || div().relative().h(px(14.)).child(div().absolute().left_0().right_0().top(px(3.)).h(px(8.)).child(item_bar::section_line(Some(kind.0), poe2, edge)));
        let mut body = div().marked("item").relative().flex().flex_col().w(px(wide)).bg(c(0x050403)).pb(px(4.))
            .child({ let at = self.tooltip.item_at.clone(); canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full() })
            .children(gem.is_some().then(|| self.gem_scene(wide)).flatten())
            .child(self.name_plate(wide, window, cx));
        // Its first line can be a prefix, whose heading then needs a line's end over it.
        if mods_first { body = body.child(div().h(px(14.))) }
        for (i, p) in parts.into_iter().enumerate() { body = body.when(i > 0, |d| d.child(sep())).child(p) }
        body.into_any_element()
    }

    /// Whose pictures its plate and lines are, and the colour of its edge without them.
    fn plate_kind(&self) -> (&'static str, u32) {
        if self.gem_tip().is_some() { return ("gem", 0x1ba29b) }
        match self.item.rarity { Some(ItemRarity::Unique) => ("unique", 0xaf6025), Some(ItemRarity::Rare) => ("rare", 0xffff77), Some(ItemRarity::Magic) => ("magic", 0x8888ff), _ => ("normal", 0xc8c8c8) }
    }

    // ---- the plate ----

    /// An unidentified unique checked as one its base can be: its copy names only the base.
    fn as_unique(&self) -> bool { self.item.is_unidentified && self.item.info.namespace == woke_core::Namespace::Unique }
    /// "Hypnotic Eye", as the item is named.
    pub(crate) fn given_name(&self) -> String {
        if self.item.raw_text == VIRTUAL || self.as_unique() { return self.item.info.name.clone() }
        let mut lines = self.item.raw_text.split("--------").next().unwrap_or("").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("Item Class:") && !l.starts_with("Rarity:"));
        lines.next().map_or_else(|| self.heading().to_string(), String::from)
    }
    fn name_plate(&mut self, wide: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let kind = self.plate_kind();
        let name = self.given_name();
        if self.gem_tip().is_some() { return self.gem_plate(name, wide, window) }
        let size = [18., 17., 16., 15., 14.].into_iter().find(|s| text_width(&name, px(*s), window) < wide - 90.).unwrap_or(13.);
        div().marked("plate").relative().w(px(wide)).h(px(PLATE)).pt(px(6.)).flex().flex_col().items_center()
            .child(item_bar::name_bar(Some(kind.0), true, self.data.is_poe2(), c(kind.1)))
            .children(self.plate_end())
            .child(div().marked("plate-name").relative().label(px(size)).line_height(px(22.)).whitespace_nowrap().text_color(rarity_colour(self.item.rarity)).children(places::word(|| name.clone())).child(name)
                // Its mods can't be read on the item, so the name shows them.
                .map(|d| if self.as_unique() {
                    let tip = super::by_name::in_check::unique_tip(&self.data, &self.item.info);
                    self.with_name_menu(d, super::item_menu::Named::Item(self.item.info.ref_name.clone())).tooltip(super::item_tip::inspect::kept_by(self.tip_keeps(), super::item_tip::inspect::with_menu(tip)))
                } else { d }))
            .child(div().relative().flex().items_center().label(px(15.)).line_height(px(20.)).whitespace_nowrap().text_color(rarity_colour(self.item.rarity)).children(self.base_line(window, cx)))
            .into_any_element()
    }
    /// Rarity, base and class, each a word to click.
    fn base_line(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let base = self.item.unique_base.as_ref().map_or_else(|| self.item.info.name.clone(), |b| b.name.clone());
        let mut out = vec![];
        let f = &self.preset().filters;
        if let Some(r) = f.rarity.as_ref().filter(|_| has_rarity_chip(&self.item)) {
            let on = Step::of(r) != Step::Any;
            let said = self.rarity_said();
            let help = rarity::clash(said, self.stats()).unwrap_or_else(|| format!("{} items only\n[[Scroll]] to change", said.label()));
            out.push(word("rarity", on).text_color(lit(step_ink(said), on)).child(said.label()).tooltip(tip(help))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.tooltip.pop = None; let to = if on { Step::Any } else { said }; this.to_rarity(to, cx) }))
                .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| if let Some(up) = wheel::notch("rarity", e, cx) { this.wheel_rarity(up, cx) })).into_any_element());
            // A button of its own, a little way off: missed by a hair, the word would go off.
            out.push(self.opens(Pop::Rarity, word("rarity-arrow", false).h(px(20.)).mr(px(3.)).tooltip(tip("Another rarity")).child(icon('\u{f078}', px(8.)).text_color(c(0xa0978a))), cx));
        }
        if let Some(kind) = self.tablet_word(cx) { out.push(kind); return out }
        if let Some(words) = self.tier_words(&base, window, cx) { out.extend(words); return out }
        if let Some(bases) = self.opens_bases(word("unique-base", self.swapped.is_some()), cx) { out.push(bases); return out }
        let class = self.item.category.as_ref().map(|c| c.as_str().to_owned()).unwrap_or_default();
        let scopes = self.scopes();
        if !scopes.contains(&Scope::Any) || self.item.rarity == Some(ItemRarity::Unique) { out.push(div().px(px(4.)).child(base).into_any_element()); return out }
        let (any, scope) = (self.scope() == Scope::Any, self.scope());
        let to = |to: Scope, d: gpui::Stateful<gpui::Div>, cx: &mut Context<Self>| d
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.to_scope(to, cx) }))
            .on_mouse_down(MouseButton::Right, cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| this.open_magic_menu(e.position, cx)));
        let ink = rarity_colour(self.item.rarity);
        // The class is a word of the base's name where it has one: "Siege Crossbow". This base only is the whole name.
        match base.split_once(class.as_str()).filter(|_| !class.is_empty()) {
            Some((before, after)) => {
                let on = !any && scope == Scope::Own;
                let mut name = vec![];
                if !before.trim().is_empty() { name.push(to(Scope::Own, word("base", false).pr(px(2.)), cx).tooltip(tip("This base only")).child(before.trim().to_owned()).into_any_element()) }
                name.push(to(Scope::Any, word("class", any).px(px(3.)).when(any, |d| d.text_color(lit(ink, true))), cx).tooltip(tip("Any of this class")).child(class).into_any_element());
                if !after.trim().is_empty() { name.push(to(Scope::Own, word("base-end", false), cx).child(after.trim().to_owned()).into_any_element()) }
                out.push(div().relative().flex().items_center().when(on, |d| d.text_color(lit(ink, true)).child(frame())).children(name).into_any_element());
            }
            None => {
                out.push(to(Scope::Own, word("base", scope == Scope::Own).text_color(lit(ink, scope == Scope::Own)), cx).tooltip(tip("This base only")).child(base).into_any_element());
                if !class.is_empty() { out.push(to(Scope::Any, word("class", any).text_color(lit(ink, any)), cx).tooltip(tip("Any of this class")).child(class).into_any_element()) }
            }
        }
        out
    }
    /// What opens a box over the item: a second press shuts it.
    pub(crate) fn opens(&self, pop: Pop, d: gpui::Stateful<gpui::Div>, cx: &mut Context<Self>) -> AnyElement {
        let spots = self.tooltip.spots.clone();
        d.relative().child(canvas(move |b, _, _| { spots.borrow_mut().insert(pop, b); }, |_, _, _, _| ()).absolute().size_full())
            .shuts_again(cx, move |this| this.tooltip.pop == Some(pop))
            .on_click(cx.listener(move |this, _, w, cx| if woke_ui::beside::was_open() || this.tooltip.pop == Some(pop) { this.shut_pop(w, cx); } else if pop == Pop::Add { let first = woke_price::add::groups_of(&this.preset().filters)[0].id; this.open_adding(first, w, cx) } else { this.open_pop(pop, w, cx) })).into_any_element()
    }
    /// Any of its class, or this base.
    fn to_scope(&mut self, to: Scope, cx: &mut Context<Self>) {
        for _ in 0..3 { if self.scope() == to || !self.scopes().contains(&to) { return } self.step_scope(cx) }
    }
    /// The rarity its word says: the one searched for, and with any searched for the last one that was, at first the item's own.
    pub(crate) fn rarity_said(&self) -> Step {
        let now = self.preset().filters.rarity.as_ref().map_or(Step::Any, Step::of);
        let own = match self.item.rarity { Some(ItemRarity::Magic) => Step::Magic, Some(ItemRarity::Rare) => Step::Rare, _ => Step::Normal };
        if now == Step::Any { self.tooltip.rarity_was.unwrap_or(own) } else { now }
    }
    /// The wheel over the word: one off goes on as it is, one on goes a rarity up or down and stops at the ends.
    fn wheel_rarity(&mut self, up: bool, cx: &mut Context<Self>) {
        let (said, on) = (self.rarity_said(), self.preset().filters.rarity.as_ref().is_some_and(|r| Step::of(r) != Step::Any));
        let all = &rarity::steps(self.item.category.as_ref())[1..];
        let at = all.iter().position(|s| *s == said).unwrap_or(0);
        let to = if !on { said } else if up { all[(at + 1).min(all.len() - 1)] } else { all[at.saturating_sub(1)] };
        if !on || to != said { self.to_rarity(to, cx) }
    }
    pub(crate) fn to_rarity(&mut self, to: Step, cx: &mut Context<Self>) {
        self.tooltip.rarity_was = Some(if to == Step::Any { self.rarity_said() } else { to });
        let base = woke_net::prices::lookup::is_valuable_base(&self.item) && !self.item.is_unidentified;
        self.edit(cx, |p| for _ in 0..4 {
            if p.filters.rarity.as_ref().is_none_or(|r| Step::of(r) == to) { break }
            p.step_rarity(base);
        });
    }

    // ---- its lines ----

    /// A line that is on or off says what it could have rolled.
    pub(crate) fn shows_ranges(&self, on: bool) -> bool { match self.kit.player().ranges { Ranges::Always => true, Ranges::Ticked => on, Ranges::Off => false } }
    fn tip_row(&mut self, l: &TipLine, f: Option<&StatFilter>, part: Part, alt: bool, window: &Window, cx: &mut Context<Self>) -> TipRow {
        let (on, not) = (f.is_some_and(|f| !f.disabled && !f.not), f.is_some_and(|f| f.not && !f.disabled));
        let ranges = self.known_by_name() || self.shows_ranges(on || not);
        let words = match &l.words {
            Words::Prop { label, value, dps, key } => {
                let mut out = vec![span(format!("{label}: "), LINE_FACE, if not { BAD_FG } else { name_ink(key) })];
                for (i, (v, t)) in value.iter().enumerate() {
                    if i > 0 { out.push(span(", ", LINE_FACE, LABEL_INK)) }
                    out.push(span(v.clone(), LINE_FACE, if *key == "dps" { if on { GOLD_HI } else { DPS } } else { tone(*t) }));
                }
                if let Some(d) = dps { out.push(span(format!(" ({d})"), LINE_FACE, if on { GOLD_HI } else { DPS })) }
                if f.is_some_and(|f| self.raised_by_runes(f)) { out[1..].iter_mut().filter(|s| &*s.text != ", ").for_each(|s| s.color = super::runes_in::ADDED.into()) }
                out
            }
            // In the game's violet, the skill's own name underlined.
            Words::Line(t) if part == Part::Skills => {
                let (name, ink) = (look::tooltip::skill_name(t), if not { BAD_FG } else { RAISED });
                let (before, after) = t.split_once(name).unwrap_or((t, ""));
                let named = Span { under: Some(gpui::Hsla::from(Rgba { a: 0.7, ..ink })), ..span(name, LINE_FACE, ink) };
                vec![span(before, LINE_FACE, ink), named, span(after, LINE_FACE, ink)]
            }
            Words::Line(t) => {
                let mut pieces = vec![];
                text::words(t, &mut pieces);
                pieces.retain(|p| ranges || p.1 != Piece::Range);
                inked(pieces, kind_colour(l.kind), not)
            }
            Words::Row if f.is_some_and(|f| f.map_extra) => super::Panel::number_words(&f.map_or(String::new(), text::row_text), not),
            Words::Row | Words::Group => f.map_or(vec![], |f| {
                let own = text::line_ranges(f, &self.item).or_else(|| if f.sources.len() > 1 && !is_total(f) { look::divine::summed_range(&f.sources) } else { None });
                let mut pieces = text::line(&text::row_text(f), f.roll.as_ref().map(|r| r.value), text::roll_pair(f), own.as_ref(), self.data.is_poe2());
                pieces.retain(|p| ranges || p.1 != Piece::Range);
                inked(pieces, kind_colour(l.kind), not)
            }),
        };
        // The quality is one of the header's own numbers.
        let quality = matches!(&l.words, Words::Prop { key: "quality", .. }).then(|| self.num(Num::Quality)).flatten().filter(|_| f.is_none());
        if let Some(q) = quality {
            let on = !q.disabled;
            let reach = if on { self.reach_of(LineId::Head(Num::Quality)) } else { None };
            return TipRow { reach, id: Some(LineId::Head(Num::Quality)), on, nums: Some([Some(q.value), q.max]), ..TipRow::plain(words) }
        }
        let nums = f.filter(|f| f.roll.is_some() && (f.option.is_none() || is_empty_row(f)) && f.oils.is_empty()).and_then(|f| f.roll.as_ref()).map(|r| [r.min, r.max]);
        let id = f.map(|f| LineId::Row(f.id));
        let reach = id.filter(|_| on).and_then(|id| self.reach_of(id));
        // A long line has no room for both beside its middle: then the sockets alone say how many runes it is.
        let percent = self.divine_chip(l, window, cx);
        let mut runes = self.runes_chip(l, f, false, window, cx);
        if let (Some(a), Some(b)) = (&percent, &runes) {
            let (wide, said) = (self.tip_wide(), super::item_tip::text::lay(&words, LINE_FACE, f32::MAX, true, window).w);
            if (wide + said) / 2. > wide - 8. - a.0 - b.0 { runes = self.runes_chip(l, f, true, window, cx) }
        }
        let chips = match (percent, runes) {
            (Some(a), Some(b)) => Some((a.0 + b.0, div().flex().children([a.1, b.1]).into_any_element())),
            (a, b) => a.or(b),
        };
        TipRow {
            lead: f.and_then(|f| self.tip_lead(l, f, alt, window, cx)), id, words, on, not, any: false, nums, exact: false, before: None, rolled: l.divine.is_some() || chips.is_some(), after: None, chips, reach, value: f.and_then(|f| f.roll.as_ref()).map(|r| match l.raised { Some(by) if self.tooltip.raw.is_some() => (r.value / (1. + by / 100.)).ceil(), _ => r.value }), part: l.part,
            tags: skill_picture(l, part, self.line_high()).into_iter().chain(kind::orb_of(l.kind, l.vaal).map(|orb| (20., self.gave(orb, f.map_or_else(|| match &l.words { Words::Line(t) => t.clone(), _ => String::new() }, |f| f.id.0.to_string()), self.line_high().min(20.))))).chain(f.map_or(vec![], |f| self.line_tags(l, f, part, alt, window, cx))).collect(),
            skill: match &l.words { Words::Line(t) if part == Part::Skills => Some(t.clone()), _ => None },
            ranges: None,
            named: f.filter(|f| self.map_row(f.id).is_none() && f.hidden.is_none()).filter(|f| super::row::named_item(f).is_some() || l.adds.is_none() && self.has_tiers(f)).cloned(),
            help: f.and_then(|f| self.map_help(f.id).or_else(|| f.hidden.map(super::row::hidden_reason).filter(|t| t.contains(' ')).map(String::from))), head: false,
        }
    }
    /// At its left: what you do with it, and with Alt its tier.
    fn line_tags(&self, l: &TipLine, f: &StatFilter, part: Part, alt: bool, w: &Window, cx: &mut Context<Self>) -> Vec<Tag> {
        let (id, fact) = (f.id, self.facts.of(f.id));
        let key = |k: &'static str| (k, id.0 as usize);
        let mut out: Vec<Tag> = vec![];
        if self.map_row(id).is_some() { out.extend(self.map_line_tags(id, alt, w, cx)) }
        if let Some(at) = fact.fractured {
            let (word, ink, edge) = match at { Fracture::Only if f.disabled => ("Fractured", c(0x77705f), c(0x4a4536)), Fracture::Only => ("Fractured", c(0xc9b77c), c(0x8a7a4a)), Fracture::Any => ("Fractured", c(0x77705f), c(0x4a4536)), Fracture::Not => ("Not Fractured", BAD_FG, BAD_LINE) };
            // Room for its longest word, so that no click moves the line.
            out.push((chip_width("Not Fractured", w), tag_chip(key("tip-fractured"), word, ink, edge).when(at == Fracture::Any, |d| d.border_dashed().line_through()).tooltip(tip(if at == Fracture::Only && f.disabled { "Not searched\n[[Click]] to leave out fractured items" } else { super::row::fracture_help(at) }))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.edit(cx, |p| p.turn_fracture(id)) })).into_any_element()));
        }
        // An implicit can raise a mod too: only a catalyst's part can be taken off.
        if let Some(by) = l.raised.filter(|_| self.item.quality.is_some_and(|q| q > 0.) && self.item.category.as_ref().is_some_and(|c| c.is_jewellery())) {
            let (word, raw) = (format!("Q{}", show_number(by)), self.tooltip.raw.is_some());
            out.push((chip_width(&word, w), tag_chip(key("tip-catalyst"), word, if raw { c(0x77705f) } else { c(0x8fb8d8) }, if raw { c(0x4a4536) } else { c(0x4a6a86) }).when(raw, |d| d.border_dashed().line_through())
                .tooltip(tip(if raw { "Its roll before the catalyst\n[[Click]] for the roll with it" } else { "Raised by the catalyst\n[[Click]] for the roll before it" }))
                .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.turn_catalyst(cx) })).into_any_element()));
        }
        if part == Part::Enchants && let Some(art) = self.extras.rune_art.get(&id) {
            let picture = div().marked(key("tip-rune")).size(px(self.line_high().min(20.))).flex_none().child(item_picture(art, self.line_high().min(20.)));
            let picture = match self.extras.rune_names.get(&id).and_then(|n| n.first()) { Some(n) => self.names_item(picture, n.clone()), None => picture };
            out.push((20., picture.into_any_element()));
        }
        // Last, so nothing that stands there moves for it.
        if self.map_row(id).is_none() && f.not && !f.disabled {
            out.push((chip_width("Not", w), tag_chip(key("tip-not"), "Not", BAD_FG, BAD_LINE).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.tip_exclude(id, cx) })).into_any_element()));
        }
        out
    }

    /// What stands first at the line's left edge: a mod's tier, or the arrow of a total. A tier that waits for Alt has its
    /// place all the same, so Alt moves nothing.
    fn tip_lead(&self, l: &TipLine, f: &StatFilter, alt: bool, w: &Window, cx: &mut Context<Self>) -> Option<Lead> {
        let id = f.id;
        let key = |k: &'static str| (k, id.0 as usize);
        if l.adds.is_some() {
            let (n, open) = l.adds.filter(|_| is_total(f)).zip(self.facts.of(id).unfolded)?;
            let (wide, chip) = mods_fold(div().marked(key("tip-open")).debug_selector(move || format!("tip-open-{}", id.0)), n, open, kind_colour(kind::Kind::Pseudo), w);
            return Some((wide, Some(chip.on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.toggle_unfold(id, cx) })).into_any_element())));
        }
        let (words, ink, top) = self.tier_said(l, f)?;
        let wide = (num_width(&words, 11., w) + if top { 8. } else { 0. }).max(TIER);
        Some((wide, self.says_tiers(alt).then(|| self.on_tier(id, div().marked(key("tip-tier")), cx).flex().items_center().gap(px(4.)).num(XS).semibold().text_color(ink).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).child(words)
            .when(top, |d| d.child(div().size(px(4.)).rounded_full().bg(GOLD_HI))).into_any_element())))
    }
    /// "P1", its colour, and whether it is the best there is.
    fn tier_said(&self, l: &TipLine, f: &StatFilter) -> Option<(String, Rgba, bool)> {
        let tier = kind::tier(f);
        let (letter, ink) = match l.side { Some(AffixSide::Prefix) => ("P", PREFIX), Some(AffixSide::Suffix) => ("S", SUFFIX), _ => ("T", c(0x6a6256)) };
        (!tier.is_empty()).then(|| (tier.strip_prefix('T').map_or_else(|| tier.clone(), |n| format!("{letter}{n}")), ink, kind::is_top_tier(&tier)))
    }
    /// With Alt a side's mods are outlined, with its count and its open slot. Neither takes any room.
    fn side_box(&self, side: Option<AffixSide>, head: Option<SideSlots>, empty: [Option<usize>; 2], rows: Vec<AnyElement>, cx: &mut Context<Self>) -> AnyElement {
        let ink = match side { Some(AffixSide::Prefix) => PREFIX, Some(AffixSide::Suffix) => SUFFIX, _ => return div().relative().flex().flex_col().children(rows).into_any_element() };
        div().relative().flex().flex_col().children(rows)
            .child(div().absolute().top_0().bottom_0().left(px(3.)).right(px(3.)).rounded(px(3.)).border_1().border_color(Rgba { a: 0.42, ..ink }))
            .children(head.zip(side).map(|(s, side)| self.side_head_line(side, s, empty, cx))).into_any_element()
    }
    /// "Prefixes 2/3" and "+ Open prefix", on the line between the sections.
    fn side_head_line(&self, side: AffixSide, s: SideSlots, empty: [Option<usize>; 2], cx: &mut Context<Self>) -> AnyElement {
        let prefix = side == AffixSide::Prefix;
        let (ink, word, open, id) = if prefix { (PREFIX, "Prefixes", "Open Prefix", "open-prefix") } else { (SUFFIX, "Suffixes", "Open Suffix", "open-suffix") };
        let row = empty[usize::from(!prefix)].map(|at| self.stats()[at].head());
        let on = row.is_some_and(|f| !f.disabled);
        let can = row.is_some() || s.max > 0;
        div().absolute().left(px(8.)).map(|d| if prefix { d.top(px(-14.)) } else { d.bottom(px(-14.)) }).h(px(13.)).flex().items_center().gap(px(6.)).num(px(10.5)).line_height(px(12.)).whitespace_nowrap().text_color(ink)
            .child(div().px(px(3.)).bg(c(0x050403)).children(places::word(|| format!("{word} {}/{}", s.used, s.max))).child(format!("{word} {}/{}", s.used, s.max)))
            .when(can, |d| d.child(div().marked(id).px(px(5.)).rounded(px(2.)).border_1().border_color(Rgba { a: 0.6, ..ink }).bg(c(0x0a0807)).cursor_pointer().when(!on, |d| d.border_dashed()).when(on, |d| d.text_color(GOLD_HI).border_color(ACCENT))
                .hover(|s| s.text_color(GOLD_HI)).tooltip(tip(self.empty_help(side))).child(format!("{} {open}", if on { "\u{2713}" } else { "+" }))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.edit(cx, |p| p.toggle_empty(side)) })))).into_any_element()
    }
    /// An open prefix or suffix that is searched has a line of its own.
    fn picked_slots(&mut self, tip: &look::tooltip::Tip) -> Vec<TipRow> {
        [("Open Prefix", PREFIX), ("Open Suffix", SUFFIX)].into_iter().zip(tip.empty).filter_map(|((word, ink), at)| {
            let f = self.stats()[at?].head();
            if f.disabled { return None }
            let nums = f.roll.as_ref().map(|r| [r.min, r.max]);
            Some(TipRow { id: Some(LineId::Row(f.id)), on: true, nums, ..TipRow::plain(vec![span(word, LINE_FACE, ink)]) })
        }).collect()
    }
    /// "2 removed": puts the lines back that went with their x.
    fn gone_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let n = self.tooltip.gone.len();
        (n > 0).then(|| small_line("removed").child(icon('\u{f0e2}', px(9.))).child(format!("{n} removed")).tooltip(tip("Put them back")).on_click(cx.listener(|this, _, _, cx| this.put_back(cx))).into_any_element())
    }
    /// The filters with no line on the item.
    fn more_filters(&self, hidden: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        (hidden > 0).then(|| small_line("hidden").child(if self.hidden_too { format!("Hide {hidden}") } else { format!("+ {hidden} hidden") })
            .tooltip(tip("Hidden filters, such as rolls that can't vary"))
            .on_click(cx.listener(|this, _, _, cx| { this.hidden_too = !this.hidden_too; this.changed(cx) })).into_any_element())
    }

    /// A group stands in a frame, which takes no room from its lines.
    fn drawn_group(&mut self, g: GroupBox, wide: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let not = g.not;
        let lines: Vec<AnyElement> = std::iter::once(g.head).chain(g.rows).map(|r| self.drawn_line(r, wide, window, cx)).collect();
        div().relative().my(px(4.)).flex().flex_col().children(lines)
            .child(div().absolute().top_0().bottom_0().left(px(3.)).right(px(3.)).rounded(px(3.)).border_1().border_color(if not { BAD_LINE } else { ca(0xd4a64a, 0.45) })).into_any_element()
    }

    // ---- sockets, levels ----

    fn sockets_row(&self) -> Option<&StatFilter> { self.tooltip.tip.as_ref()?.sockets.map(|at| self.stats()[at].head()) }
    pub(crate) fn number_line(&mut self, id: LineId, words: Vec<Span>, on: bool, nums: [Option<f64>; 2]) -> TipRow { let reach = if on { self.reach_of(id) } else { None }; TipRow { id: Some(id), on, reach, nums: Some(nums), ..TipRow::plain(words) } }
    /// PoE 2: a ring for each socket, and faint ones for those it could have. A click on one asks for that many.
    fn sockets_line(&mut self, cx: &mut Context<Self>) -> Option<TipRow> {
        let f = self.sockets_row()?;
        let (id, on, not, r) = (f.id, !f.disabled && !f.not, f.not && !f.disabled, f.roll.clone()?);
        if self.tooltip.gone.contains(&id) { return None }
        let own = if self.known_by_name() { filters::poe2::usual_rune_sockets(&self.item) } else { self.item.rune_sockets.unwrap_or(0) };
        let after = self.rings(id, own as usize, filters::poe2::most_rune_sockets(&self.item) as usize, r.min.filter(|_| on).unwrap_or(0.), cx);
        Some(TipRow { not, after: Some(after), ..self.number_line(LineId::Row(id), vec![span("Sockets: ", LINE_FACE, LABEL_INK)], on, [r.min, r.max]) })
    }
    fn is_rune(&self, id: RowId) -> bool { self.row(id).is_some_and(|f| f.origin == Some(Origin::Rune)) }
    /// A rune's line that isn't shown as they are folded. One that is searched, or was since they were, stays: no click on
    /// it moves the lines under the mouse. Without a line for the sockets nothing could unfold them.
    pub(crate) fn folded_away(&self, id: RowId) -> bool {
        !self.kit.folds.is_open(RUNES) && self.is_rune(id) && self.row(id).is_some_and(|f| f.disabled) && !self.tooltip.runes_out.contains(&id)
            && self.sockets_row().is_some_and(|f| !self.tooltip.gone.contains(&f.id))
    }
    /// The rune a line is from, as far as its words tell.
    fn rune_of(&self, id: RowId) -> Option<&str> { self.extras.rune_names.get(&id)?.first().map(String::as_str) }
    /// Beside the sockets: an arrow that folds what the runes in them give, for every item from then on, and each rune.
    fn runes_fold(&self, lines: &[RowId], w: &Window, cx: &mut Context<Self>) -> Tag {
        let open = self.kit.folds.is_open(RUNES);
        let mut runes: Vec<(&str, &str, Vec<RowId>)> = vec![];
        let mut unknown = 0;
        for id in lines {
            match self.rune_of(*id).zip(self.extras.rune_art.get(id)) { Some((name, art)) => match runes.iter_mut().find(|r| r.0 == name) { Some(r) => r.2.push(*id), None => runes.push((name, art, vec![*id])) }, None => unknown += 1 }
        }
        // A line no rune is known for has no picture to stand for it.
        let words = if unknown == 0 || !self.extras.runes_read { String::new() } else if runes.is_empty() { "Socketed Runes".into() } else { format!("+{unknown}") };
        let said = if words.is_empty() { 0. } else { num_width(&words, 11., w) + 4. };
        let wide = FOLD_ARROW + said + runes.len() as f32 * (RUNE + 4.);
        let arrow = div().marked("runes-fold").folds(open).h(px(LINE)).w(px(FOLD_ARROW + said)).flex().items_center().num(XS).semibold().text_color(LABEL_INK).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).whitespace_nowrap()
            .child(div().w(px(FOLD_ARROW)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.)))).child(words)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.kit.folds.toggle(RUNES); this.tooltip.runes_out.clear(); cx.notify() }));
        let runes = runes.into_iter().enumerate().map(|(i, (name, art, rows))| {
            let on = rows.iter().all(|id| self.asks_for(*id));
            let rune = div().marked(("rune-seen", i)).size(px(RUNE)).flex_none().rounded(px(2.)).border_1().border_color(if on { LABEL_INK } else { ca(0, 0.) }).when(on, |d| d.bg(ca(0xffffff, 0.11))).hover(|s| s.bg(ca(0xd4a64a, 0.2))).cursor_pointer().child(item_picture(art, RUNE - 2.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, e: &gpui::ClickEvent, w, cx| {
                    cx.stop_propagation();
                    // With Alt a click only keeps its tooltip.
                    if !(e.modifiers().alt && w.tooltip_kept()) { this.click_rune(&rows, cx) }
                }));
            self.names_item(rune, name)
        }).collect::<Vec<_>>();
        (wide, div().flex().items_center().gap(px(4.)).child(arrow).children(runes).into_any_element())
    }
    fn asks_for(&self, id: RowId) -> bool { self.row(id).is_some_and(|f| !f.disabled && !f.not) }
    /// A click on a rune: all its lines are searched, beside those of the others, or no longer. While they are folded, its
    /// lines come and go with that.
    fn click_rune(&mut self, lines: &[RowId], cx: &mut Context<Self>) {
        let off = lines.iter().all(|id| self.asks_for(*id));
        let turned: Vec<RowId> = lines.iter().copied().filter(|id| off || !self.asks_for(*id)).collect();
        self.edit(cx, |p| for id in turned {
            if p.row(id).is_some_and(|f| f.not) { p.run_from_menu(id, woke_price::actions::Action::Exclude) }
            if let Some(f) = p.row_mut(id) { f.disabled = off }
        });
        if off { self.tooltip.runes_out.retain(|id| !lines.contains(id)) }
    }
    /// The quality has a line though the item says none, to ask for some.
    pub(crate) fn adds_quality(&self) -> bool {
        self.num(Num::Quality).is_some() && !self.item.raw_text.contains("\nQuality") && self.gem_tip().is_none() && self.map_tip().is_none() && self.tablet_tip().is_none()
    }
    /// A timeless jewel: its own line, then each other leader it could have been, all asked for as one of them.
    fn leader_lines(&mut self, l: &TipLine, g: &FilterGroup, part: Part, alt: bool, window: &Window, cx: &mut Context<Self>) -> Vec<TipRow> {
        let own = g.stats.iter().position(|f| f.tag != FilterTag::Type(woke_core::parser::modifiers::ModifierType::Pseudo)).unwrap_or(0);
        let said = |f: &StatFilter| text::row_text(f).split_whitespace().map(String::from).collect::<Vec<_>>();
        let mine = said(&g.stats[own]);
        let mut out = vec![];
        for (i, f) in g.stats.iter().enumerate() {
            if self.tooltip.gone.contains(&f.id) { continue }
            let mut row = self.tip_row(l, Some(f), part, alt, window, cx);
            row.on &= !g.meta.disabled;
            if i != own {
                let name: Vec<String> = said(f).into_iter().zip(&mine).filter(|(a, b)| a != *b).map(|(a, _)| a).collect();
                row.words = vec![span("or ", LINE_FACE, LABEL_INK), span(name.join(" "), LINE_FACE, RAISED)];
            }
            if i == own { out.insert(0, row) } else { out.push(row) }
        }
        out
    }
    /// From a list or a search box: no copy says its quality, sockets or level, so each has a line to click.
    pub(crate) fn known_by_name(&self) -> bool { self.item.raw_text == VIRTUAL && self.gem_tip().is_none() && self.map_tip().is_none() && self.tablet_tip().is_none() }
    fn named_line(&mut self, n: Num, label: &str) -> Option<TipRow> {
        let f = self.num(n)?;
        Some(self.number_line(LineId::Head(n), vec![span(label, LINE_FACE, LABEL_INK)], !f.disabled, [Some(f.value), f.max]))
    }
    fn named_rows(&mut self, cx: &mut Context<Self>) -> Vec<TipRow> {
        self.sockets_line(cx).into_iter().chain(self.named_line(Num::Links, "Links")).chain(self.named_line(Num::ItemLevel, "Item Level")).collect()
    }
    /// The levels and sockets that are searched, each on a line of its own under Corrupted.
    fn picked_facts(&mut self) -> Vec<TipRow> {
        let (mut out, named) = (vec![], self.known_by_name());
        for (n, label) in [(Num::RequiredLevel, "Required Level: "), (Num::ItemLevel, "Item Level: "), (Num::Links, "Links: ")] {
            if named && n != Num::RequiredLevel { continue }
            // The links are always there to click, as the game shows them on the item.
            let Some(f) = self.num(n).filter(|f| !f.disabled || n == Num::Links) else { continue };
            let own = match n { Num::RequiredLevel => self.required_level(), Num::ItemLevel => self.item.item_level.map(f64::from), _ => self.own_links() }.unwrap_or(f.value);
            // The level needed is asked as at most.
            let nums = if n == Num::RequiredLevel { [None, Some(f.value)] } else { [Some(f.value), f.max] };
            out.push(self.number_line(LineId::Head(n), vec![span(label, LINE_FACE, LABEL_INK), span(show_number(own), LINE_FACE, VALUE)], !f.disabled, nums));
        }
        out
    }
    /// How many sockets of the copy are linked: "R-G-B B" is 3.
    fn own_links(&self) -> Option<f64> {
        let line = self.item.raw_text.lines().find_map(|l| l.trim().strip_prefix("Sockets: "))?;
        line.split(' ').map(|g| g.split('-').filter(|s| !s.is_empty()).count()).max().map(|n| n as f64)
    }
    fn required_level(&self) -> Option<f64> { self.preset().filters.required_level.map(|f| f.value) }

    // ---- the Corrupted line ----

    fn corrupted_line(&self, alt: bool, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // One light for both words: an item is one or the other.
        let spots: [Spot; 2] = Default::default();
        let lit = if self.is_sanctified() { Some(1) } else { self.preset().filters.corrupted.filter(|k| k.search != CorruptedSearch::Any).map(|_| 0) };
        let light = self.tooltip.motion.light("corrupted-light", lit.map(|n| spots[n].clone()), false, framed);
        let word = self.corrupted_word(&spots[0], cx);
        let many = self.many_word(cx);
        let sanctified = self.sanctified_word(&spots[1], alt, cx);
        let (mut left, right) = if alt { self.line_ends(window, cx) } else { (vec![], vec![]) };
        if let Some(v) = self.verdict_word(cx) { left.insert(0, v) }
        let tablet = self.tablet_tip().is_some();
        if let Some(n) = self.tablet_count(cx) { left.insert(0, n) }
        // A tablet's is always there: the count comes and goes on it.
        if !tablet && word.is_none() && many.is_none() && sanctified.is_none() && left.is_empty() && right.is_empty() { return None }
        let size = if sanctified.is_some() { 11.5 } else { 12.5 };
        // The words stand in the middle, unless an end needs more room than that leaves it.
        let end = || div().flex_1().h(px(24.)).flex().items_center().gap(px(5.)).label(px(size)).text_color(LABEL_INK).whitespace_nowrap();
        Some(div().marked("corrupted-line").relative().h(px(24.)).flex().justify_center().items_center().label(px(15.)).line_height(px(22.)).child(light)
            .child(end().pl(px(10.)).children(left)).children(word).children(many).children(sanctified).child(end().pr(px(10.)).justify_end().children(right)).into_any_element())
    }
    /// Notes the word the mouse is on, so a click that switches it off doesn't take it away from under it.
    fn hold(&mut self, id: &'static str, on: bool, cx: &mut Context<Self>) {
        let held = &mut self.tooltip.held;
        if on { *held = Some(id) } else if *held == Some(id) { *held = None } else { return }
        cx.notify();
    }
    /// "Unidentified" and "Fractured" where they are searched, else with Alt; "Shaper Item" always.
    fn state_line(&self, alt: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = &self.preset().filters;
        let mut out = vec![];
        let unid = alt || self.tooltip.held == Some("unidentified");
        if let Some(s) = f.unidentified.filter(|s| !s.hidden && (unid || !s.disabled)) {
            out.push(word("unidentified", !s.disabled).text_color(if s.disabled { c(0x9a4038).into() } else { lit(MOD_CORRUPTED, true) }).child("Unidentified").tooltip(tip(if s.disabled { "Unidentified items only" } else { "Only unidentified items\n[[Click]] for any" }))
                .on_hover(cx.listener(|this, on: &bool, _, cx| this.hold("unidentified", *on, cx)))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(s) = &mut this.preset_mut().filters.unidentified { s.disabled = !s.disabled }
                    this.changed(cx);
                    this.unid_clicked(cx);
                })).into_any_element());
        }
        if unid && self.can_be_unidentified() {
            out.push(word("unidentified", false).text_color(c(0x7a6a4c)).child("Unidentified").tooltip(tip("Search for this unique unidentified, without its mods"))
                .on_hover(cx.listener(|this, on: &bool, _, cx| this.hold("unidentified", *on, cx)))
                .on_click(cx.listener(|this, _, _, cx| this.as_it_drops(cx))).into_any_element());
        }
        for (i, inf) in f.influences.iter().enumerate() {
            let name = format!("{:?}", inf.value);
            out.push(word(["influence-0", "influence-1"][i.min(1)], !inf.disabled).gap(px(4.)).text_color(if inf.disabled { LABEL_INK } else { VALUE }).child(picture(&format!("influence-{name}.png"), 18.)).child(format!("{name} Item"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let inf = &mut this.preset_mut().filters.influences[i];
                    inf.disabled = !inf.disabled;
                    this.changed(cx);
                })).into_any_element());
        }
        out.extend(self.fractured_word(alt, cx));
        (!out.is_empty()).then(|| div().marked("state-line").h(px(24.)).flex().justify_center().items_center().gap(px(10.)).label(px(15.)).line_height(px(22.)).whitespace_nowrap().children(out).into_any_element())
    }
    /// What the item needs at the left; its item level and sockets at the right.
    fn line_ends(&self, _w: &Window, cx: &mut Context<Self>) -> (Vec<AnyElement>, Vec<AnyElement>) {
        // One that can be searched is a word to click.
        let fact = |n: Option<Num>, label: String, value: String, cx: &mut Context<Self>| {
            let on = n.and_then(|n| self.num(n)).map(|f| !f.disabled);
            let words = div().flex().gap(px(4.)).child(label).child(div().text_color(FG).child(value));
            match n.zip(on) {
                Some((n, on)) => word(match n { Num::ItemLevel => "fact-ilvl", Num::RequiredLevel => "fact-level", Num::Links => "fact-links", _ => "fact-sockets" }, on).px(px(3.)).child(words).tooltip(tip(match n {
                    Num::ItemLevel => "Search this item level or higher", Num::RequiredLevel => "Search items that need this level or lower", Num::Links => "Search these links or more", _ => "Search these sockets or more" }))
                    .on_click(cx.listener(move |this, _, _, cx| this.switch_num(n, cx))).into_any_element(),
                None => words.into_any_element(),
            }
        };
        let mut left = vec![];
        for (label, value) in look::tooltip::needs(&self.item.raw_text) {
            let level = label == "Level";
            left.push(fact(level.then_some(Num::RequiredLevel), if level { "Lvl".into() } else { label }, value, cx));
        }
        let mut right = vec![];
        if let Some(l) = self.item.item_level.filter(|_| !self.known_by_name()) { right.push(fact(Some(Num::ItemLevel), "iLvl".into(), show_number(l), cx)) }
        if self.gem_tip().is_none() && let Some(line) = self.item.raw_text.lines().find_map(|l| l.trim().strip_prefix("Sockets: ")) {
            let groups: Vec<Vec<char>> = line.to_lowercase().split(' ').map(|g| g.chars().filter(|c| "rgbwas".contains(*c)).collect()).filter(|g: &Vec<char>| !g.is_empty()).collect();
            if !self.data.is_poe2() {
                let art = div().flex().items_center().gap(px(2.)).children(groups.iter().map(|g| super::item_tip::small_sockets(g)));
                let on = self.num(Num::Links).map(|f| !f.disabled);
                right.push(match on { Some(on) => word("fact-links", on).px(px(3.)).child(art).tooltip(tip("Search these links or more")).on_click(cx.listener(|this, _, _, cx| this.switch_num(Num::Links, cx))).into_any_element(), None => art.into_any_element() });
            }
        }
        (left, right)
    }
    /// With Alt on gear that can be fractured, and always once it asks for one or the other, unless a chip on a line says so already.
    fn fractured_word(&self, alt: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let alone = match self.preset().filters.fractured { Some(true) => true, Some(false) => !self.tip_rows().iter().any(|id| self.facts.of(*id).fractured.is_some()), None => false };
        if !can_be_fractured(&self.item) || !(alt || alone || self.tooltip.held == Some("fractured")) { return None }
        let now = self.facts.fracture.unwrap_or(Fracture::Any);
        let (words, ink) = match now { Fracture::Not => ("Not Fractured", LABEL_INK), Fracture::Only => ("Fractured", MOD_FRACTURED), Fracture::Any => ("Fractured or Not", c(0x7a6a4c)) };
        // As wide with each of its words, so nothing beside it moves.
        Some(word("fractured", now != Fracture::Any).w(px(128.)).justify_center().text_color(lit(ink, now != Fracture::Any)).children(places::word(|| words)).child(words)
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hold("fractured", *on, cx)))
            .on_click(cx.listener(|this, _, _, cx| this.edit(cx, |p| p.turn_whole_fracture()))).into_any_element())
    }
    /// Beside Corrupted on PoE 2 gear: lit when only sanctified items are searched, else there with Alt.
    fn sanctified_word(&self, at: &Spot, alt: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = &self.preset().filters;
        if !(alt || self.is_sanctified() || matches!(self.tooltip.held, Some("sanctified" | "corrupted"))) { return None }
        if f.sanctified.is_none() && (!self.data.is_poe2() || f.corrupted.is_none() || self.gem_tip().is_some() || self.map_tip().is_some() || self.tablet_tip().is_some()) { return None }
        let on = self.is_sanctified();
        let ink = if on { SANCTIFIED } else { c(0x7a6a4c) };
        Some(word("sanctified", false).child(spotted(at)).ml(px(10.)).text_color(lit(ink, on)).child("Sanctified").tooltip(tip(if on { "Only sanctified items\n[[Click]] for any" } else { "Sanctified items only" }))
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hold("sanctified", *on, cx)))
            .on_click(cx.listener(|this, _, _, cx| {
                let on = !this.is_sanctified();
                this.set_sanctified(on);
                this.changed(cx);
            })).into_any_element())
    }
    /// Only sanctified items are searched.
    pub(crate) fn is_sanctified(&self) -> bool { self.preset().filters.sanctified.is_some_and(|s| !s.disabled) }
    /// What is sanctified isn't corrupted, so with one the other goes.
    pub(crate) fn set_sanctified(&mut self, on: bool) {
        let own = self.item.is_sanctified;
        let f = &mut self.preset_mut().filters;
        // On an item that isn't, off is no filter at all.
        f.sanctified = match f.sanctified { Some(s) if on || own => Some(Switch { disabled: !on, ..s }), None if on => Some(Switch::default()), _ => None };
        if on && let Some(k) = &mut f.corrupted { k.search = CorruptedSearch::NotCorrupted }
    }
    /// A click on Corrupted: the next of the three. From Sanctified it only goes back to it.
    pub(crate) fn step_corrupted(&mut self) {
        if self.is_sanctified() { return self.set_sanctified(false) }
        if let Some(k) = &mut self.preset_mut().filters.corrupted {
            k.search = match k.search { CorruptedSearch::Any => CorruptedSearch::Corrupted, CorruptedSearch::Corrupted => CorruptedSearch::NotCorrupted, CorruptedSearch::NotCorrupted => CorruptedSearch::Any };
        }
    }
    fn corrupted_word(&self, at: &Spot, cx: &mut Context<Self>) -> Option<AnyElement> {
        let k = self.preset().filters.corrupted?;
        let own = if k.twice { "Twice Corrupted" } else { "Corrupted" };
        let gem = self.gem_tip().is_some();
        let (words, ink) = match k.search {
            CorruptedSearch::NotCorrupted => ("Not Corrupted", if self.is_sanctified() { c(0x7a6a4c) } else { LABEL_INK }),
            // Of a gem the two are two searches.
            CorruptedSearch::Corrupted if gem => (if self.preset().filters.gem_vaal.twice { "Twice Corrupted" } else { "Corrupted" }, MOD_CORRUPTED),
            CorruptedSearch::Corrupted => (own, MOD_CORRUPTED),
            CorruptedSearch::Any if self.item.is_corrupted => (own, MOD_CORRUPTED),
            CorruptedSearch::Any => ("Corrupted or Not", c(0x7a6a4c)),
        };
        Some(word("corrupted", false).child(spotted(at)).text_color(lit(ink, k.search != CorruptedSearch::Any && !self.is_sanctified())).children(places::word(|| words)).child(words)
                // From Sanctified a click here takes its light: that one stays until the mouse is off.
                .on_hover(cx.listener(|this, on: &bool, _, cx| if !*on || this.is_sanctified() { this.hold("corrupted", *on, cx) }))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(g) = this.gem_tip() { g.next_word(this.preset_mut()); return this.changed(cx) }
                    this.step_corrupted();
                    // Only corrupting gives a map eight.
                    if this.preset().filters.corrupted.is_some_and(|k| k.search == CorruptedSearch::NotCorrupted) && this.map_tip().is_some_and(|t| t.many == Some(true)) { return this.toggle_many(cx) }
                    this.changed(cx);
                })).into_any_element())
    }
}
/// The skill's own picture at the left of its line, as the runes have theirs.
fn skill_picture(l: &TipLine, part: Part, size: f32) -> Option<Tag> {
    let Words::Line(t) = &l.words else { return None };
    let icon = (part == Part::Skills).then(|| super::item_tip::gem::skill_icon(look::tooltip::skill_name(t))).flatten()?;
    Some((size, div().debug_selector(|| "tip-skill".into()).size(px(size)).flex_none().child(picture(&icon, size)).into_any_element()))
}
fn small_line(id: &'static str) -> gpui::Stateful<gpui::Div> {
    div().marked(id).h(px(20.)).flex().justify_center().items_center().gap(px(5.)).label(px(11.5)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(GOLD_HI))
}
fn step_ink(s: Step) -> Rgba { match s { Step::Any => DPS, Step::Normal => NORMAL, Step::Magic => MAGIC, Step::Rare => RARE } }

enum Drawn { Line(Box<TipRow>), Group(Box<GroupBox>), Whole(AnyElement) }
