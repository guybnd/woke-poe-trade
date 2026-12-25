//! The Gear tab (EquipmentTab.vue): its rail, and the page picked on it.
use woke_ui::places::Placed as _;
use super::{PageCx, flasks, gear_ranks, gear_rares};
use crate::look::*;
use crate::nav::Gear;
use crate::parts::bits::NONE;
use crate::parts::item::picture_or;
use gpui::{AnyView, App, Context, Window, div, prelude::*, px};
use std::collections::HashMap;
use woke_loot::Ctx;
use woke_loot::weight_settings::{FlaskSet, Weights};

const ONE: [(Gear, &str, &str, char); 4] = [(Gear::Rares, "Rare gear", "Vaal Regalia", '\u{f553}'), (Gear::Ranks, "Base ranks", "Armourer's Scrap", '\u{e561}'), (Gear::Flasks, "Flasks", "Quicksilver Flask", '\u{f0c3}'), (Gear::Tinctures, "Tinctures", "Prismatic Tincture", '\u{f492}')];
const TWO: [(Gear, &str, &str, char); 4] = [(Gear::Rares, "Rare gear", "Vaal Cuirass", '\u{f553}'), (Gear::Ranks, "Base ranks", "Armourer's Scrap", '\u{e561}'), (Gear::Charms, "Charms", "Silver Charm", '\u{f492}'), (Gear::LifeMana, "Life and mana flasks", "Ultimate Life Flask", '\u{f0c3}')];

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |_, _, cx| cx.notify()).detach();
        cx.observe(&p.nav, |_, _, cx| cx.notify()).detach();
        GearTab { p, pages: HashMap::new() }
    }).into()
}
struct GearTab { p: PageCx, pages: HashMap<Gear, AnyView> }

/// Changes the gear settings, with the game's tables at hand.
pub(super) fn change(p: &PageCx, cx: &mut App, f: impl FnOnce(&Ctx, &mut Weights)) {
    p.filter.update(cx, |x, cx| {
        let mut w = x.cfg.presets.weights.clone();
        let Some(c) = x.ctx() else { return };
        f(&c, &mut w);
        x.edit(cx, |c| c.presets.weights = w);
    })
}

impl Render for GearTab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.p.nav.read(cx).gear;
        if !self.pages.contains_key(&now) {
            let v = match now {
                Gear::Rares => gear_rares::view(&self.p, window, cx),
                Gear::Ranks => gear_ranks::view(&self.p, window, cx),
                Gear::Flasks => flasks::page(&self.p, FlaskSet::Flasks, cx),
                Gear::Tinctures => flasks::page(&self.p, FlaskSet::Tinctures, cx),
                Gear::Charms => flasks::page(&self.p, FlaskSet::Charms, cx),
                Gear::LifeMana => flasks::page(&self.p, FlaskSet::LifeMana, cx),
            };
            self.pages.insert(now, v);
        }
        let f = self.p.filter.read(cx);
        let presets = &f.cfg.presets;
        let moved = crate::base_ranks::moved_count(&presets.gear, &presets.weights);
        let rail = div().placed("gear-rail").flex().flex_col().flex_none().w(px(176.)).h_full().overflow_y_scroll().gap(px(2.)).p(px(6.)).border_r_1().border_color(LINE)
            .children(if f.poe2() { &TWO } else { &ONE }.iter().map(|(page, name, art, sign)| {
                let (lit, nav, page) = (*page == now, self.p.nav.clone(), *page);
                let state = if page != Gear::Ranks { if presets.weights.on { "On" } else { "Off" }.to_string() } else if moved > 0 { format!("{moved} moved") } else { String::new() };
                div().placed(*name).flex().flex_none().items_center().gap(px(7.)).px(px(7.)).py(px(4.)).border_1().rounded(px(2.)).cursor_pointer().body(SM).border_color(if lit { ACCENT } else { NONE }).when(lit, |d| d.bg(PANEL_2)).hover(|s| s.bg(PANEL_2))
                    .child(picture_or(f, art, 18., *sign)).child(div().flex_1().min_w_0().truncate().child(*name)).child(div().text_size(XS).text_color(DIM).child(state))
                    .on_click(move |_, _, cx| nav.update(cx, |n, cx| n.pick_gear(page, cx)))
            }));
        div().flex().size_full().min_h_0().child(rail).child(div().flex_1().min_w_0().h_full().child(self.pages[&now].clone()))
    }
}
