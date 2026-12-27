//! Magic items: whether a check starts on the base type or on its category
//! (FilterName.vue's name, magic-base-menu.ts). A click on the name switches
//! and, per group, is remembered; its right-click menu sets every group.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::Panel;
use gpui::{AnyElement, App, Context, Pixels, Point, anchored, deferred, div, prelude::*, px};
use std::rc::Rc;
use woke_core::data::Namespace;
use woke_price::filters::magic_base::MagicBase;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip};

/// Saves the choice and the ticked groups in the player's settings.
pub type KeepMagicBase = Rc<dyn Fn(&MagicBase, &[String], &mut App)>;

/// Each group: its name, bases to draw it with (the first the game has), and a sign without one.
const GROUPS: [(&str, &str, &[&str], char); 10] = [
    ("weapons", "Weapons", &["Crude Bow"], '\u{f66d}'),
    ("body", "Body armours", &["Plate Vest", "Rusted Cuirass"], '\u{f553}'),
    ("helmets", "Helmets", &["Iron Hat", "Rusted Greathelm"], '\u{f807}'),
    ("gloves", "Gloves", &["Iron Gauntlets", "Stocky Mitts"], '\u{f7b5}'),
    ("boots", "Boots", &["Iron Greaves"], '\u{f54b}'),
    ("offhand", "Shields, foci, quivers", &["Splintered Tower Shield"], '\u{f3ed}'),
    ("rings", "Rings", &["Iron Ring"], '\u{f70b}'),
    ("amulets", "Amulets", &["Jade Amulet"], '\u{f3a5}'),
    ("belts", "Belts", &["Heavy Belt"], '\u{f7a4}'),
    ("jewels", "Jewels", &["Cobalt Jewel", "Sapphire"], '\u{f3a5}'),
];

pub(crate) const BASE_ITEM: &str = "filters.preset_base_item";
/// What the name searches: any item of its kind, its base only, or it as a base to craft on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Scope { Any, Own, Base }

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Mode { Never, Group, Always }
fn mode_of(m: &MagicBase) -> Mode { match m { MagicBase::Never => Mode::Never, MagicBase::Groups(_) => Mode::Group, MagicBase::Always => Mode::Always } }

impl Panel {
    /// Where the choice is saved. Without it, it lasts until the app closes.
    pub fn with_magic_base(mut self, keep: KeepMagicBase) -> Panel {
        self.keep_magic = Some(keep);
        self
    }
    /// The group of a magic item that starts on its category or base by choice.
    fn magic_group(&self) -> Option<String> { self.preset().filters.search_relaxed.as_ref()?.magic_group.clone() }
    pub(crate) fn magic_mode(&self) -> Mode { mode_of(&self.kit.player().magic_base) }
    fn starts_on_base(&self, group: &str) -> bool {
        match self.kit.player().magic_base { MagicBase::Never => false, MagicBase::Always => true, MagicBase::Groups(g) => g.iter().any(|x| x == group) }
    }

    /// The searches the name steps through, and the one it is on. Not a pair of
    /// tabs any more: the base search is the last step (Guy's pick, 25 December 2026).
    pub(crate) fn scopes(&self) -> Vec<Scope> {
        let kinds = self.presets.presets.iter().find(|p| p.id != BASE_ITEM).is_some_and(|p| p.filters.search_relaxed.is_some());
        [(Scope::Any, kinds), (Scope::Own, true), (Scope::Base, self.has_base_search())].into_iter().filter(|s| s.1).map(|s| s.0).collect()
    }
    pub(crate) fn has_base_search(&self) -> bool { self.presets.presets.iter().any(|p| p.id == BASE_ITEM) }
    pub(crate) fn scope(&self) -> Scope {
        if self.presets.active == BASE_ITEM { return Scope::Base }
        if self.preset().filters.search_relaxed.as_ref().is_some_and(|r| !r.disabled) { Scope::Any } else { Scope::Own }
    }
    fn next_scope(&self) -> Scope {
        let all = self.scopes();
        let at = all.iter().position(|s| *s == self.scope()).unwrap_or(0);
        all[(at + 1) % all.len()]
    }
    /// The name's tooltip: what is searched, what a click does, and the menu.
    pub(crate) fn scope_help(&self) -> String {
        let now = match self.scope() {
            Scope::Any => "Searching by its mods, on any item of this kind.",
            Scope::Own => "Searching by its mods, on this base only.",
            Scope::Base => "Searching it as a base to craft on: this base and item level.",
        };
        let next = self.next_scope();
        let click = match next {
            Scope::Any => "Click: by its mods, on any item of this kind",
            Scope::Own => "Click: only this base",
            Scope::Base => "Click: price it as a base to craft on",
        };
        // What a magic item starts on is only about the first two.
        match self.magic_group().filter(|_| next != Scope::Base) {
            None if self.magic_group().is_none() => format!("{now}\n{click}."),
            None => format!("{now}\n{click}.\nRight-click: when magic items use the base type."),
            Some(_) if self.magic_mode() == Mode::Group => format!("{now}\n{click}, and remember it for magic items like this.\nRight-click: when magic items use the base type."),
            Some(_) => format!("{now}\n{click} (this check only).\nRight-click: when magic items use the base type."),
        }
    }
    /// A click on the name: the next of its searches.
    pub(crate) fn step_scope(&mut self, cx: &mut Context<Self>) {
        match self.next_scope() {
            Scope::Base => self.switch_preset(BASE_ITEM, cx),
            to => {
                let Some(id) = self.presets.presets.iter().map(|p| p.id).find(|id| *id != BASE_ITEM) else { return };
                self.switch_preset(id, cx);
                if self.scope() != to { self.swap_scope(cx) }
            }
        }
    }
    /// This kind of item, or its base only. Remembered for a magic item's group.
    pub(crate) fn swap_scope(&mut self, cx: &mut Context<Self>) {
        let Some(r) = &mut self.preset_mut().filters.search_relaxed else { return };
        r.disabled = !r.disabled;
        let (on, group) = (r.disabled, r.magic_group.clone());
        if let Some(g) = group.filter(|_| self.magic_mode() == Mode::Group) { self.tick_magic_group(&g, on, cx) }
        self.changed(cx);
    }
    /// "Remembered: ...": it started on its base by the choice.
    pub(crate) fn magic_pin(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let group = self.magic_group()?;
        if !self.preset().filters.search_relaxed.as_ref()?.disabled || !self.starts_on_base(&group) { return None }
        let why = if self.magic_mode() == Mode::Always { "Magic items always use their base type.\nClick to change." } else { "Remembered: magic items like this use their base type.\nClick to change." };
        Some(div().placed("magic-pin").flex_none().size(px(22.)).flex().items_center().justify_center().border_1().border_color(LINE_SOFT).rounded(px(2.)).text_color(ACCENT).cursor_pointer().hover(|s| s.text_color(FG))
            .child(icon('\u{f08d}', px(10.))).tooltip(tip(why)).on_click(cx.listener(|this, e: &gpui::ClickEvent, _, cx| this.open_magic_menu(e.position(), cx))).into_any_element())
    }
    pub(crate) fn open_magic_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.magic_group().is_some() { self.magic_menu = Some(at); cx.notify() }
    }

    fn keep_magic(&mut self, choice: MagicBase, groups: Vec<String>, cx: &mut Context<Self>) {
        // At once for the next check; the settings follow.
        let mut player = self.kit.player();
        (player.magic_base, player.magic_groups) = (choice.clone(), groups.clone());
        self.kit.set_player(player);
        if let Some(keep) = self.keep_magic.clone() { cx.defer(move |cx| keep(&choice, &groups, cx)) }
    }
    fn tick_magic_group(&mut self, group: &str, on: bool, cx: &mut Context<Self>) {
        let mut groups = self.kit.player().magic_groups;
        groups.retain(|g| g != group);
        if on { groups.push(group.into()) }
        self.keep_magic(MagicBase::Groups(groups.clone()), groups, cx);
    }
    pub(crate) fn pick_magic_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        let groups = self.kit.player().magic_groups;
        let choice = match mode { Mode::Never => MagicBase::Never, Mode::Always => MagicBase::Always, Mode::Group => MagicBase::Groups(groups.clone()) };
        self.keep_magic(choice, groups, cx);
        self.follow_magic(cx);
    }
    pub(crate) fn pick_magic_group(&mut self, group: &str, cx: &mut Context<Self>) {
        if self.magic_mode() != Mode::Group { return }
        let on = !self.kit.player().magic_groups.iter().any(|g| g == group);
        self.tick_magic_group(group, on, cx);
        self.follow_magic(cx);
    }
    /// The check on screen goes by the choice just made.
    fn follow_magic(&mut self, cx: &mut Context<Self>) {
        self.magic_menu = None;
        if let Some(g) = self.magic_group() {
            let on = self.starts_on_base(&g);
            if let Some(r) = &mut self.preset_mut().filters.search_relaxed { r.disabled = on }
        }
        self.changed(cx);
    }

    pub(crate) fn magic_menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let at = self.magic_menu?;
        let (now, own) = (self.magic_mode(), self.magic_group());
        let ticked = self.kit.player().magic_groups;
        let head = |words: &'static str, first: bool| div().px(px(8.)).pt(px(7.)).pb(px(3.)).label(MD).text_color(GOLD).when(!first, |d| d.mt(px(3.)).border_t_1().border_color(LINE)).child(words);
        let square = |on: bool| div().relative().flex_none().size(px(22.)).flex().items_center().justify_center().rounded(px(2.)).border_1()
            .bg(if on { ACCENT_SOFT } else { c(0x120e09) }).border_color(if on { FRAME_HI } else { ca(0x6b5636, 0.55) }).text_color(if on { GOLD_HI } else { GOLD });
        // Its own sign or picture stays when it's on, with a small tick on the corner.
        let tick = || div().absolute().right(px(-4.)).bottom(px(-4.)).p(px(1.)).rounded(px(2.)).bg(c(0x0a0806)).text_color(GOLD_HI).child(icon('\u{f00c}', px(8.)));
        let line = |id: (&'static str, usize)| div().placed(id).flex().flex_none().items_center().gap(px(9.)).min_h(look::row_height()).pl(px(6.)).pr(px(8.)).rounded(px(2.));
        let modes = [
            (Mode::Never, '\u{f5fd}', "Never: any item of the category", "Magic items always open on their category, e.g. any Helmet. The name click still switches one check."),
            (Mode::Group, '\u{f0ae}', "Per group: the ones ticked below", "Each group remembers its own choice. Clicking an item's name ticks or unticks its group."),
            (Mode::Always, '\u{f08d}', "Always: this exact base type", "Magic items always open on their own base type, e.g. Jade Tiara."),
        ].into_iter().enumerate().map(|(i, (mode, sign, words, help))| {
            let on = now == mode;
            line(("magic-mode", i)).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).child(square(on).child(icon(sign, px(11.))).when(on, |d| d.child(tick()))).child(words).tooltip(tip(help))
                .on_click(cx.listener(move |this, _, _, cx| this.pick_magic_mode(mode, cx)))
        }).collect::<Vec<_>>();
        let per_group = now == Mode::Group;
        let groups = GROUPS.into_iter().enumerate().map(|(i, (id, name, bases, sign))| {
            let on = ticked.iter().any(|g| g == id);
            let art = bases.iter().find_map(|b| self.data.items_by_ref(Namespace::Item, b).and_then(|l| l.first().map(|i| i.icon.clone())));
            let mark = match art { Some(a) => item_picture(&a, 18.), None => icon(sign, px(11.)).into_any_element() };
            line(("magic-group", i)).child(square(on).child(mark).when(on, |d| d.child(tick()))).child(if own.as_deref() == Some(id) { format!("{name} (this item)") } else { name.into() })
                .map(|d| if per_group { d.cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).on_click(cx.listener(move |this, _, _, cx| this.pick_magic_group(id, cx))) } else { d.opacity(0.4) })
        }).collect::<Vec<_>>();
        Some(deferred(anchored().position(at).snap_to_window_with_margin(px(8.)).child(self.frame.reaches(woke_ui::parts::moves::menu("menu comes", 
            woke_ui::widgets::on_sheet(div().placed("magic-menu").occlude().min_w(px(260.)).max_h(px(620.)).overflow_y_scroll().p(px(4.)).flex().flex_col()
                .body(MD).text_color(FG)
                .child(head("Magic items: use base type?", true)).children(modes)
                .child(head(if per_group { "Use base type for" } else { "Use base type for (Per group only)" }, false)).children(groups)).shuts_beside(cx, |this, _| this.magic_menu.take().is_some()))))).with_priority(10).into_any_element())
    }
}
