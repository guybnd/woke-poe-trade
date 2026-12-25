//! Items worth vendoring for currency, and the chaos recipe (RecipesTab.vue).
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::look::*;
use crate::parts::bits::{NAME, NONE, Spot, css, square_chip, info, toggle};
use crate::parts::item::{name_tip, picture};
use crate::parts::label::label;
use crate::parts::on;
use crate::parts::reach::ByKey as _;
use crate::parts::popup::{Entry, item, menu, opener};
use gpui::{AnyElement, AnyView, App, Context, Window, div, prelude::*, px};
use woke_loot::Str;
use woke_loot::cats::Cat;
use woke_loot::currency::{Currency, STEP_NAMES};
use woke_loot::look::full;
use woke_loot::style::Patch;
use woke_loot::loot::{RECIPES, Recipe};
use woke_loot::presets::SLOTS;
use woke_ui::widgets::tip;

const INFO_: &str = "Items worth vendoring for currency, shown in maps (area level 68+).\n- By price: the step the reward's price reaches, like that currency's own.\n- Pick a step to set it by hand. Off leaves the item to the filter's plain rules.\n- Equipment and the valuable rules come first, so a recipe never makes a better item quieter.\n- While levelling, the presets (6 sockets, vendor quality) still decide.";

const WAITS: &str = "By price: waiting for prices";
const BY_PRICE: &str = "By price: the step its reward's price reaches";
/// The button that opens a recipe's steps (WDropChip), in its step's own look.
fn step_button(id: impl Into<gpui::ElementId>, look: Option<Patch>) -> gpui::Stateful<gpui::Div> {
    let d = div().placed(id).relative().flex().flex_none().items_center().gap(px(6.)).h(woke_ui::look::tall(22.)).px(px(9.)).rounded(px(2.)).border_1().shadow(vec![shadow(0., 0., 0., 1., c(0), false)]).label(MD).spaced(0.03).whitespace_nowrap().cursor_pointer().reach();
    match look {
        Some(l) => d.text_color(l.text.as_ref().map_or(FG, css)).bg(l.background.as_ref().map_or(c(0x211a12), css)).border_color(l.border.as_ref().and_then(|b| b.as_ref()).map_or(NONE, css)),
        None => d.text_color(c(0xe6c98a)).bg(vertical(c(0x211a12), c(0x16110c))).border_color(c(0x6a5030)).hover(|s| s.text_color(c(0xf2d38c)).border_color(c(0xa07a44))),
    }
}
struct Page { p: PageCx }
pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| { cx.observe(&p.filter, |_, _, cx| cx.notify()).detach(); Page { p } }).into()
}
/// "20 Orbs of Fusing".
fn gives(r: &Recipe) -> String {
    match r.id { "link6" => "20 Orbs of Fusing".into(), "six" => "7 Jeweller's Orbs".into(), _ => r.gives.into() }
}
fn picked(c: &Currency, id: &str) -> Option<u8> { c.switch(&format!("rc{id}")).filter(|v| v.fract() == 0. && (0. ..=5.).contains(v)).map(|v| v as u8) }
fn set_step(c: &mut Currency, id: &str, step: Option<u8>) {
    let key = format!("rc{id}");
    c.cat_mode.shift_remove(key.as_str());
    if let Some(s) = step { c.cat_mode.insert(Str::from(key), s.into()); }
}

impl Page {
    fn row(&self, i: usize, r: &'static Recipe, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let c = f.currency();
        let own = picked(c, r.id);
        let (priced, worth) = f.built.as_ref().and_then(|b| b.recipes.get(i).copied()).unwrap_or_default();
        // A pick shows at once, before its build lands.
        let step = own.unwrap_or(priced);
        let by_price = if own.is_none() { if step > 0 { format!("By price · {}", STEP_NAMES[step as usize]) } else { "By price · Off".into() } } else { "By price".into() };
        let ink = |s: u8| full(s, Cat::Other, c, None, None, false);
        let inks: Vec<gpui::Rgba> = (1..=4).map(|s| ink(s).text.as_ref().map_or(FG, css)).collect();
        let (sign, words) = match own { None => ('\u{f51e}', by_price.clone()), Some(0) => ('\u{f070}', "Off".into()), Some(s) => ('\u{f08d}', STEP_NAMES[s as usize].to_string()) };
        let says = match own { Some(0) => r.name.to_string(), Some(s) => format!("Always {}, whatever the price", STEP_NAMES[s as usize]), None => (if worth.is_none() { WAITS } else { BY_PRICE }).into() };
        let spot = Spot::default();
        let filter = self.p.filter.clone();
        let title = if worth.is_none() { WAITS } else { BY_PRICE };
        let open = opener(&spot, &self.p.popups, format!("recipe-{}", r.id), move |pop| {
            let go = |s: Option<u8>| { let filter = filter.clone(); on(move |(), _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| set_step(c, r.id, s)))) };
            let mut all: Vec<Entry> = vec![item(by_price.clone(), go(None)).sign('\u{f51e}').title(title).checked(own.is_none()).into(), item("Off", go(Some(0))).sign('\u{f070}').checked(own == Some(0)).into()];
            all.extend((1..=4u8).map(|s| Entry::from(item(STEP_NAMES[s as usize], go(Some(s))).sign('\u{f08d}').ink(inks[s as usize - 1]).title(format!("Always {}, whatever the price", STEP_NAMES[s as usize])).checked(own == Some(s)))));
            menu(pop, all)
        });
        let look = (step > 0).then(|| div().flex().child(label(r.name, &ink(step), 0.7, false)));
        div().flex().flex_none().items_center().gap(px(10.)).px(px(10.)).py(px(4.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2)
            .child(picture(f, r.gives, 18.)).child(div().flex_none().min_w(px(110.)).body(SM).text_color(NAME).child(r.name))
            .child(div().flex().min_w(px(115.)).body(XS).text_color(DIM).child(div().pr(px(4.)).child("→")).child(div().placed(("gives", i)).child(gives(r)).tooltip(name_tip(&self.p.filter, r.gives, "currency", None)))
                .children(worth.map(|w| div().child(format!(" · {}", f.rates().text(w, None))))))
            .child(div().flex_1()).children(look)
            .child(step_button(("step", i), (step > 0).then(|| ink(step))).child(spot.mark()).child(icon(sign, px(11.))).child(words).child(icon('\u{f0d7}', px(10.)).opacity(0.7)).tooltip(tip(says)).on_click(open))
            .into_any_element()
    }
    fn chaos(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = &self.p.filter.read(cx).cfg.presets.chaos_recipe;
        let filter = self.p.filter.clone();
        let set = on(move |v, _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit(cx, |c| c.presets.chaos_recipe.on = v)));
        let slots = SLOTS.iter().map(|(key, name, _, rgb)| {
            let lit = c.slots.iter().any(|s| s == *key);
            let filter = self.p.filter.clone();
            let title = if lit { format!("Stop showing {name} (that slot is full)") } else { format!("Show {name} again") };
            let shown: String = name.chars().enumerate().map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c }).collect();
            square_chip(*key, lit).child(div().size(px(8.)).rounded(px(2.)).bg(gpui::Rgba { r: (rgb[0] / 255.) as f32, g: (rgb[1] / 255.) as f32, b: (rgb[2] / 255.) as f32, a: 1. })).child(shown)
                .tooltip(tip(title)).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.edit(cx, |c| {
                    let s = &mut c.presets.chaos_recipe.slots;
                    match s.iter().position(|x| x == *key) { Some(i) => { s.remove(i); } None => s.push(Str::from(*key)) }
                })))
        }).collect::<Vec<_>>();
        div().flex().flex_col().flex_none().gap(px(6.)).mt(px(6.)).px(px(10.)).py(px(8.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2)
            .child(div().flex().items_center().gap(px(8.)).child(toggle("chaos", c.on, "Chaos recipe: unidentified item level 60-74 rares", set)).child(info("chaos-info", "One colour per slot. Click a slot to drop it once you have enough.")))
            .child(div().flex().flex_wrap().gap(px(6.)).children(slots)).into_any_element()
    }
}
impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.p.filter.read(cx);
        let c = f.currency();
        let is_on = c.on;
        let shows = RECIPES.iter().enumerate().filter(|(i, r)| picked(c, r.id).or_else(|| Some(f.built.as_ref()?.recipes.get(*i)?.0)).is_some_and(|s| s > 0)).count();
        let note = if is_on { format!("{shows} of {} recipes show in maps.", RECIPES.len()) } else { "Off: presets and the filter's plain rules decide recipe items.".into() };
        let filter = self.p.filter.clone();
        let set = on(move |v, _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| c.on = v)));
        let rows: Vec<_> = RECIPES.iter().enumerate().map(|(i, r)| self.row(i, r, cx)).collect();
        div().placed("recipes").flex().flex_col().size_full().overflow_y_scroll().gap(px(6.)).px(px(12.)).py(px(10.))
            .child(div().flex().flex_none().items_center().gap(px(8.)).mb(px(4.)).child(toggle("on", is_on, "Prices decide endgame loot", set))
                .child(div().px(px(4.)).border_1().border_color(LINE).rounded(px(2.)).body(XS).text_color(DIM).child("Beta")).child(info("info", INFO_)))
            .children(rows).child(div().body(SM).text_color(DIM).child(note)).child(self.chaos(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_step_picked_and_let_go() {
        let mut c = Currency::defaults(woke_loot::tuning::Game::Poe1);
        assert_eq!(picked(&c, "rgb"), None);
        set_step(&mut c, "rgb", Some(0));
        assert_eq!(picked(&c, "rgb"), Some(0));
        set_step(&mut c, "rgb", Some(3));
        assert_eq!(c.switch("rcrgb"), Some(3.));
        set_step(&mut c, "rgb", None);
        assert!(c.cat_mode.is_empty());
    }
}
