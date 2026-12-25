//! The Loot tab's page list (LootTab.vue).
use woke_ui::places::Placed as _;
use crate::nav::{Loot, Nav, Tab};
use crate::pages::PageCx;
use crate::parts::reach::ByKey;
use crate::parts::bits::{NONE};
use crate::parts::item::picture_or;
use gpui::{AnyElement, App, div, prelude::*, px};
use woke_loot::cats::{Kind, Mode};
use crate::look::*;
use woke_ui::widgets::tip;

struct Line { page: Loot, name: &'static str, art: &'static str, sign: char }
/// What stands for its picture until that is in.
const fn l(page: Loot, name: &'static str, art: &'static str) -> Line {
    let sign = match page {
        Loot::Priced(Kind::Currency | Kind::Gold) => '\u{f51e}', Loot::Priced(Kind::Fragments) => '\u{f12e}', Loot::Priced(Kind::Cards) => '\u{f24d}', Loot::Priced(Kind::League) => '\u{f02d}',
        Loot::Priced(Kind::Uniques | Kind::Gems) => '\u{f3a5}', Loot::Priced(Kind::Jewels) => '\u{f111}', Loot::Priced(Kind::Maps) => '\u{f279}', Loot::Priced(Kind::Flasks) | Loot::Recipes => '\u{f0c3}',
        Loot::Chancing => '\u{f522}', Loot::Levelling => '\u{f4d8}', _ => '\u{f02b}',
    };
    Line { page, name, art, sign }
}
const fn i(page: Loot, name: &'static str, sign: char) -> Line { Line { page, name, art: "", sign } }
type Group = (&'static str, &'static [Line]);
const TOP: [Line; 2] = [i(Loot::OwnRules, "Your rules", '\u{f1de}'), i(Loot::AlwaysOn, "Always on", '\u{f08d}')];
const ONE: [Group; 4] = [
    ("", &TOP),
    ("Currency & drops", &[l(Loot::Priced(Kind::Currency), "Currency", "Chaos Orb"), l(Loot::Priced(Kind::Gold), "Gold", "/images/gold.png"), l(Loot::Priced(Kind::Fragments), "Fragments", "Fragment of the Phoenix"),
        l(Loot::Priced(Kind::Cards), "Divination cards", "The Doctor"), l(Loot::Priced(Kind::League), "League items", "Expedition Logbook")]),
    ("Uniques, gems, maps", &[l(Loot::Priced(Kind::Uniques), "Uniques", "Headhunter"), l(Loot::Chancing, "Chancing bases", "Orb of Chance"), l(Loot::Priced(Kind::Gems), "Gems", "Enlighten Support"),
        i(Loot::Priced(Kind::Maps), "Maps", '\u{f279}'), l(Loot::Priced(Kind::Jewels), "Jewels", "Large Cluster Jewel")]),
    ("Other", &[l(Loot::Priced(Kind::Flasks), "Life & mana flasks", "Divine Life Flask"), l(Loot::Recipes, "Recipes", "Chromatic Orb"), l(Loot::Levelling, "Levelling & build", "Scroll of Wisdom")]),
];
const TWO: [Group; 4] = [
    ("", &TOP),
    ("Currency & drops", &[l(Loot::Priced(Kind::Currency), "Currency", "Divine Orb"), l(Loot::Priced(Kind::Gold), "Gold", "/images/gold.png"), l(Loot::Priced(Kind::Fragments), "Fragments", "Simulacrum"), l(Loot::Priced(Kind::League), "Sanctum relics", "Urn Relic")]),
    ("Uniques, gems, jewels", &[l(Loot::Priced(Kind::Uniques), "Uniques", "Headhunter"), l(Loot::Chancing, "Chancing bases", "Orb of Chance"), l(Loot::Priced(Kind::Gems), "Uncut gems", "Gemcutter's Prism"), l(Loot::Priced(Kind::Jewels), "Jewels", "Timeless Jewel"), i(Loot::Waystones, "Waystones", '\u{f279}')]),
    ("Other", &[i(Loot::Charms, "Charms", '\u{f3ed}'), i(Loot::Flasks, "Life & mana flasks", '\u{f0c3}'), l(Loot::Levelling, "Levelling & build", "Scroll of Wisdom")]),
];
fn lines(poe2: bool) -> &'static [Group; 4] { if poe2 { &TWO } else { &ONE } }
pub fn name_of(tab: Tab, page: Loot, poe2: bool) -> &'static str {
    match tab {
        Tab::Loot => lines(poe2).iter().flat_map(|g| g.1).find(|l| l.page == page).map_or("Loot", |l| l.name),
        Tab::Gear => "Gear", Tab::Style => "Style", Tab::Prices => "Price updates", Tab::Preview => "Preview", Tab::Legend => "Legend", Tab::History => "History",
    }
}

pub fn rail(p: &PageCx, cx: &App) -> AnyElement {
    let (f, nav) = (p.filter.read(cx), p.nav.read(cx));
    let (poe2, now) = (f.poe2(), nav.loot);
    let c = f.currency();
    // Every section of a priced page on Hide, or its own switch off.
    let off = |page: Loot| match page {
        Loot::Priced(k) => !c.on || woke_loot::cats::Cat::ALL.iter().filter(|x| x.kind() == k && x.as_str().ends_with('2') == poe2).all(|x| c.mode(*x) == Mode::Off) && k != Kind::Gold,
        Loot::Chancing => !f.cfg.presets.chancing.on,
        _ => false,
    };
    let row = |l: &'static Line| {
        let (lit, off, nav) = (l.page == now, off(l.page), p.nav.clone());
        let rules = f.cfg.rules.len();
        let state = match l.page { Loot::OwnRules if rules > 0 => rules.to_string(), Loot::AlwaysOn if f.all_mine() > 0 => f.all_mine().to_string(), _ if off => "Off".into(), _ => String::new() };
        div().placed(l.name).flex().flex_none().items_center().gap(px(7.)).px(px(7.)).py(px(4.)).border_1().rounded(px(2.)).cursor_pointer().reach().body(SM)
            .border_color(if lit { ACCENT } else { NONE }).when(lit, |d| d.bg(PANEL_2)).hover(|s| s.bg(PANEL_2))
            .child(if l.art.is_empty() { div().w(px(18.)).flex().justify_center().text_color(GOLD).child(icon(l.sign, SM)).into_any_element() } else { picture_or(f, l.art, 18., l.sign) })
            .child(div().flex_1().min_w_0().truncate().when(off, |d| d.opacity(0.55)).child(l.name)).child(div().text_size(XS).text_color(DIM).child(state))
            .on_click(move |_, _, cx| nav.update(cx, |n: &mut Nav, cx| n.pick(l.page, cx)))
    };
    let back = nav.behind().0.map(|page| {
        let (name, nav) = (name_of(Tab::Loot, page, poe2), p.nav.clone());
        div().placed("back").flex().items_center().gap(px(6.)).px(px(7.)).py(px(4.)).body(SM).text_color(GOLD).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).tooltip(tip(format!("Back to {name} (mouse back button)")))
            .child(icon('\u{f060}', XS)).child(name).on_click(move |_, _, cx| nav.update(cx, |n, cx| n.back(cx)))
    });
    div().placed("rail").flex().flex_col().flex_none().w(px(176.)).h_full().overflow_y_scroll().gap(px(2.)).p(px(6.)).border_r_1().border_color(LINE).children(back)
        .children(lines(poe2).iter().flat_map(|g| {
            let head = (!g.0.is_empty()).then(|| div().px(px(7.)).pt(px(8.)).pb(px(2.)).body(XS).text_color(FAINT).child(g.0.to_uppercase()).into_any_element());
            head.into_iter().chain(g.1.iter().map(|l| row(l).into_any_element())).collect::<Vec<_>>()
        })).into_any_element()
}
