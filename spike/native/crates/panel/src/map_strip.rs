//! PoE 1's map strip: the verdict and juice, the farming goal, the map's kind,
//! its numbers as tiles, and its mods with Any, Has and Not. Nothing here searches.
use woke_ui::parts::moves::Folds as _;
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::{BOSS_RUNS, Panel, tool_on};
use super::maps::*;
use gpui::{AnyElement, ClickEvent, Context, FontWeight, MouseButton, ScrollDelta, ScrollEvent, Window, div, prelude::*, px};
use std::time::Duration;
use woke_price::actions::number;
use woke_price::maps::check::Verdict;
use woke_price::maps::settings::{Goal, Rating};
use woke_price::maps::strip::{self, KindFacts, ModRow, Tile};
use woke_price::maps::State;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

const HELP: &str = "Tunes this price check's search. Nothing is searched until you press **Search**.\n- **Has** finds maps with the mod, **Not** finds maps without it, **Any** ignores it.\n- A **number tile** searches at least its value. Type or [[Scroll]] to change it.\n- **Kind** finds only maps of this map's kind (its influence). Click it to pick another.\n- The badge and dots are your **Map mods** ratings.";
const PLAIN_MAP: &str = "maps/normal.png";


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
        let parts: Vec<AnyElement> = if self.maps.facts.is_some() {
            vec![self.map_strip(worth, window, cx)]
        } else {
            [self.poe2_strip(cx), self.valdo_strip(window, cx), worth].into_iter().flatten().collect()
        };
        if parts.is_empty() { return None }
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
        if f.farming { zone = zone.child(self.farming(&f, window, cx)) }
        zone = zone.children(self.undo_line(cx));
        if f.kinds.is_some() || f.has_filters { zone = zone.child(self.kind_row(&f, cx)) }
        if let Some(k) = f.kinds.as_ref().filter(|_| self.maps.kinds_open) { zone = zone.child(self.kind_menu(k, cx)) }
        if !f.tiles.is_empty() || !f.extra_off.is_empty() { zone = zone.child(self.map_tiles(&f, window, cx)) }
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

    fn farming(&mut self, f: &strip::Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let naming = self.maps.naming.as_ref().map(|n| n.0.clone());
        let part = |id: gpui::ElementId, on: bool, first: bool| div().placed(id).flex().items_center().gap(px(3.)).px(px(6.)).text_size(XS).text_color(DIM).cursor_pointer()
            .when(!first, |d| d.border_l_1().border_color(LINE)).when(on, |d| d.bg(RAISED).text_color(FG)).when(!on, |d| d.hover(|s| s.bg(CHIP_GROUND)));
        let mut seg = segment();
        for (i, g) in Goal::ALL.into_iter().enumerate() {
            seg = seg.child(part(("goal", i).into(), f.goal == Some(g), i == 0).tooltip(tip(g.title()))
                .children(match g { Goal::Currency => Some(self.orb("Chaos Orb", 16.)), Goal::Atlas => Some(picture(PLAIN_MAP, 16.)), Goal::Any => None }).child(g.label())
                .on_click(cx.listener(move |this, _, _, cx| this.pick_goal(g, cx))));
        }
        for (i, t) in f.templates.iter().enumerate() {
            let (pick, gone) = (t.id.clone(), t.id.clone());
            seg = seg.child(part(("template", i).into(), t.on, false).tooltip(tip(t.title.clone())).child(t.name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let kit = this.kit.clone();
                        this.maps.picked_since = true;
                        kit.maps.change(|set| this.strip_edit(|s, at| s.pick_template(at, set, &pick, &|f| kit.choices.get(f).is_some())));
                        this.changed(cx);
                    })))
                .child(div().placed(("drop-template", i)).px(px(4.)).text_size(XS).text_color(DIM).cursor_pointer().hover(|s| s.text_color(DOWN)).tooltip(tip(format!("Delete the {} template", t.name)))
                    .child(icon('\u{f00d}', px(10.))).on_click(cx.listener(move |this, _, _, cx| this.drop_template(&gone, cx))));
        }
        div().flex().flex_wrap().items_center().gap_x(px(6.)).gap_y(px(4.))
            .child(div().min_w(px(39.6)).text_size(XS).text_color(DIM).child("Farming")).child(seg)
            .map(|d| match naming {
                Some(field) => {
                    let lit = field.read(cx).is_focused(window);
                    d.child(div().w(look::tall(88.)).h(look::tall(18.)).px(px(4.)).num(XS).border_1().border_color(if lit { ACCENT } else { LINE_STRONG }).rounded(px(2.)).bg(ZONE).child(field))
                }
                None => d.child(tool("save-template", false).tooltip(tip("Save what you picked (numbers and their mins, Kind, mods set to Not) as a Farming button for the next maps"))
                    .child(icon('\u{2b}', px(10.))).child("Save").on_click(cx.listener(|this, _: &ClickEvent, w, cx| this.start_naming(w, cx)))),
            })
            .when_some(f.exclude.as_ref(), |d, e| d.child(tool("exclude-bad", e.on).tooltip(tip(e.title.clone())).child(icon('\u{f05e}', px(10.))).child("Exclude my bad mods")
                .on_click(cx.listener(|this, _, _, cx| {
                    let kit = this.kit.clone();
                    kit.maps.change(|set| this.maps.strip.toggle_exclude(set));
                    this.changed(cx);
                }))))
            .into_any_element()
    }
    pub(crate) fn pick_goal(&mut self, g: Goal, cx: &mut Context<Self>) {
        let kit = self.kit.clone();
        self.maps.picked_since = true;
        kit.maps.change(|set| self.strip_edit(|s, at| s.set_goal(at, set, g, &|f| kit.choices.get(f).is_some())));
        self.changed(cx);
    }
    pub(crate) fn start_naming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.kit.maps.set().next_template_name();
        let field = cx.new(|cx| { let mut f = Field::new("", window, cx); f.set(name, cx); f });
        let events = cx.subscribe(&field, |this: &mut Panel, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) { this.save_template(cx) });
        window.focus(&gpui::Focusable::focus_handle(&field, cx), cx);
        field.update(cx, |f, cx| f.select_all_text(cx));
        self.maps.naming = Some((field, events));
        cx.notify();
    }
    fn save_template(&mut self, cx: &mut Context<Self>) {
        let Some((field, _)) = self.maps.naming.take() else { return };
        let name: String = field.read(cx).text().trim().chars().take(24).collect();
        let kit = self.kit.clone();
        let name = if name.is_empty() { kit.maps.set().next_template_name() } else { name };
        let ms = woke_base::time::now_ms() as u64;
        kit.maps.change(|set| self.strip_edit(|s, at| s.save(at, set, &name, ms)));
        self.changed(cx);
    }
    fn drop_template(&mut self, id: &str, cx: &mut Context<Self>) {
        self.maps.deleted = self.kit.maps.change(|set| set.delete_template(id));
        self.maps.deletes += 1;
        let mine = self.maps.deletes;
        self.maps.picked_since = false;
        self.changed(cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(8)).await;
            let _ = this.update(cx, |this, cx| if this.maps.deletes == mine { this.maps.deleted = None; cx.notify() });
        }).detach();
    }
    fn undo_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.maps.deleted.as_ref()?;
        Some(div().flex().gap(px(8.)).text_size(XS).text_color(DIM).child(format!("{} template deleted", d.template.name))
            .child(div().placed("undo-template").text_color(ACCENT).cursor_pointer().child("Undo").on_click(cx.listener(|this, _, _, cx| {
                let since = this.maps.picked_since;
                if let Some(d) = this.maps.deleted.take() { this.kit.maps.change(|set| set.put_back(d, since)) }
                this.changed(cx);
            }))).into_any_element())
    }

    // ---- kind ----

    fn kind_icons(&self, k: &KindFacts, key: &str) -> Vec<AnyElement> {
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
    fn kind_row(&self, f: &strip::Facts, cx: &mut Context<Self>) -> AnyElement {
        let row = div().flex().flex_wrap().items_center().gap_x(px(6.)).gap_y(px(4.));
        let row = match &f.kinds {
            None => row,
            Some(k) => {
                let any = k.current.as_deref() == Some("any");
                let shown = k.shown.map(|i| &k.choices[i]);
                row.child(div().min_w(px(39.6)).text_size(XS).text_color(DIM).child("Kind")).child(segment().text_size(XS)
                    .child(div().placed("kind").flex().items_center().gap(px(4.)).px(px(6.)).cursor_pointer().hover(|s| s.bg(CHIP_GROUND)).text_color(DIM).when(!any, |d| d.bg(RAISED).text_color(FG)).tooltip(tip(k.title.clone()))
                        .children(shown.map(|c| self.kind_icons(k, &c.key)).unwrap_or_default()).child(shown.map_or("Your pick".to_owned(), |c| c.label.clone())).child(icon('\u{f0d7}', px(10.)).text_color(DIM))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| { this.maps.kinds_open = !this.maps.just_shut(); cx.notify() })))
                    .child(div().placed("any-kind").px(px(6.)).border_l_1().border_color(LINE).cursor_pointer().hover(|s| s.bg(CHIP_GROUND)).text_color(DIM).when(any, |d| d.bg(RAISED).text_color(FG)).tooltip(tip("Search maps of every kind")).child("Any kind")
                        .on_click(cx.listener(|this, _, _, cx| this.pick_kind("any", cx)))))
            }
        };
        row.child(div().flex_1()).when(f.has_filters, |d| d.child(tool("base-map", f.base_only).tooltip(tip(f.base_title)).child(picture(PLAIN_MAP, 16.)).child("Base map")
            .on_click(cx.listener(|this, _, _, cx| {
                let kit = this.kit.clone();
                let set = kit.maps.set().clone();
                this.strip_step(cx, |s, at| s.toggle_base(at, &set));
            })))).into_any_element()
    }
    fn pick_kind(&mut self, key: &str, cx: &mut Context<Self>) {
        self.maps.kinds_open = false;
        self.strip_step(cx, |s, at| s.pick_kind(at, key));
    }
    fn kind_menu(&self, k: &KindFacts, cx: &mut Context<Self>) -> AnyElement {
        div().placed("kinds").flex().flex_wrap().border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(RAISED)
            .shuts_beside(cx, |this, _| { let open = this.maps.kinds_open || this.maps.extras_open; this.maps.shut_lists(); open })
            .child(div().w_full().px(px(8.)).py(px(2.)).label(XS).text_color(DIM).border_b_1().border_color(LINE).child("Search maps that are"))
            .children(k.choices.iter().enumerate().map(|(i, c)| {
                let key = c.key.clone();
                let on = k.current.as_ref() == Some(&c.key);
                div().placed(("kind-option", i)).flex().items_center().gap(px(4.)).px(px(8.)).py(px(2.)).text_size(SM).cursor_pointer().hover(|s| s.bg(CHIP_GROUND))
                    .map(|d| if c.is_wide() { d.w_full().border_t_1().border_color(LINE) } else { d.w(gpui::relative(0.5)) }).when(on, |d| d.bg(ACCENT_SOFT).text_color(ACCENT))
                    .children(self.kind_icons(k, &c.key)).child(format!("{}{}", c.label, if c.key == k.own { " (this map)" } else { "" }))
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_kind(&key, cx)))
            })).into_any_element()
    }

    // ---- numbers ----

    fn prop_icon(&self, label: &str) -> AnyElement {
        match label {
            "Drops" | "Quant" => picture("increased.png", 16.), "Rarity" => self.orb("Orb of Alchemy", 16.), "Pack" => self.orb("Bestiary Scarab of the Herd", 16.),
            "Currency" => self.orb("Chaos Orb", 16.), "Threads" => self.orb("Ambush Scarab", 16.), "Maps" => picture(PLAIN_MAP, 16.), _ => self.orb("Stacked Deck", 16.),
        }
    }
    fn map_tiles(&mut self, f: &strip::Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let n = f.tiles.len().max(1) as f32;
        let room = self.frame.inner() - 18. - if f.extra_off.is_empty() { 0. } else { 28. };
        let narrow = (room - 4. * (n - 1.)) / n <= 92.;
        let mut row = div().relative().flex().gap(px(4.));
        for t in &f.tiles { row = row.child(self.map_tile(t, narrow, window, cx)) }
        if !f.extra_off.is_empty() {
            let open = self.maps.extras_open;
            row = row.child(div().placed("add-number").flex_none().w(px(24.)).flex().items_center().justify_center().border_1().border_dashed().border_color(if open { LINE_STRONG } else { LINE }).rounded(px(2.)).text_color(if open { FG } else { DIM }).cursor_pointer()
                .hover(|s| s.text_color(FG).border_color(LINE_STRONG)).tooltip(tip("Add a number this map hasn't got (Rarity, More Maps...)")).child(icon('\u{2b}', px(12.)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| { this.maps.extras_open = !this.maps.just_shut(); cx.notify() })));
            if open {
                row = row.child(gpui::deferred(div().placed("extras").occlude().absolute().top_full().right_0().mt(px(2.)).min_w(px(120.)).flex().flex_col().border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(RAISED)
                    .shuts_beside(cx, |this, _| { let open = this.maps.kinds_open || this.maps.extras_open; this.maps.shut_lists(); open })
                    .child(super::frame::felt(&self.frame.reach()))
                    .children(f.extra_off.iter().enumerate().map(|(i, &label)| div().placed(("extra", i)).flex().items_center().gap(px(4.)).px(px(8.)).py(px(2.)).text_size(SM).text_color(FG).whitespace_nowrap().cursor_pointer()
                        .hover(|s| s.bg(CHIP_GROUND)).child(self.prop_icon(label)).child(label)
                        .on_click(cx.listener(move |this, _, _, cx| { this.maps.extras_open = false; this.strip_step(cx, |s, at| s.add_extra(at, label)) }))))).with_priority(5));
            }
        }
        row.into_any_element()
    }
    fn map_tile(&mut self, t: &Tile, narrow: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let label = t.label;
        let min = (t.on && t.filter.is_some()).then(|| self.min_box(label, t.min, narrow, window, cx));
        let value = div().num(SM).semibold().text_color(if t.value.is_some() { FG } else { DIM }).child(strip::tile_text(t));
        let body = if narrow { div().flex().items_center().gap(px(3.)).child(self.prop_icon(label)).child(value) }
            else { div().flex().flex_col().gap(px(1.)).child(div().flex().items_center().gap(px(4.)).min_w_0().child(self.prop_icon(label)).child(div().min_w_0().truncate().label(XS).child(label))).child(value) };
        let d = div().placed(label).relative().flex_1().min_w_0().flex().flex_col().gap(px(1.)).px(px(5.)).pt(px(2.)).pb(px(3.)).border_1().border_color(LINE).rounded(px(2.)).bg(RAISED).text_color(DIM).text_size(SM)
            .tooltip(tip(t.title.clone()));
        if t.filter.is_none() { return d.opacity(0.7).child(body).into_any_element() }
        let (on, faded) = (t.on, t.faded);
        d.cursor_pointer().map(|d| if t.on { d.bg(ACCENT_SOFT).border_color(ACCENT).text_color(FG) } else { d.border_dashed().border_color(LINE_STRONG) })
            .when(t.goal_key, |d| d.shadow(vec![shadow(0., 0., 0., 1., faint(GOLD, 0.45), true)]))
            .when(t.faded, |d| d.opacity(0.55))
            // One hover to an element: gpui stops at a second.
            .when(t.faded || !t.on, |d| d.hover(move |s| { let s = if faded { s.opacity(1.) } else { s }; if on { s } else { s.text_color(FG) } }))
            .child(body).children(min)
            .on_click(cx.listener(move |this, _, _, cx| this.strip_step(cx, |s, at| s.toggle_prop(at, label))))
            .on_scroll(cx.listener(move |this, e: &ScrollEvent, _, cx| {
                cx.stop_propagation();
                let y: f32 = match e.delta { ScrollDelta::Lines(l) => l.y, ScrollDelta::Pixels(p) => p.y.into() };
                if y != 0. && this.strip_edit(|s, at| s.wheel(at, label, y > 0.)) == Some(true) {
                    // Made anew: one being typed in would put its old number back.
                    this.maps.mins.remove(label);
                    this.changed(cx)
                }
            }))
            .into_any_element()
    }
    /// The least a number may be. Kept when Enter is pressed or the box is left, never past the map's own.
    fn min_box(&mut self, label: &'static str, min: Option<f64>, narrow: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if !self.maps.mins.contains_key(label) {
            let field = cx.new(|cx| { let mut f = Field::number("", window, cx).stepped(); f.set_colour(ACCENT); f });
            let events = cx.subscribe_in(&field, window, move |this: &mut Panel, field, e: &FieldEvent, w, cx| match e {
                FieldEvent::Blur => {
                    let typed = field.read(cx).value();
                    let now = this.maps.facts.as_ref().and_then(|f| f.tiles.iter().find(|t| t.label == label)).filter(|t| t.on).map(|t| t.min);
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
            .when(!narrow, |d| d.absolute().right(px(4.)).bottom(px(3.))).child(div().font_family(NUM).child("\u{2265}"))
            .child(div().h(look::tall(16.)).num(XS).border_1().border_color(if focused { ACCENT } else { LINE_STRONG }).rounded(px(2.)).bg(ZONE).map(|d| if narrow { d.flex_1().min_w_0() } else { d.w(look::tall(34.)) }).child(field))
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
