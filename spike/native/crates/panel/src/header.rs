//! The item's name and what it is: chips that switch parts of the search, and its numbers.
use woke_ui::places::Placed as _;
use super::tooltip::Marked as _;
use super::numbers::Num;
use super::Panel;
use woke_price::look::kind::CULTIVATION_ORB;
use super::magic_menu::Scope;
use gpui::{AnimationExt as _, AnyElement, Context, Rgba, SharedString, Window, div, prelude::*, px};
use woke_core::data::Namespace;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;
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
        Some(ItemRarity::Normal) => NORMAL,
        _ => FG,
    }
}

impl Panel {
    pub(crate) fn heading(&self) -> SharedString {
        let f = &self.preset().filters;
        let s = match &f.search_relaxed { Some(r) if !r.disabled => &r.search, _ => &f.search_exact };
        let s = woke_price::filters::waystone::at_tier(s, f.map_tier);
        s.name.clone().or_else(|| s.base_type.clone()).map(Into::into).unwrap_or_else(|| {
            // Any tier (its box off).
            if self.data.is_poe2() && s.category == Some(ItemCategory::Map) { return "Waystone".into() }
            let id = s.category_trade.as_deref().or_else(|| s.category.as_ref().and_then(woke_price::trade::category::trade_id));
            category_name(id.unwrap_or_default()).into()
        })
    }
    /// The base under a unique's name, or beside a name that isn't the base.
    pub(crate) fn base_name(&self, heading: &str) -> Option<String> {
        if let Some(b) = &self.item.unique_base {
            return Some(if self.item.is_vestigial { format!("Vestigial {}", b.name) } else { b.name.clone() });
        }
        let relaxed = self.preset().filters.search_relaxed.is_some();
        let waystone = woke_price::filters::waystone::tier_of(&self.item.info.ref_name).is_some();
        (!relaxed && !waystone && self.item.info.name != heading).then(|| self.item.info.name.clone())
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
        // One of several is a chip of its own, which opens the others.
        let bases = self.opens_bases(chip("unique-base", self.swapped.is_some()).debug_selector(|| "unique-base".into()), cx);
        let base = self.base_name(&name).filter(|_| bases.is_none());
        let steps = self.scopes().len() > 1;
        let level = self.level_shown();
        let nums: Vec<Num> = Num::CHIPS.into_iter()
            .filter(|n| self.num(*n).is_some() && (!matches!(n, Num::ItemLevel | Num::RequiredLevel) || *n == level)).collect();
        // Never higher than the two lines beside it: three stand slim beside the name and switches; a fourth starts a second column.
        let slim = nums.len() >= 3;
        let rows = if slim { 3 } else { 2 };
        let mut columns = Vec::new();
        for part in nums.chunks(rows) {
            let list: Vec<AnyElement> = part.iter().filter_map(|n| self.num_chip(*n, slim, window, cx)).collect();
            columns.push(div().flex().flex_col().gap(px(if slim { 2. } else { 6. })).children(list));
        }
        let level_line: Vec<AnyElement> = nums.iter().filter_map(|n| self.num_chip(*n, false, window, cx)).collect();
        let colours = self.preset().filters.socket_colours.is_some()
            .then(|| Num::COLOURS.into_iter().filter_map(|n| self.num_chip(n, true, window, cx)).collect::<Vec<_>>());

        let whole = base.as_ref().map(|b| format!("{name}\n{b}")).unwrap_or_else(|| name.to_string());
        let words = |ink: Rgba| div().flex().min_w_0().min_h(look::tall(24.)).items_center().gap(px(6.)).label(px(19.)).line_height(px(24.)).text_color(ink);
        let title = match self.cluster_size() {
            Some(own) => words(rarity_colour(self.item.rarity)).placed("cluster-title").cursor_pointer()
                .child(div().min_w_0().child(self.cluster_title(own))).child(icon('\u{f0d7}', px(11.)).text_color(FAINT))
                .tooltip(tip("Search a different cluster jewel: pick its size and type"))
                .on_mouse_down(gpui::MouseButton::Left, |_, w, _| w.prevent_default())
                // Before the list hears of the press and shuts.
                .capture_any_mouse_down(cx.listener(|this, _, _, _| this.picking.cluster_was = this.cluster.is_some()))
                .on_click(cx.listener(|this, _, w, cx| if std::mem::take(&mut this.picking.cluster_was) { this.cluster = None; cx.notify() } else { this.toggle_cluster(w, cx) })),
            None => {
                let as_base = self.scope() == Scope::Base;
                words(self.heading_colour()).placed("name")
                    .child(div().min_w_0().children(woke_ui::places::word(|| name.to_string())).child(name))
                    .when(as_base, |d| d.child(div().flex_none().children(woke_ui::places::word(|| "(base)")).text_color(DIM).child("(base)")))
                    .when(!steps, |d| d.tooltip(tip(whole)))
                    .when(steps, |d| d.cursor_pointer().child(icon('\u{f362}', px(10.)).text_color(FAINT))
                        .tooltip(tip(self.scope_help()))
                        .on_click(cx.listener(|this, _, _, cx| this.step_scope(cx)))
                        .on_mouse_down(gpui::MouseButton::Right, cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| this.open_magic_menu(e.position, cx))))
            }
        };
        let tabs = self.search_tabs(cx);
        let flows = steps || tabs.is_some() || bases.is_some();
        let small = |b: String| div().h(look::tall(24.)).flex().items_center().whitespace_nowrap().label(px(12.)).text_color(DIM).child(b).into_any_element();
        let mut facts = self.header_facts(cx);
        facts.extend(colours.map(|c| div().flex().children(c).into_any_element()));
        if let Some(chip) = &self.filter_chip { chip.update(cx, |c, _| c.within = self.frame.reach()) }
        super::top::Top {
            width: px(self.frame.inner()), flows,
            name: div().relative().max_w(px(self.frame.inner())).flex().items_center().gap(px(6.)).child(self.tablet_kind(cx).unwrap_or_else(|| title.into_any_element())).children(self.cluster_drop(cx)).children(self.magic_pin(cx)).into_any_element(),
            base: base.map(small),
            switches: bases.into_iter().chain(tabs).chain(self.switches(cx)).collect(),
            facts,
            filter: self.filter_chip.clone(),
            flat: (!level_line.is_empty()).then(|| div().flex().flex_wrap().justify_end().gap(px(4.)).children(level_line).into_any_element()),
            stack: (!columns.is_empty()).then(|| div().flex().gap(px(6.)).children(columns).into_any_element()),
        }.into_any_element()
    }

    fn switches(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let f = &self.preset().filters;
        let mut out: Vec<AnyElement> = self.cluster_scope(cx).into_iter().chain(self.kind_chip(cx)).chain(self.tablet_chips(cx)).collect();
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
            // In the map search Rarity is a number as well.
            let map = self.maps.board.is_some();
            let help = if map { format!("The {}'s own colour: white, blue or yellow. How much Item Rarity it gives is the number further down.\n\n{help}", if poe2 { "waystone" } else { "map" }) } else { help };
            let word = match step { Step::Any if map => "Any colour", Step::Any => "Rarity", _ => step.label() };
            out.push(chip("rarity", ink.is_some()).relative().children(super::flash::mark("rarity-chip")).tooltip(tip(help))
                .when_some(ink, |d, ink| d.border_color(ink).text_color(ink).bg(gpui::Rgba { a: 0.12, ..ink }))
                .gap(px(5.)).child(self.orb(orb, 16.)).child(word)
                .on_click(cx.listener(move |this, _, _, cx| { this.edit(cx, |p| p.step_rarity(base && !p.item.is_unidentified)) })).into_any_element());
        }
        // Not one the site sorts by rarity: on or off.
        else if let Some(r) = f.rarity.as_ref().filter(|r| r.value == "magic") {
            out.push(chip("rarity", !r.disabled).child("Magic").on_click(cx.listener(|this, _, _, cx| {
                if let Some(r) = &mut this.preset_mut().filters.rarity { r.disabled = !r.disabled }
                this.changed(cx);
            })).into_any_element());
        }
        if let Some(k) = f.corrupted {
            let lit = k.search != CorruptedSearch::Any && !self.is_sanctified();
            let word = match k.search {
                CorruptedSearch::NotCorrupted => "Not corrupted",
                CorruptedSearch::Corrupted if k.twice => "Twice Corrupted",
                CorruptedSearch::Any if self.maps.board.is_some() => "Corrupted: any",
                _ => "Corrupted",
            };
            let red = k.search == CorruptedSearch::Corrupted;
            out.push(chip("corrupted", lit).relative().tooltip(tip(if k.twice {
                    "This item is twice corrupted. Corrupted filter: click to change: any, corrupted only (once or twice), or not corrupted."
                } else { "Corrupted filter. Click to change: any, corrupted only, or not corrupted." }))
                .when(lit, |d| d.bg(ACCENT_SOFT)).gap(px(5.))
                .when(red, |d| d.border_color(DOWN).text_color(DOWN).bg(Rgba { a: 0.12, ..DOWN }))
                .child(self.orb("Vaal Orb", 16.)).child(word)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.step_corrupted();
                    this.changed(cx);
                })).into_any_element());
        }
        out.extend(self.many_chip(cx));
        out.extend(self.odd_switches(true, cx));
        out
    }
    /// What only some items have: a copy's own base, foil, mirrored, split. `base`: with "As base".
    pub(crate) fn odd_switches(&self, base: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (f, mut out) = (&self.preset().filters, vec![]);
        // The base's price is this button as well, where there is one.
        if base && self.can_price_as_base() && !self.has_base_price() {
            out.push(chip("as-base", self.facts.base).child("As base")
                .tooltip(tip("Price it as its base: base, item level, influence, quality over 20; mods off. Click again to undo."))
                .on_click(cx.listener(|this, _, _, cx| this.price_as_base(cx))).into_any_element());
        }
        let exact = match &f.search_relaxed { Some(r) if !r.disabled => &r.search, _ => &f.search_exact };
        // A gem in the tooltip look has its Vaal form in the bar.
        if let Some(sub) = exact.sub.as_ref().filter(|_| self.gem_tip().is_none_or(|g| g.form().is_none())) {
            let name = sub.search.name.clone().or_else(|| sub.search.base_type.clone()).unwrap_or_default();
            out.push(chip("sub", !sub.disabled).child(name).on_click(cx.listener(|this, _, _, cx| {
                let f = &mut this.preset_mut().filters;
                let s = match &mut f.search_relaxed { Some(r) if !r.disabled => &mut r.search, _ => &mut f.search_exact };
                if let Some(sub) = &mut s.sub { sub.disabled = !sub.disabled }
                this.changed(cx);
            })).into_any_element());
        }
        // The tooltip look has these and "Unidentified" under Corrupted, where the game writes them.
        for (i, inf) in f.influences.iter().enumerate().filter(|_| base) {
            let name = format!("{:?}", inf.value);
            out.push(chip(("influence", i), !inf.disabled).px(px(6.)).tooltip(tip(name.clone())).child(picture(&format!("influence-{name}.png"), 18.))
                .when(f.influences.len() == 1, |d| d.child(name.clone()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let inf = &mut this.preset_mut().filters.influences[i];
                    inf.disabled = !inf.disabled;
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
            // The tooltip look has it beside Corrupted.
            let Some(s) = at.filter(|s| !s.hidden && (base || !matches!(id, "sanctified" | "unidentified"))) else { continue };
            let help = match id {
                "sanctified" => "Sanctified: on, only sanctified items. Off, any.",
                "uncatalysed" => "Only items without catalyst quality.",
                _ => "",
            };
            out.push(chip(id, s.disabled == lit_off).debug_selector(move || id.into()).child(word).when(!help.is_empty(), |d| d.tooltip(tip(help))).on_click(cx.listener(move |this, _, _, cx| {
                if id == "sanctified" { let on = !this.is_sanctified(); this.set_sanctified(on) }
                else if let Some(s) = get(&mut this.preset_mut().filters) { s.disabled = !s.disabled }
                this.changed(cx);
                if id == "unidentified" { this.unid_clicked(cx) }
            })).into_any_element());
        }
        if base && self.can_be_unidentified() {
            out.push(chip("unidentified", false).debug_selector(|| "unidentified".into()).child("Unidentified").tooltip(tip("Search for this unique unidentified, without its mods"))
                .on_click(cx.listener(|this, _, _, cx| this.as_it_drops(cx))).into_any_element());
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

    /// The Vaal Orb's or Vaal Cultivation Orb's picture (`VAAL_ORB`, `CULTIVATION_ORB`), beside a line it gave.
    pub(crate) fn gave(&self, orb: &str, line: String, size: f32) -> AnyElement {
        let mark = if orb == CULTIVATION_ORB { "cultivated-line" } else { "vaal-line" };
        self.names_item(div().marked(SharedString::from(format!("{mark}-{line}"))).flex_none().size(px(size)).child(self.orb(orb, size)), orb).into_any_element()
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
        let least = self.kit.maps.bulk_least();
        Some(div().flex().flex_wrap().items_center().gap(px(4.)).pt(px(8.))
            .child(glowing(glow, woke_ui::widgets::bevel("search").min_w(px(80.)).h(look::tall(26.)).label(LG).bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).child("Search")
                .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_search(*on, cx)))
                .on_click(cx.listener(|this, _, _, cx| { this.on_search = false; this.submit(cx) }))))
            .when(!self.by_exchange(), |d| d.child(woke_ui::widgets::bevel("bulk").h(look::tall(26.)).child("Search bulk")
                .debug_selector(|| "bulk".into()).pr(px(3.)).tooltip(tip(super::listing_words::bulk_search(least)))
                .child(div().placed("bulk-least").debug_selector(|| "bulk-least".into()).flex().items_center().justify_center().h(look::tall(18.)).min_w(look::tall(28.)).px(px(4.)).num(SM).text_color(ACCENT).bg(c(0x0f0b07)).border_1().border_color(LINE_STRONG).rounded(px(2.))
                    .cursor(woke_ui::cursors::NUMBER).child(format!("{least}+"))
                    .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, e, _, cx| this.press(super::numbers::NumberBox::Bulk, e, cx))))
                .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| this.wheel_bulk(e, cx)))
                .on_click(cx.listener(|this, _, _, cx| this.search(true, false, cx)))))
            .when_some(matched, |d, (fit, loaded, total)| d.child(div().placed("matched").min_w_0().truncate().mx(px(4.)).num(SM).text_color(INFO).flex().gap(px(4.))
                .tooltip(tip(format!("The cheapest that fit, out of the {loaded} loaded. No new search. The search found {total}.")))
                .child(div().text_color(DIM).child("Matched")).child(format!("{fit} of {loaded} here"))))
            .children(exchange)
            .when(!self.by_exchange(), |d| d.child(div().flex_1()).child(self.trade_button(cx)))
            .into_any_element())
    }
}

/// The button to press next: its glow comes and goes, slowly enough to cost next to nothing.
/// It lies behind the button, which stays the same one as the glow starts and stops.
pub(crate) fn glowing(on: bool, button: gpui::Stateful<gpui::Div>) -> gpui::Div {
    let pulse = gpui::Animation::new(std::time::Duration::from_millis(1600)).repeat().with_max_fps(12.);
    div().relative().flex().flex_none().when(on, |d| d.child(div().absolute().inset_0().rounded(px(2.)).with_animation("glow", pulse, |d, t| {
        let far = gpui::ease_in_out(1. - (2. * t - 1.).abs());
        d.shadow(vec![shadow(0., 0., 0., 1., ACCENT, false), shadow(0., 0., 10. - 6. * far, 2. - 2. * far, Rgba { a: 0.55 - 0.25 * far, ..ACCENT }, false)])
    }))).child(button)
}
