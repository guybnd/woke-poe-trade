//! PoE 1's strip on a chart, contract, blueprint or invitation: the verdict and
//! juice, its numbers as tiles, and its mods with Any, Has and Not. A map's box
//! is map_board.rs. Nothing here searches.
use woke_ui::parts::moves::Folds as _;
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::{BOSS_RUNS, Panel, tool_on};
use super::maps::*;
use gpui::{AnyElement, ClickEvent, Context, FontWeight, ScrollDelta, ScrollEvent, Window, div, prelude::*, px};
use std::time::Duration;
use woke_price::actions::number;
use woke_price::maps::check::Verdict;
use woke_price::maps::settings::Rating;
use woke_price::maps::strip::{self, KindFacts, ModRow, Tile};
use woke_price::maps::State;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

const HELP: &str = "Tunes this price check's search. Nothing is searched until you press **Search**.\n- **Has** finds maps with the mod, **Not** finds maps without it, **Any** ignores it.\n- A **number tile** searches at least its value. Type, drag or [[Scroll]] to change it.\n- The badge and dots are your **Map mods** ratings.";
pub(crate) const PLAIN_MAP: &str = "maps/normal.png";


fn state_title(s: State) -> &'static str {
    match s { State::Any => "Trade search ignores this mod", State::Has => "Trade search finds maps with this mod", State::Not => "Trade search finds maps without this mod" }
}
pub(crate) fn verdict_colour(v: Option<Verdict>) -> Option<gpui::Rgba> {
    v.map(|v| match v { Verdict::Skip => DOWN, Verdict::Careful => WARN, Verdict::Run => UP })
}

impl Panel {
    /// Every strip of the open check, in today's order.
    pub(crate) fn map_strips(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let worth = self.nightmare_strip(cx);
        let parts: Vec<AnyElement> = if self.maps.board.is_some() {
            // As the tooltip the item's own lines are the box.
            if self.as_tooltip() { worth.into_iter().collect() } else { vec![self.map_board(worth, window, cx)] }
        } else if self.maps.facts.is_some() {
            vec![self.map_strip(worth, window, cx)]
        } else {
            let board = if self.as_tooltip() { None } else { self.tablet_board(window, cx) };
            [board, self.poe2_strip(cx), self.valdo_strip(window, cx), worth].into_iter().flatten().collect()
        };
        if parts.is_empty() { return self.map_menu(cx) }
        Some(div().flex().flex_col().gap(px(8.)).pt(px(8.)).children(parts).children(self.map_menu(cx)).into_any_element())
    }

    /// With a Nightmare Map's worth open, the mods start folded: one of the two at a time.
    pub(crate) fn mods_open(&self) -> bool {
        if self.is_nightmare() && tool_on(BOSS_RUNS) { !self.kit.maps.is_open(NIGHTMARE, true) } else { !self.maps.shut }
    }
    pub(crate) fn open_mods(&mut self, open: bool, cx: &mut Context<Self>) {
        self.maps.shut = !open;
        if self.is_nightmare() && tool_on(BOSS_RUNS) { self.kit.maps.fold(NIGHTMARE, !open) }
        cx.notify();
    }

    fn map_strip(&mut self, worth: Option<AnyElement>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.maps.facts.clone() else { return div().into_any_element() };
        let open = self.mods_open();
        let tone = verdict_colour(f.tone);
        let head = div().placed("map-head").flex().items_center().gap(px(8.)).cursor_pointer()
            .child(div().flex_none().label(SM).text_color(GOLD).child("Trade search")).child(div().flex_1())
            .when(!f.headline.is_empty(), |d| d.child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).when_some(tone, |d, t| d.text_color(t)).child(f.headline)))
            .child(div().flex_none().px(px(6.)).py(px(1.)).rounded(px(2.)).text_size(XS).line_height(px(15.)).semibold().map(|d| match tone { Some(t) => d.bg(t).text_color(ON_ACCENT), None => d.bg(HIGH).text_color(DIM) }).child(f.badge))
            .when_some(f.juice, |d, j| d.child(div().text_size(XS).text_color(DIM).child("Juice")).child(div().num(MD).semibold().text_color(ACCENT).child(woke_price::maps::num(j))))
            .child(help("map-help", HELP)).child(chevron(open)).folds(open)
            .on_click(cx.listener(move |this, _, _, cx| this.open_mods(!open, cx)));
        let both = !f.summary.is_empty() && !f.picked.is_empty();
        let mut zone = zone().when(f.tone == Some(Verdict::Skip), |d| d.border_color(faint(DOWN, 0.55))).when(f.tone == Some(Verdict::Careful), |d| d.border_color(faint(WARN, 0.45)))
            .child(head)
            .when(!f.summary.is_empty() || !f.picked.is_empty(), |d| d.child(div().flex().flex_wrap().text_size(XS).text_color(DIM)
                .child(format!("{}{}", f.summary, if both { " \u{b7} " } else { "" }))
                .when(!f.picked.is_empty(), |d| d.child("Search:\u{a0}").child(div().text_color(FG).child(f.picked.clone())))));
        if f.has_filters { zone = zone.child(self.plain_row(&f, cx)) }
        if !f.tiles.is_empty() { zone = zone.child(self.map_tiles(&f, window, cx)) }
        if open {
            let profile = self.kit.maps.set().profile().name.clone();
            let mut list = div().flex().flex_col().gap(px(2.)).pt(px(4.)).border_t_1().border_color(LINE);
            for (i, r) in f.rows.iter().enumerate() { list = list.child(self.map_mod(i, r, &profile, cx)) }
            // Any other mod goes in from here: the list below keeps only what the strip doesn't hold.
            zone = zone.child(list.child(self.add_part(window, cx)));
        } else {
            zone = zone.child(div().placed("unfold").mt(px(4.)).py(px(3.)).flex().items_center().justify_center().gap(px(6.)).text_size(SM).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(2.)).cursor_pointer()
                .hover(|s| s.bg(CHIP_GROUND)).child(icon('\u{f078}', XS).text_color(ACCENT)).child("Show the map mods")
                .when(!f.rows.is_empty(), |d| d.child(div().text_color(DIM).child(f.rows.len().to_string())))
                .on_click(cx.listener(|this, _, _, cx| this.open_mods(true, cx))));
        }
        div().flex().flex_col().gap(px(6.)).child(zone).children(worth).into_any_element()
    }

    // ---- farming ----

    /// `of`: the saved button to rename; none for a new one.
    pub(crate) fn start_naming(&mut self, of: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let set = self.kit.maps.set().farms(self.data.is_poe2()).clone();
        let name = of.as_ref().and_then(|id| set.farm_templates.iter().find(|t| t.id == *id)).map_or_else(|| set.next_template_name(), |t| t.name.clone());
        let field = cx.new(|cx| { let mut f = Field::new("", window, cx); f.set(name, cx); f });
        let events = cx.subscribe(&field, |this: &mut Panel, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) { this.save_template(cx) });
        window.focus(&gpui::Focusable::focus_handle(&field, cx), cx);
        field.update(cx, |f, cx| f.select_all_text(cx));
        self.maps.naming = Some(Naming { field, _events: events, of });
        cx.notify();
    }
    fn save_template(&mut self, cx: &mut Context<Self>) {
        let Some(Naming { field, of, .. }) = self.maps.naming.take() else { return };
        let name: String = field.read(cx).text().trim().chars().take(24).collect();
        let (kit, poe2) = (self.kit.clone(), self.data.is_poe2());
        if let Some(id) = of {
            if !name.is_empty() { kit.maps.change(|set| if let Some(t) = set.farms_mut(poe2).farm_templates.iter_mut().find(|t| t.id == id) { t.name = name }) }
            return self.changed(cx);
        }
        let name = if name.is_empty() { kit.maps.set().farms(poe2).next_template_name() } else { name };
        let ms = woke_base::time::now_ms() as u64;
        self.save_farm(&name, ms);
        self.changed(cx);
    }
    pub(crate) fn drop_template(&mut self, id: &str, cx: &mut Context<Self>) {
        self.maps.deleted = self.kit.maps.change(|set| set.farms_mut(self.data.is_poe2()).delete_template(id));
        self.maps.deletes += 1;
        let mine = self.maps.deletes;
        self.maps.picked_since = false;
        self.changed(cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(8)).await;
            let _ = this.update(cx, |this, cx| if this.maps.deletes == mine { this.maps.deleted = None; cx.notify() });
        }).detach();
    }
    pub(crate) fn undo_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.maps.deleted.as_ref()?;
        Some(div().flex().gap(px(8.)).text_size(XS).text_color(DIM).child(format!("{} deleted", d.template.name))
            .child(div().placed("undo-template").text_color(ACCENT).cursor_pointer().child("Undo").on_click(cx.listener(|this, _, _, cx| {
                let since = this.maps.picked_since;
                if let Some(d) = this.maps.deleted.take() { this.kit.maps.change(|set| set.farms_mut(this.data.is_poe2()).put_back(d, since)) }
                this.changed(cx);
            }))).into_any_element())
    }

    // ---- kind ----

    pub(crate) fn kind_icons(&self, k: &KindFacts, key: &str) -> Vec<AnyElement> {
        let mut out = vec![];
        let influence = |n: &str| picture(&format!("influence-{n}.png"), 16.);
        if key.starts_with("elder") { out.push(influence("Elder")) }
        else if key.starts_with("shaper") { out.push(influence("Shaper")) }
        // A map with no Citadel picks any conqueror: a plain citadel, not one conqueror's art.
        else if key.starts_with("citadel") {
            out.push(match k.citadel {
                Some(n) => influence(match n { 1 => "Crusader", 2 => "Redeemer", 3 => "Hunter", _ => "Warlord" }),
                None => icon('\u{f447}', px(13.)).into_any_element(),
            })
        } else if key == "normal" || key == "any" { out.push(picture(PLAIN_MAP, 16.)) }
        if key.ends_with("Originator") || key == "any-originator" { out.push(self.orb("Originator's Exalted Orb", 16.)) }
        out
    }
    fn plain_row(&self, f: &strip::Facts, cx: &mut Context<Self>) -> AnyElement {
        div().flex().justify_end().child(tool("base-map", f.base_only).tooltip(tip(f.base_title)).child(picture(PLAIN_MAP, 16.)).child("Plain map")
            .on_click(cx.listener(|this, _, _, cx| this.strip_step(cx, |s, at| s.toggle_base(at))))).into_any_element()
    }
    fn pick_kind(&mut self, key: &str, cx: &mut Context<Self>) {
        self.maps.kinds_open = false;
        self.strip_step(cx, |s, at| s.pick_kind(at, key));
    }
    pub(crate) fn kind_menu(&self, k: &KindFacts, cx: &mut Context<Self>) -> AnyElement {
        div().placed("kinds").flex().flex_wrap().border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(RAISED)
            .shuts_beside(cx, |this, _| { let open = this.maps.kinds_open; this.maps.shut_lists(); open })
            .child(div().w_full().px(px(8.)).py(px(2.)).label(XS).text_color(DIM).border_b_1().border_color(LINE).child("Search maps that are"))
            .children(k.choices.iter().enumerate().map(|(i, c)| {
                let key = c.key.clone();
                let on = k.current.as_ref() == Some(&c.key);
                div().placed(("kind-option", i)).flex().items_center().gap(px(4.)).px(px(8.)).py(px(2.)).text_size(SM).cursor_pointer().hover(|s| s.bg(CHIP_GROUND))
                    .map(|d| if c.is_wide() { d.w_full().border_t_1().border_color(LINE) } else { d.w(gpui::relative(0.5)) }).when(on, |d| d.bg(ACCENT_SOFT).text_color(ACCENT))
                    .children(self.kind_icons(k, &c.key)).child(div().min_w_0().child(format!("{}{}", c.label, if c.key == k.own { " (this map)" } else { "" })))
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_kind(&key, cx)))
            })).into_any_element()
    }

    // ---- numbers ----

    /// Each number's own picture: a game item, some in gold. The same wherever it stands.
    pub(crate) fn prop_icon(&self, label: &str, size: f32) -> AnyElement {
        picture(match label {
            "Rarity" if self.data.is_poe2() => "maps/num-rarity2.png",
            "Drops" => "maps/num-drops.png", "Quant" => "maps/num-quant.png", "Rarity" => "maps/num-rarity.png", "Pack" => "maps/num-pack.png",
            "Currency" => "maps/num-currency.png", "Threads" => "maps/num-threads.png", "Maps" => "maps/num-maps.png", "Waystones" => "maps/num-waystones.png",
            "Mon. rarity" => "maps/num-monsters.png", "Effect" => "maps/sign-effect.png", "Revives" => "maps/num-revives.png", _ => "maps/num-cards.png",
        }, size)
    }
    fn map_tiles(&mut self, f: &strip::Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let n = f.tiles.len().max(1) as f32;
        let narrow = (self.frame.inner() - 18. - 4. * (n - 1.)) / n <= 92.;
        let mut row = div().flex().gap(px(4.));
        for t in &f.tiles { row = row.child(self.map_tile(t, narrow, window, cx)) }
        row.into_any_element()
    }
    fn map_tile(&mut self, t: &Tile, narrow: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let label = t.label;
        let min = (t.on && t.filter.is_some()).then(|| self.min_box(label, t.min, narrow, window, cx));
        let value = div().num(SM).semibold().text_color(if t.value.is_some() { FG } else { DIM }).child(strip::tile_text(t));
        let body = if narrow { div().flex().items_center().gap(px(3.)).child(self.prop_icon(label, 16.)).child(value) }
            else { div().flex().flex_col().gap(px(1.)).child(div().flex().items_center().gap(px(4.)).min_w_0().child(self.prop_icon(label, 16.)).child(div().min_w_0().truncate().label(XS).child(label))).child(value) };
        let d = div().placed(label).relative().flex_1().min_w_0().flex().flex_col().gap(px(1.)).px(px(5.)).pt(px(2.)).pb(px(3.)).border_1().border_color(LINE).rounded(px(2.)).bg(RAISED).text_color(DIM).text_size(SM)
            .tooltip(tip(t.title.clone()));
        if t.filter.is_none() { return d.opacity(0.7).child(body).into_any_element() }
        d.cursor_pointer().map(|d| if t.on { d.bg(ACCENT_SOFT).border_color(ACCENT).text_color(FG) } else { d.border_dashed().border_color(LINE_STRONG) })
            .when(!t.on, |d| d.hover(|s| s.text_color(FG)))
            .child(body).children(min)
            .on_click(cx.listener(move |this, _, _, cx| this.strip_step(cx, |s, at| s.toggle_prop(at, label))))
            .on_scroll(cx.listener(move |this, e: &ScrollEvent, _, cx| this.wheel_number(label, e, cx)))
            .into_any_element()
    }
    pub(crate) fn wheel_number(&mut self, label: &'static str, e: &ScrollEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let y: f32 = match e.delta { ScrollDelta::Lines(l) => l.y, ScrollDelta::Pixels(p) => p.y.into() };
        if y != 0. && self.strip_edit(|s, at| s.wheel(at, label, y > 0.)) == Some(true) {
            // Made anew: one being typed in would put its old number back.
            self.maps.mins.remove(label);
            self.changed(cx)
        }
    }
    /// The tiles on show, a map's or a chart's.
    pub(crate) fn map_numbers(&self) -> &[Tile] { self.maps.board.as_ref().map(|b| &b.tiles[..]).or(self.maps.facts.as_ref().map(|f| &f.tiles[..])).unwrap_or_default() }
    /// A number is switched on or off.
    pub(crate) fn press_number(&mut self, label: &'static str, cx: &mut Context<Self>) {
        let board = self.maps.board.is_some();
        self.strip_step(cx, |s, at| if board { s.press_tile(at, label) } else { s.toggle_prop(at, label) });
    }
    /// The least a number may be. Kept when Enter is pressed or the box is left. Drags until it's typed in.
    pub(crate) fn min_box(&mut self, label: &'static str, min: Option<f64>, narrow: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if !self.maps.mins.contains_key(label) {
            let field = cx.new(|cx| { let mut f = Field::number("", window, cx).stepped(); f.set_colour(ACCENT); f });
            let events = cx.subscribe_in(&field, window, move |this: &mut Panel, field, e: &FieldEvent, w, cx| match e {
                FieldEvent::Blur => {
                    let typed = field.read(cx).value();
                    let now = this.map_numbers().iter().find(|t| t.label == label).filter(|t| t.on).map(|t| t.min);
                    if now.is_none_or(|n| n == typed) { return }
                    let kept = this.strip_edit(|s, at| s.type_min(at, label, typed)).flatten();
                    field.update(cx, |f, cx| f.set_value(kept, cx));
                    this.changed(cx);
                }
                FieldEvent::Submit => w.blur(cx),
                // Kept when the box is left, as a typed one is.
                FieldEvent::Step(up) => field.update(cx, |f, cx| {
                    let next = number::wheel(&number::WheelBox { value: f.value(), step: Some(1.), min: Some(0.), ..Default::default() }, *up);
                    if next.is_some() { f.set_value(next, cx) }
                }),
                _ => {}
            });
            self.maps.mins.insert(label, (field, events));
        }
        let field = self.maps.mins[label].0.clone();
        let focused = field.read(cx).is_focused(window);
        if !focused { field.update(cx, |f, cx| if f.value() != min { f.set_value(min, cx) }) }
        div().placed(("min", label.len())).flex().items_center().gap(px(1.)).text_size(XS).text_color(DIM).tooltip(tip(format!("Search at least this {label}")))
            .map(|d| if narrow { d.relative() } else { d.absolute().right(px(4.)).bottom(px(3.)) }).child(div().font_family(NUM).child("\u{2265}"))
            .child(div().h(look::tall(16.)).num(XS).border_1().border_color(if focused { ACCENT } else { LINE_STRONG }).rounded(px(2.)).bg(ZONE).map(|d| if narrow { d.flex_1().min_w_0() } else { d.w(look::tall(34.)) }).child(field))
            .when(!focused, |d| d.child(div().absolute().inset_0().cursor(woke_ui::cursors::NUMBER)
                .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, e, _, cx| this.press(super::numbers::NumberBox::Map(label), e, cx)))))
            .on_click(|_, _, cx| cx.stop_propagation())
            .into_any_element()
    }

    // ---- mods ----

    fn map_mod(&self, i: usize, r: &ModRow, profile: &str, cx: &mut Context<Self>) -> AnyElement {
        let mut notes = vec![];
        if r.rated && r.rating != Rating::Ok { notes.push(r.rating.title()) }
        if r.rare_only { notes.push("Rare-only map mod") }
        if r.filter.is_some() { notes.push("Click to cycle Has, Not, Any") }
        let tint = match r.state { State::Has => Some(UP), State::Not => Some(DOWN), State::Any => None };
        let colour = if r.rare_only { c(0xe3b95a) } else if r.rating == Rating::Ok && r.filter.is_none() { DIM } else { FG };
        let (state, filter) = (r.state, r.filter);
        div().placed(("map-mod", i)).flex().items_center().gap(px(6.)).px(px(2.)).py(px(1.)).text_size(SM).line_height(px(16.)).rounded(px(2.)).border_l(px(3.)).border_color(gpui::transparent_black())
            .when_some(tint, |d, t| d.bg(faint(t, 0.11)).border_color(t))
            .when_some(filter, |d, id| d.cursor(woke_ui::cursors::ROW).hover(move |s| s.bg(tint.map_or(CHIP_GROUND, |t| faint(t, 0.19))))
                .on_click(cx.listener(move |this, _, _, cx| this.strip_step(cx, |s, at| s.set_state(at, id, state.next())))))
            .child(if r.rated { self.rate_chip_for(("rate", i), Rated::Map(r.matcher.clone()), r.rating, Some(profile), cx) } else { div().flex_none().w(px(37.4)).into_any_element() })
            .when(r.rare_only, |d| d.child(div().placed(("rare-only", i)).flex_none().tooltip(tip("Rare-only map mod")).child(picture("rareonly.png", 14.))))
            .child(div().placed(("map-mod-text", i)).flex_1().min_w_0().text_color(colour).when(state == State::Not, |d| d.line_through()).tooltip(mod_tip("Map mod", &r.text, notes)).child(r.text.clone()))
            .when_some(r.any_of.as_ref().zip(filter), |d, (a, id)| d.child(div().placed(("any-of", i)).flex().flex_none().items_center().gap(px(3.)).text_size(XS).text_color(if a.on { FG } else { DIM }).whitespace_nowrap().cursor(woke_ui::cursors::ROW)
                .tooltip(tip(a.title.clone())).child(tick_box(a.on, px(12.)).when(a.on, |d| d.text_color(ACCENT))).child(format!("any {}", a.label))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.strip_step(cx, |s, at| s.toggle_any_of(at, id)) }))))
            .when_some(filter, |d, id| d.child(self.states(("map-state", i), state, state_title, cx, move |this, to, cx| this.strip_step(cx, |s, at| s.set_state(at, id, to)))))
            .into_any_element()
    }
}
