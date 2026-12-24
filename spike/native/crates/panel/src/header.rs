//! The item's name and what it is: chips that switch parts of the search, and its numbers.
use woke_ui::places::Placed as _;
use super::numbers::Num;
use super::Panel;
use gpui::{AnyElement, Context, Rgba, SharedString, Window, div, prelude::*, px};
use woke_core::data::Namespace;
use woke_core::parser::item::ItemRarity;
use woke_net::prices::lookup::is_valuable_base;
use woke_price::actions::rarity::{self, Step};
use woke_price::filters::item_filters::has_rarity_chip;
use woke_price::*;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{chip, item_picture, picture, tip};

/// The title's words for a trade category.
fn category_name(id: &str) -> &'static str {
    match id {
        "map" => "Map", "jewel.abyss" => "Abyss Jewel", "accessory.amulet" => "Amulet", "accessory.belt" => "Belt",
        "armour.chest" => "Body Armour", "armour.boots" => "Boots", "weapon.bow" => "Bow", "weapon.claw" => "Claw",
        "weapon.dagger" => "Dagger", "weapon.rod" => "Fishing Rod", "flask" => "Flask", "armour.gloves" => "Gloves",
        "armour.helmet" => "Helmet", "jewel" => "Jewel", "weapon.oneaxe" => "One-Handed Axe", "weapon.onemace" => "One-Handed Mace",
        "weapon.onesword" => "One-Handed Sword", "armour.quiver" => "Quiver", "accessory.ring" => "Ring",
        "weapon.runedagger" => "Rune Dagger", "weapon.sceptre" => "Sceptre", "armour.shield" => "Shield", "weapon.staff" => "Staff",
        "weapon.twoaxe" => "Two-Handed Axe", "weapon.twomace" => "Two-Handed Mace", "weapon.twosword" => "Two-Handed Sword",
        "weapon.wand" => "Wand", "weapon.warstaff" => "Warstaff", "jewel.cluster" => "Cluster Jewel",
        "heistmission.blueprint" => "Heist Blueprint", "heistmission.contract" => "Heist Contract",
        "heistequipment.heisttool" => "Heist Tool", "heistequipment.heistreward" => "Heist Brooch",
        "heistequipment.heistweapon" => "Heist Gear", "heistequipment.heistutility" => "Heist Cloak",
        "accessory.trinket" => "Trinket", "sanctum.relic" => "Sanctum Relic", "tincture" => "Tincture", "azmeri.charm" => "Charm",
        "idol" => "Idol", "graft" => "Graft", "chart" => "Chart", "viscera" => "Viscera", "viscera.head" => "Head Viscera",
        "viscera.body" => "Body Viscera", "viscera.arm" => "Arm Viscera", "viscera.leg" => "Leg Viscera",
        "weapon.crossbow" => "Crossbow", "weapon.spear" => "Spear", "weapon.flail" => "Flail", "weapon.talisman" => "Talisman",
        "weapon.trap" => "Trap", "armour.focus" => "Focus", "armour.buckler" => "Buckler",
        _ => "Item",
    }
}

pub fn rarity_colour(r: Option<ItemRarity>) -> Rgba {
    match r {
        Some(ItemRarity::Magic) => MAGIC,
        Some(ItemRarity::Rare) => RARE,
        Some(ItemRarity::Unique) => c(0xd98a4a),
        _ => NORMAL,
    }
}

/// What a chip's "Not" and "Any" are about, over it.
fn caption(text: &'static str) -> gpui::Div {
    div().absolute().left(px(-8.)).right(px(-8.)).top(look::tall(-14.)).text_center().whitespace_nowrap().label(px(10.)).line_height(px(10.)).text_color(FAINT).child(text)
}

impl Panel {
    fn heading(&self) -> SharedString {
        let f = &self.preset().filters;
        let s = match &f.search_relaxed { Some(r) if !r.disabled => &r.search, _ => &f.search_exact };
        s.name.clone().or_else(|| s.base_type.clone()).map(Into::into).unwrap_or_else(|| {
            let id = s.category_trade.as_deref().or_else(|| s.category.as_ref().and_then(woke_price::trade::category::trade_id));
            category_name(id.unwrap_or_default()).into()
        })
    }
    /// The base under a unique's name, or beside a name that isn't the base.
    fn base_name(&self, heading: &str) -> Option<String> {
        if let Some(b) = &self.item.unique_base {
            return Some(if self.item.is_vestigial { format!("Vestigial {}", b.name) } else { b.name.clone() });
        }
        let relaxed = self.preset().filters.search_relaxed.is_some();
        (!relaxed && self.item.info.name != heading).then(|| self.item.info.name.clone())
    }
    /// The colour of the rarity searched, else the item's own.
    fn heading_colour(&self) -> Rgba {
        match self.preset().filters.rarity.as_ref().filter(|r| !r.disabled && has_rarity_chip(&self.item)).map(|r| r.value.as_str()) {
            Some("normal") => NORMAL,
            Some("magic") => MAGIC,
            Some("rare") => RARE,
            _ => rarity_colour(self.item.rarity),
        }
    }

    pub(crate) fn header(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let name = self.heading();
        let base = self.base_name(&name);
        let swap = self.preset().filters.search_relaxed.as_ref().map(|r| r.disabled);
        let level = self.level_shown();
        let nums: Vec<Num> = Num::CHIPS.into_iter()
            .filter(|n| self.num(*n).is_some() && (!matches!(n, Num::ItemLevel | Num::RequiredLevel) || *n == level)).collect();
        // Three stand slim beside the name and switches; a fourth starts a second column.
        let slim = nums.len() >= 3;
        let rows = if slim { 3 } else { 2 };
        let mut columns = Vec::new();
        for part in nums.chunks(rows) {
            let list: Vec<AnyElement> = part.iter().filter_map(|n| self.num_chip(*n, slim, window, cx)).collect();
            columns.push(div().flex().flex_col().gap(px(if slim { 2. } else { 6. })).children(list));
        }
        let colours = self.preset().filters.socket_colours.is_some()
            .then(|| Num::COLOURS.into_iter().filter_map(|n| self.num_chip(n, true, window, cx)).collect::<Vec<_>>());

        let captioned = self.preset().filters.corrupted.is_some() || (self.preset().filters.rarity.is_some() && has_rarity_chip(&self.item));
        let whole = base.as_ref().map(|b| format!("{name}\n{b}")).unwrap_or_else(|| name.to_string());
        let cluster = self.cluster_size();
        let title = match cluster {
            Some(own) => div().placed("cluster-title").flex().min_w_0().items_center().gap(px(6.)).label(px(19.)).line_height(px(24.)).text_color(rarity_colour(self.item.rarity)).cursor_pointer()
                .child(div().min_w_0().truncate().child(self.cluster_title(own))).child(icon('\u{f0d7}', px(11.)).text_color(FAINT))
                .tooltip(tip("Search a different cluster jewel: pick its size and type"))
                .on_mouse_down(gpui::MouseButton::Left, |_, w, _| w.prevent_default())
                .on_click(cx.listener(|this, _, w, cx| this.toggle_cluster(w, cx))),
            None => div().placed("name").flex().min_w_0().items_center().gap(px(6.)).label(px(19.)).line_height(px(24.)).text_color(self.heading_colour())
            .child(div().min_w_0().truncate().children(woke_ui::places::word(|| name.to_string())).child(name))
            .when(swap.is_none(), |d| d.tooltip(tip(whole)))
            .when_some(swap, |d, own| d.cursor_pointer().child(icon('\u{f362}', px(10.)).text_color(FAINT))
                .tooltip(tip(self.scope_help(own)))
                .on_click(cx.listener(|this, _, _, cx| this.swap_scope(cx)))
                .on_mouse_down(gpui::MouseButton::Right, cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| this.open_magic_menu(e.position, cx)))),
        };
        let pin = self.magic_pin(cx);
        let facts = self.header_facts(cx);
        let switches = self.switches(cx);
        div().flex().flex_col().gap(px(8.)).pb(px(10.)).px(px(16.)).mx(px(-16.)).border_b_1().border_color(CHIP_LINE).child(div().flex().gap(px(10.))
            .child(div().flex_1().min_w_0().flex().flex_col().gap(px(6.))
                .child(div().relative().flex().items_center().gap(px(8.)).min_w_0().h(look::tall(24.))
                    // The base beside it shows whole or not at all: short of room it wraps out of sight.
                    .child(div().flex().flex_wrap().gap_x(px(8.)).min_w_0().h(look::tall(24.)).overflow_hidden().child(title.max_w_full())
                        .children(base.filter(|_| colours.is_none()).map(|b| div().flex_none().h(look::tall(24.)).flex().items_center().whitespace_nowrap().label(px(12.)).text_color(DIM).child(b))))
                    .children(self.cluster_drop(cx))
                    .children(pin)
                    .children(self.filter_chip.clone())
                    .children(colours.map(|c| div().flex().ml_auto().children(c))))
                .child(div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(6.))
                    .when(!switches.is_empty(), |d| d.child(div().flex().flex_wrap().items_center().gap_x(px(6.)).gap_y(look::tall(15.)).when(captioned, |d| d.pt(look::tall(11.))).children(switches)))
                    .when(!facts.is_empty(), |d| d.child(div().ml_auto().flex().flex_wrap().items_center().justify_end().gap(px(4.)).children(facts)))))
            .child(div().flex().flex_none().gap(px(6.)).children(columns)))
            .into_any_element()
    }

    fn switches(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let f = &self.preset().filters;
        let mut out: Vec<AnyElement> = self.cluster_scope(cx).into_iter().collect();
        if let Some(k) = f.corrupted {
            let word = match k.search {
                CorruptedSearch::Any => "Any",
                CorruptedSearch::Corrupted if k.twice => "Twice Corrupted",
                CorruptedSearch::Corrupted => "Corr",
                CorruptedSearch::NotCorrupted => "Not",
            };
            let red = k.search == CorruptedSearch::Corrupted;
            out.push(chip("corrupted", k.search != CorruptedSearch::Any).relative().tooltip(tip(if k.twice {
                    "This item is twice corrupted. Corrupted filter: click to change: Any, Twice Corrupted (corrupted only, once or twice), Not (uncorrupted only)."
                } else { "Corrupted filter. Click to change: Any, Corr (corrupted only), Not (uncorrupted only)." }))
                .when(k.search != CorruptedSearch::Any, |d| d.bg(ACCENT_SOFT)).min_w(px(72.)).gap(px(5.)).justify_center()
                .when(red, |d| d.border_color(DOWN).text_color(DOWN).bg(Rgba { a: 0.12, ..DOWN }))
                .child(caption("CORRUPTED")).child(self.orb("Vaal Orb", 16.)).child(div().min_w(px(26.)).text_center().child(word))
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(k) = &mut this.preset_mut().filters.corrupted {
                        k.search = match k.search {
                            CorruptedSearch::Any => CorruptedSearch::Corrupted,
                            CorruptedSearch::Corrupted => CorruptedSearch::NotCorrupted,
                            CorruptedSearch::NotCorrupted => CorruptedSearch::Any,
                        };
                    }
                    this.changed(cx);
                })).into_any_element());
        }
        let exact = match &f.search_relaxed { Some(r) if !r.disabled => &r.search, _ => &f.search_exact };
        if let Some(sub) = &exact.sub {
            let name = sub.search.name.clone().or_else(|| sub.search.base_type.clone()).unwrap_or_default();
            out.push(chip("sub", !sub.disabled).child(name).on_click(cx.listener(|this, _, _, cx| {
                let f = &mut this.preset_mut().filters;
                let s = match &mut f.search_relaxed { Some(r) if !r.disabled => &mut r.search, _ => &mut f.search_exact };
                if let Some(sub) = &mut s.sub { sub.disabled = !sub.disabled }
                this.changed(cx);
            })).into_any_element());
        }
        for (i, inf) in f.influences.iter().enumerate() {
            let name = format!("{:?}", inf.value);
            out.push(chip(("influence", i), !inf.disabled).px(px(6.)).tooltip(tip(name.clone())).child(picture(&format!("influence-{name}.png"), 18.))
                .when(f.influences.len() == 1, |d| d.child(name.clone()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let inf = &mut this.preset_mut().filters.influences[i];
                    inf.disabled = !inf.disabled;
                    this.changed(cx);
                })).into_any_element());
        }
        if let Some(r) = &f.rarity && has_rarity_chip(&self.item) {
            let poe2 = self.data.is_poe2();
            let step = Step::of(r);
            let (ink, orb) = match step {
                Step::Normal => (Some(NORMAL), if poe2 { "Orb of Annulment" } else { "Orb of Scouring" }),
                Step::Magic => (Some(MAGIC), if poe2 { "Orb of Transmutation" } else { "Orb of Alteration" }),
                Step::Rare => (Some(RARE), "Orb of Alchemy"),
                Step::Any => (None, "Chaos Orb"),
            };
            let clash = rarity::clash(step, self.stats());
            let ink = ink.map(|i| if clash.is_some() { WARN } else { i });
            let base = is_valuable_base(&self.item);
            let help = rarity::title(step, self.item.category.as_ref(), self.item.rarity, base, poe2, clash.as_deref());
            let word = step.label();
            out.push(chip("rarity", ink.is_some()).relative().children(super::flash::mark("rarity-chip")).tooltip(tip(help))
                .when_some(ink, |d, ink| d.border_color(ink).text_color(ink).bg(gpui::Rgba { a: 0.12, ..ink })).child(caption("RARITY"))
                .gap(px(5.)).child(self.orb(orb, 16.)).child(div().min_w(px(53.)).text_center().child(word))
                .on_click(cx.listener(move |this, _, _, cx| { this.edit(cx, |p| p.step_rarity(base && !p.item.is_unidentified)) })).into_any_element());
        }
        // Not one the site sorts by rarity: on or off.
        else if let Some(r) = f.rarity.as_ref().filter(|r| r.value == "magic") {
            out.push(chip("rarity", !r.disabled).child("Magic").on_click(cx.listener(|this, _, _, cx| {
                if let Some(r) = &mut this.preset_mut().filters.rarity { r.disabled = !r.disabled }
                this.changed(cx);
            })).into_any_element());
        }
        // Lit means: this one only.
        type Get = fn(&mut ItemFilters) -> Option<&mut Switch>;
        let plain: [(&'static str, Option<Switch>, bool, &'static str, Get); 6] = [
            ("sanctified", f.sanctified, false, "Sanctified", |f| f.sanctified.as_mut()),
            ("unidentified", f.unidentified, false, "Unidentified", |f| f.unidentified.as_mut()),
            ("foil", f.foil, false, "Foil Unique", |f| f.foil.as_mut()),
            // A plain "Mirrored" sends nothing: only "Not mirrored" is lit.
            ("mirrored", f.mirrored, true, if f.mirrored.is_some_and(|m| m.disabled) { "Not Mirrored" } else { "Mirrored" }, |f| f.mirrored.as_mut()),
            ("uncatalysed", f.not_catalysed, false, "Not Catalysed", |f| f.not_catalysed.as_mut()),
            ("split", f.split, true, if f.split.is_some_and(|m| m.disabled) { "Not Split" } else { "Split" }, |f| f.split.as_mut()),
        ];
        for (id, at, lit_off, word, get) in plain {
            let Some(s) = at.filter(|s| !s.hidden) else { continue };
            let help = match id {
                "sanctified" => "Sanctified: on, only sanctified items. Off, any.",
                "uncatalysed" => "Only items without catalyst quality.",
                _ => "",
            };
            out.push(chip(id, s.disabled == lit_off).child(word).when(!help.is_empty(), |d| d.tooltip(tip(help))).on_click(cx.listener(move |this, _, _, cx| {
                if let Some(s) = get(&mut this.preset_mut().filters) { s.disabled = !s.disabled }
                this.changed(cx);
                if id == "unidentified" { this.unid_clicked(cx) }
            })).into_any_element());
        }
        if let Some(v) = &f.veiled {
            out.push(chip("veiled", !v.disabled).child("Veiled").on_click(cx.listener(|this, _, _, cx| {
                if let Some(v) = &mut this.preset_mut().filters.veiled { v.disabled = !v.disabled }
                this.changed(cx);
            })).into_any_element());
        }
        out
    }

    /// A currency's picture by its name.
    pub(crate) fn orb(&self, name: &str, size: f32) -> AnyElement {
        match self.data.items_by_ref(Namespace::Item, name).and_then(|i| i.first().map(|i| i.icon.clone())) {
            Some(icon) => item_picture(&icon, size),
            None => div().flex_none().size(px(size)).into_any_element(),
        }
    }

    /// Search, and what else can be asked before the first search.
    /// Going from the filters to Search is enough to search. Old listings sit
    /// under it, so with those on screen the mouse has to stop there a moment.
    fn hover_search(&mut self, on: bool, cx: &mut Context<Self>) {
        self.on_search = on;
        if !on || self.ninja_holds() { return }
        let (entered, wait) = (std::time::Instant::now(), if self.is_old() { 150 } else { 20 });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(wait)).await;
            let _ = this.update(cx, |this, cx| {
                let near = |t: std::time::Instant| entered.saturating_duration_since(t).max(t.saturating_duration_since(entered)).as_millis() < 80;
                if this.on_search && this.left.is_some_and(near) && this.can_search() { this.submit(cx) }
            });
        }).detach();
    }
    /// The Search row is on screen.
    pub fn can_search(&self) -> bool {
        !(self.never_searches() || self.has_bulk() || (self.listings.is_some() && !self.is_old()))
    }
    pub(crate) fn search_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Current listings bring their own toolbar.
        if !self.can_search() { return None }
        let exchange = self.exchange_button(cx);
        let glow = self.search_glows();
        let matched = self.matched();
        Some(div().flex().flex_wrap().items_center().gap(px(4.)).pt(px(8.))
            .child(woke_ui::widgets::button("search").min_w(px(80.)).h(look::tall(26.)).label(LG).bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).child("Search")
                .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_search(*on, cx)))
                .when(glow, |d| d.shadow(vec![shadow(0., 0., 0., 1., ACCENT, false), shadow(0., 0., 10., 2., gpui::Rgba { a: 0.55, ..ACCENT }, false)]))
                .on_click(cx.listener(|this, _, _, cx| { this.on_search = false; this.submit(cx) })))
            .when(!self.by_exchange(), |d| d.child(woke_ui::widgets::button("bulk").h(look::tall(26.)).child("Search bulk")
                .tooltip(tip("Search, then show only sellers with 2 or more copies at one price. Loads more listings (up to 100) if fewer than 10 sellers show."))
                .on_click(cx.listener(|this, _, _, cx| this.search(true, false, cx)))))
            .when_some(matched, |d, (fit, loaded, total)| d.child(div().placed("matched").min_w_0().truncate().mx(px(4.)).num(SM).text_color(INFO).flex().gap(px(4.))
                .tooltip(tip(format!("Filtered from the {loaded} listings already loaded, without a new search. They're still the cheapest that fit; the search found {total}.")))
                .child(div().text_color(DIM).child("Matched")).child(format!("{fit} of {loaded} here"))))
            .children(exchange)
            .when(!self.by_exchange(), |d| d.child(div().flex_1()).child(self.trade_button(cx)))
            .into_any_element())
    }
}
