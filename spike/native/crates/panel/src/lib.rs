//! The price check window's content: what the item is, its numbers and mods to
//! search by, and the listings. Holds the open check and changes it in place.
mod header;
mod list;
mod listings;
mod numbers;
mod row;
mod slider;
mod window;

use gpui::{Bounds, Context, Entity, EventEmitter, Pixels, Point, ScrollHandle, Subscription, Window, prelude::*};
use numbers::{Num, NumberBox};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_core::{GameData, ParsedItem};
use woke_price::look::order::{Layout, Shown, layout};
use woke_price::look::slider::End;
use woke_price::*;
use woke_ui::art::Set;
use woke_ui::text_input::{Field, FieldEvent};

pub use listings::Market;
pub use window::WIDTH;

pub enum PanelEvent {
    Close,
}

/// What the mouse is doing while a button is held.
enum Drag {
    /// Sideways over a number: a step each 8 px.
    Number { target: NumberBox, from: Point<Pixels>, start: f64, steps: i32, moved: bool },
    /// An end of a roll bar.
    Slide { row: RowId, end: End, track: Bounds<Pixels> },
    /// Down the rows, ticking or unticking each.
    Paint { first: RowId, on: bool, moved: bool },
}

pub struct Panel {
    data: Arc<GameData>,
    item: Arc<ParsedItem>,
    presets: Presets,
    title: String,
    shown: Shown,
    layout: Layout,
    list_open: bool,
    /// The rows "All" unticked, for its next click.
    unticked: Vec<RowId>,
    /// Which level the one level chip shows, with both to pick from.
    level: Num,
    /// How far each number of the header goes.
    ceilings: HashMap<Num, f64>,
    boxes: HashMap<NumberBox, (Entity<Field>, Subscription)>,
    drag: Option<Drag>,
    scroll: ScrollHandle,
    market: Option<Market>,
    listings: Option<listings::Listings>,
}

impl EventEmitter<PanelEvent> for Panel {}

impl Panel {
    pub fn new(data: Arc<GameData>, check: Check, title: String, _: &mut Context<Self>) -> Panel {
        let mut panel = Panel {
            data, item: check.item, presets: check.presets, title, shown: Shown::default(), layout: Layout::default(),
            list_open: true, unticked: Vec::new(), level: Num::ItemLevel, ceilings: HashMap::new(), boxes: HashMap::new(),
            drag: None, scroll: ScrollHandle::new(), market: None, listings: None,
        };
        panel.ceilings = panel.start_ceilings();
        panel.lay_out();
        panel
    }

    fn set(&self) -> Set {
        if self.data.is_poe2() { Set::Poe2 } else { Set::Poe1 }
    }
    fn at(&self) -> usize {
        self.presets.presets.iter().position(|p| p.id == self.presets.active).unwrap_or(0)
    }
    pub fn preset(&self) -> &FilterPreset {
        &self.presets.presets[self.at()]
    }
    fn preset_mut(&mut self) -> &mut FilterPreset {
        let at = self.at();
        &mut self.presets.presets[at]
    }
    fn stats(&self) -> &[FilterOrGroup] {
        &self.preset().stats
    }

    /// Rows and a group's own rows alike.
    fn row(&self, id: RowId) -> Option<&StatFilter> {
        self.stats().iter().find_map(|s| match s {
            _ if s.head().id == id => Some(s.head()),
            FilterOrGroup::Group(g) => g.stats.iter().find(|r| r.id == id),
            _ => None,
        })
    }
    fn row_mut(&mut self, id: RowId) -> Option<&mut StatFilter> {
        self.preset_mut().stats.iter_mut().find_map(|s| {
            if s.head().id == id { return Some(s.head_mut()) }
            match s { FilterOrGroup::Group(g) => g.stats.iter_mut().find(|r| r.id == id), _ => None }
        })
    }

    fn lay_out(&mut self) {
        self.layout = layout(&self.data, &self.item, self.stats(), &self.shown);
    }
    /// After any change to the check.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.lay_out();
        cx.notify();
    }

    fn tick(&mut self, id: RowId, on: bool, cx: &mut Context<Self>) {
        if let Some(r) = self.row_mut(id) { r.disabled = !on }
        self.changed(cx);
    }
    fn toggle(&mut self, id: RowId, cx: &mut Context<Self>) {
        let on = self.row(id).is_some_and(|r| r.disabled);
        self.tick(id, on, cx);
    }
    /// Ticks this row alone.
    fn only(&mut self, id: RowId, cx: &mut Context<Self>) {
        for s in &mut self.preset_mut().stats {
            let head = s.head_mut();
            head.disabled = head.id != id;
        }
        self.changed(cx);
    }
    /// A tile of the header: its row opens under the tiles, after those picked before it.
    fn pick_tile(&mut self, id: RowId, cx: &mut Context<Self>) {
        self.shown.picked.retain(|p| *p != id);
        let Some(row) = self.row_mut(id) else { return };
        row.disabled = !row.disabled;
        if !row.disabled {
            woke_price::look::tiles::pick_fixed(row);
            self.shown.picked.push(id);
        }
        self.changed(cx);
    }

    /// Rows the "All" box counts: not the ones kept out of the way.
    fn countable(&self) -> impl Iterator<Item = &StatFilter> {
        self.stats().iter().map(FilterOrGroup::head).filter(|r| !woke_price::look::order::is_socket_box(r))
    }
    fn toggle_all(&mut self, cx: &mut Context<Self>) {
        let on: Vec<RowId> = self.countable().filter(|r| !r.disabled).map(|r| r.id).collect();
        let back: HashSet<RowId> = if !on.is_empty() {
            self.unticked = on;
            HashSet::new()
        } else if !self.unticked.is_empty() {
            std::mem::take(&mut self.unticked).into_iter().collect()
        } else {
            self.countable().filter(|r| r.hidden.is_none()).map(|r| r.id).collect()
        };
        for s in &mut self.preset_mut().stats {
            let head = s.head_mut();
            if !woke_price::look::order::is_socket_box(head) { head.disabled = !back.contains(&head.id) }
        }
        self.changed(cx);
    }

    /// The box for a number, made on first use and kept in step with the check.
    fn number_box(&mut self, id: NumberBox, placeholder: &'static str, window: &mut Window, cx: &mut Context<Self>) -> Entity<Field> {
        let value = self.number(id);
        if let Some((field, _)) = self.boxes.get(&id) {
            let field = field.clone();
            field.update(cx, |f, cx| if !f.is_focused(window) || f.value() != value { f.set_value(value, cx) });
            return field;
        }
        let field = cx.new(|cx| {
            let mut f = Field::number(placeholder, window, cx);
            f.set_value(value, cx);
            f
        });
        let events = cx.subscribe(&field, move |this: &mut Panel, field, e: &FieldEvent, cx| match e {
            FieldEvent::Changed => {
                let v = field.read(cx).value();
                this.set_number(id, v, cx);
            }
            FieldEvent::Submit => this.search(false, false, cx),
            FieldEvent::Focus => {}
            FieldEvent::Blur => this.left_box(id, cx),
        });
        self.boxes.insert(id, (field.clone(), events));
        field
    }
}
