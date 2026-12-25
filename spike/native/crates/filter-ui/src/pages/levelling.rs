//! Levelling and your build (LevellingTab.vue, BuildSection.vue). A build of
//! yours in use adds the rows of its own rules.
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::build_art::{self, HANDS};
use crate::look::*;
use crate::parts::bits::{info, toggle};
use crate::parts::label::{extras, label};
use crate::parts::item::{name_tip, picture};
use crate::parts::popup::{Entry, item, menu};
use crate::parts::{On, bits::Spot, on};
use crate::nav::Focus;
use gpui::{AnyElement, AnyView, App, Context, ScrollHandle, SharedString, WeakEntity, Window, canvas, div, point, prelude::*, px, relative};
use woke_loot::build_rules::{self, BuildInput, Switches, weapon_classes};
use woke_loot::doc::Visibility;
use woke_loot::style;
use woke_loot::currency::Currency;
use woke_loot::levelling as lv;
use woke_loot::levelling_gear::{Build, off_hands, template, toggle_off_hand};
use woke_loot::presets::Archetype;
use woke_loot::{Ctx, Str};
use woke_ui::widgets::{chip, item_picture, tip};

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |_, _, cx| cx.notify()).detach();
        cx.observe(&p.nav, |this: &mut Levelling, _, cx| this.heard(cx)).detach();
        let mut out = Levelling { p, scroll: ScrollHandle::new(), lit: None, bring: false, me: cx.weak_entity() };
        out.heard(cx);
        out
    }).into()
}
struct Levelling { p: PageCx, scroll: ScrollHandle, /** The tile a rule brought you to, and whether it still has to come in sight. */ lit: Option<Str>, bring: bool, me: WeakEntity<Levelling> }
const ARMOUR: &str = "armour";
/// Where Go to rule lands for an item of this class (levelling-spot.ts): its
/// weapon's tile, its off-hand's, or the armour box. Others stay at the page's top.
pub fn tile_of(f: &crate::Filter, class: &str) -> Option<Focus> {
    let c = f.ctx()?;
    let weapon = HANDS.iter().any(|h| build_art::group(f.poe2(), weapon_classes(&c), h.0).into_iter().any(|k| *k == *class));
    let off = || off_hands(&c).iter().find(|k| k.classes.iter().any(|x| *x == *class)).map(|k| format!("off-{}", k.key));
    let armour = || matches!(class, "Helmets" | "Gloves" | "Boots" | "Body Armours").then(|| ARMOUR.to_string());
    if weapon { Some(class.to_string()) } else { off().or_else(armour) }.map(|k| Focus::Tile(k.into()))
}

const HEAD: gpui::Rgba = c(0xe2d3ad);
#[derive(Clone, Copy)]
enum Look { Big, Decent, Normal, Small, Green }
use Look::*;
/// Name, picture, look, sound, words, and its stretches: act from, to, look, own word.
type Rule = (&'static str, &'static str, &'static str, bool, &'static str, &'static [(u8, u8, Look, Option<&'static str>)]);
const TIMELINE: [Rule; 17] = [
    ("5- and 6-links", "Astral Plate", "Big", false, "Any 5- or 6-link. Links in your build's colours show louder, from Your build below.", &[(1, 10, Big, None)]),
    ("4-links", "Simple Robe", "Decent", false, "Any 4-link.", &[(1, 10, Decent, None)]),
    ("3-links", "Plate Vest", "Normal", false, "Any 3-link until Act 3.", &[(1, 3, Normal, None)]),
    ("Small R-G-B", "Chromatic Orb", "Small", false, "Small items with red, green and blue linked sockets, for the Chromatic recipe.", &[(1, 3, Small, None)]),
    ("Speed boots 10-15%", "Two-Toned Boots", "Decent", true, "Boots with 10 or 15% movement speed until Act 5.", &[(1, 5, Decent, None)]),
    ("Speed boots 20%+", "Two-Toned Boots", "Decent", true, "Boots with 20% movement speed or more.", &[(1, 10, Decent, None)]),
    ("Your weapons", "Rusted Sword", "Normal", false, "White and blue weapons of your build on a base that drops within 5 levels of the area.", &[(1, 10, Normal, None)]),
    ("Rares", "Iron Hat", "Normal", false, "Every rare until Act 3, then rares on a base within 10 levels of the area. Big rares (2x3 and up) one step quieter.", &[(1, 3, Normal, Some("All")), (4, 10, Normal, Some("New base"))]),
    ("Older rares", "Iron Hat", "Small", false, "Rares on an older base, and other builds' rares. Rare boots and jewellery always Normal.", &[(4, 10, Small, None)]),
    ("Jewellery", "Ruby Ring", "Normal", false, "Every white and blue ring, amulet and belt until Act 2, then Ruby, Sapphire, Topaz and Two-Stone rings, Leather and Heavy belts, Amber, Jade, Lapis and Onyx amulets.", &[(1, 2, Normal, Some("All")), (3, 6, Normal, Some("Useful"))]),
    ("Newest flask size", "Small Life Flask", "Decent", false, "The newest life, mana and hybrid flask size for the area.", &[(1, 10, Decent, None)]),
    ("Second-newest size", "Small Mana Flask", "Normal", false, "The size before it. Older sizes without quality hide.", &[(1, 10, Normal, None)]),
    ("Utility flasks", "Quicksilver Flask", "Normal", false, "Every utility flask and tincture; Quicksilver one step louder.", &[(1, 10, Normal, None)]),
    ("Your armour", "Plate Vest", "Small", false, "White and blue armour in your defences: every piece in Act 1, then on a base within 5 levels of the area. Other white and blue gear hides.", &[(1, 1, Small, Some("All")), (2, 10, Small, Some("New base"))]),
    ("Uniques", "Goldrim", "Normal+", false, "Every unique at least Normal; prices make it louder.", &[(1, 10, Normal, None)]),
    ("Gems", "Arc", "Normal", false, "Every gem before Act 4, then gems with quality Small. Your build's gems show louder, from Your build below.", &[(1, 3, Normal, None), (4, 10, Small, Some("Quality"))]),
    ("Quest-like items", "Treasure Key", "Green", false, "Lab trinkets and keys, incursion items and heist targets: green with a moon on the minimap, everywhere.", &[(1, 11, Green, None)]),
];
const ONE: &str = "The Loot tab's rules for acts 1 to 10 and hideouts.\n- Hideouts are area level 1: no levelling rules there, your Loot prices and strictness decide.\n- Everywhere: one look from Act 1 to the endgame.\n- Levelling rules keep supplies, uniques and gems visible below maps when their price would hide them.\n- They stop at area level 68 by themselves: no filter to switch.";
const TWO: &str = "The Loot tab's rules for the campaign.\n- Everywhere: one look from Act 1 to the endgame.\n- Your build type hides other builds' white and blue weapons and dims their rares.\n- They stop at area level 65 (waystones) by themselves.";
const TYPES: [(Archetype, &str, &str); 5] = [(Archetype::Auto, "Auto (PoB)", ""), (Archetype::Caster, "Caster", "caster"), (Archetype::Melee, "Melee", "attack"), (Archetype::Bow, "Bow", "bow"), (Archetype::Minion, "Minion", "minion")];

/// Changes the Loot settings with the game's tables at hand.
fn put(p: &PageCx, cx: &mut App, f: impl FnOnce(&Ctx, &mut Currency)) {
    p.filter.update(cx, |x, cx| {
        let mut now = x.currency().clone();
        let Some(c) = x.ctx() else { return };
        f(&c, &mut now);
        x.edit_currency(cx, |c| *c = now);
    })
}
#[derive(Clone)]
enum Tick { One(Str), Essences, Sockets }

impl Levelling {
    fn head(&self, art: &str, words: &'static str, cx: &App) -> gpui::Div { div().flex().flex_none().items_center().gap(px(6.)).mt(px(10.)).body(SM).semibold().text_color(HEAD).child(picture(self.p.filter.read(cx), art, 18.)).child(words) }
    fn currency(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let Some(c) = f.ctx() else { return div().into_any_element() };
        let (cur, two) = (f.currency(), f.poe2());
        let word = if two { "Small" } else { "Normal" };
        let ok = lv::conds(&c, cur, None).is_some();
        // Name, picture, stack, on, what it is.
        let mut rows: Vec<(SharedString, SharedString, Option<f64>, bool, Tick)> = lv::listed(&c).map(|(n, stack)| (n.to_string().into(), n.to_string().into(), stack, lv::currency_of(&c, cur, n).is_some(), Tick::One(n.clone()))).collect();
        rows.push(if two { ("Lesser essences".into(), "Lesser Essence of Battle".into(), None, lv::essences(cur), Tick::Essences) } else { ("Low essences (Whispering to Wailing)".into(), "Wailing Essence of Greed".into(), None, lv::essences(cur), Tick::Essences) });
        if two { rows.push(("Soul cores and runes".into(), "Lesser Iron Rune".into(), None, lv::sockets(cur), Tick::Sockets)) }
        rows.extend(lv::added(&c, cur).into_iter().map(|n| (n.to_string().into(), n.to_string().into(), None, true, Tick::One(n))));
        let cells = rows.into_iter().map(|(name, art, stack, is_on, what)| {
            let one = matches!(what, Tick::One(_));
            let p = self.p.clone();
            let words = div().placed("name").min_w_0().truncate().body(SM).text_color(HEAD).child(name.clone());
            let tick = div().placed("tick").flex().flex_none().items_center().justify_center().size(px(13.)).rounded(px(2.)).border_1().border_color(if is_on { ACCENT } else { LINE_STRONG }).when(is_on, |d| d.bg(ACCENT).text_color(c_black()).child(icon('\u{f00c}', px(9.)))).when(!ok, |d| d.opacity(0.4))
                .when(ok, |d| d.cursor_pointer().on_click(move |_, _, cx| put(&p, cx, |c, x| match &what { Tick::One(n) => lv::set_currency(c, x, n, !is_on), Tick::Essences => lv::set_essences(x, !is_on), Tick::Sockets => lv::set_sockets(c, x, !is_on) })));
            div().placed(name.clone()).flex().items_center().gap(px(10.)).px(px(10.)).py(px(3.)).min_w_0().border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).child(picture(f, &art, 18.))
                .child(if one { words.tooltip(name_tip(&self.p.filter, name, "currency", None)) } else { words })
                .child(div().flex_none().body(XS).text_color(DIM).child(match stack { Some(n) => format!("{word}, {n}+ Decent"), None => word.to_string() })).child(div().flex_1()).child(tick)
        });
        div().flex_none().grid().grid_cols(2).gap(px(4.)).children(cells).into_any_element()
    }
    fn timeline(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        const COL: f32 = 1. / 11.;
        let line = || div().flex().items_center().gap(px(8.));
        let axis = line().child(div().flex_none().w(px(190.))).child(div().flex().flex_1().body(XS).text_color(DIM).children((1..=11).map(|n| div().flex().flex_1().justify_center().child(if n == 11 { "Maps".to_string() } else { n.to_string() }))));
        let rows = TIMELINE.iter().map(|(name, art, look, sound, says, segs)| {
            let bar = div().placed("bar").relative().flex_1().h(woke_ui::look::tall(18.)).bg(ca(0, 0.35)).border_1().border_color(LINE).rounded(px(2.)).children(segs.iter().enumerate().map(|(i, (from, to, l, own))| {
                let (bg, ink) = match l { Big => (0xf0a848, 0x120e0a), Decent => (0xddd3bf, 0x120e0a), Normal => (0x9d9586, 0x120e0a), Small => (0x4c463e, 0xd8cfc0), Green => (0x3f9a35, 0x120e0a) };
                div().absolute().top_0().bottom_0().left(relative((from - 1) as f32 * COL)).w(relative((to + 1 - from) as f32 * COL)).flex().items_center().justify_center().overflow_hidden().body(XS).semibold().bg(c(bg)).text_color(c(ink)).when(i > 0, |d| d.border_l_1().border_color(ca(0, 0.6)))
                    .child(format!("{}{}", own.unwrap_or(look), if *sound && i == 0 { " ♪" } else { "" }))
            })).tooltip(tip(format!("{look}{}: {says}", if *sound { ", with a sound" } else { "" })));
            line().child(div().flex().flex_none().w(px(190.)).items_center().gap(px(8.)).child(picture(f, art, 18.)).child(div().placed(*name).min_w_0().truncate().body(SM).text_color(HEAD).child(*name).tooltip(tip(*says)))).child(bar)
        });
        div().flex().flex_none().flex_col().gap(px(3.)).child(axis).children(rows).into_any_element()
    }

    // ---- your build ----

    fn heard(&mut self, cx: &mut Context<Self>) {
        let nav = self.p.nav.read(cx);
        if !nav.on(crate::nav::Loot::Levelling) { return }
        let Some(Focus::Tile(k)) = nav.focus.clone() else { return };
        self.p.nav.update(cx, |n, _| n.focus = None);
        (self.lit, self.bring) = (Some(k), true);
        cx.notify();
    }
    /// On the tile a rule brought you to: what flashes, and brings it to the middle once.
    fn spot(&self, key: &str) -> Option<AnyElement> {
        if self.lit.as_deref() != Some(key) { return None }
        let (scroll, this, bring) = (self.scroll.clone(), self.me.clone(), self.bring);
        let brings = bring.then(|| canvas(move |b, _, cx: &mut App| {
            let (page, at) = (scroll.bounds(), scroll.offset());
            scroll.set_offset(point(at.x, (at.y - (b.center().y - page.center().y)).min(px(0.)).max(-scroll.max_offset().y)));
            cx.defer(move |cx| { let _ = this.update(cx, |p, cx| { p.bring = false; cx.notify() }); });
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full());
        Some(div().absolute().top_0().left_0().size_full().children(brings).child(crate::tour::mark(crate::show_me::FOCUS)).into_any_element())
    }

    fn tile(&self, key: &str, art: &str, words: &'static str, title: SharedString, lit: bool, act: On<()>, cx: &App) -> AnyElement {
        div().placed(SharedString::from(key.to_string())).relative().children(self.spot(key)).flex().flex_col().items_center().gap(px(3.)).min_w(px(62.)).max_w(woke_ui::look::wide(126.)).px(px(4.)).pt(px(5.)).pb(px(3.)).label(MD).line_height(relative(1.1)).text_center().border_1().rounded(px(2.)).cursor_pointer()
            .text_color(if lit { GOLD_HI } else { DIM }).border_color(if lit { FRAME_HI } else { CHIP_LINE }).bg(if lit { CHIP_ON } else { CHIP_GROUND }).hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI))
            .child(div().when(!lit, |d| d.opacity(0.5)).child(picture(self.p.filter.read(cx), art, 40.))).child(words).tooltip(tip(title)).on_click(move |_, w, cx| act((), w, cx)).into_any_element()
    }
    fn boxed(&self, title: &'static str, tiles: Vec<AnyElement>, under: Option<AnyElement>, spot: Option<AnyElement>) -> AnyElement {
        div().relative().children(spot).flex().flex_col().gap(px(6.)).px(px(8.)).pt(px(5.)).pb(px(8.)).border_1().border_color(LINE).min_w_0().child(div().body(XS).text_color(DIM).child(title)).child(div().flex().flex_wrap().gap(px(4.)).children(tiles)).children(under).into_any_element()
    }
    fn build(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let Some(c) = f.ctx() else { return div().into_any_element() };
        let (two, w) = (f.poe2(), &f.cfg.presets.weapons);
        let t = template(&c, f.currency(), w, &worn(f));
        let all = weapon_classes(&c);
        let art = |tag: &str| if tag.is_empty() { icon('\u{f1c9}', XS).into_any_element() } else { item_picture(&format!("/images/tag-icons/{}/{tag}.webp", if two { "poe2" } else { "poe1" }), 16.) };
        let now = TYPES.iter().find(|x| x.0 == w.archetype);
        let (spot, popups, p) = (Spot::default(), self.p.popups.clone(), self.p.clone());
        let (at, of) = (spot.clone(), w.archetype);
        let kind = div().placed("build-type").relative().flex().items_center().gap(px(6.)).h(woke_ui::look::tall(22.)).px(px(7.)).border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).rounded(px(2.)).label(SM).text_color(GOLD).cursor_pointer().hover(|s| s.border_color(FRAME_HI)).tooltip(tip("Build type"))
            .child(spot.mark()).children(now.map(|x| art(x.2))).child(now.map_or("Build type", |x| x.1)).child(icon('\u{f0d7}', XS).opacity(0.6))
            .on_click(move |_, _, cx| {
                let (inner, p) = (popups.clone(), p.clone());
                popups.update(cx, |x, cx| x.toggle("build-type", at.under(), cx, move |_, _| menu(&inner, TYPES.iter().map(|(a, words, _)| {
                    let (p, a) = (p.clone(), *a);
                    Entry::from(item(*words, on(move |(), _, cx: &mut App| p.filter.update(cx, |f, cx| f.edit(cx, |c| {
                        (c.presets.weapons.archetype, c.presets.weapons.classes) = (a, vec![]);
                        c.presets.currency.cat_mode.shift_remove("lvdef");
                    })))).checked(a == of))
                }).collect())))
            });
        let armour = build_art::defences(two).into_iter().map(|(bit, name, art)| {
            let (p, next) = (self.p.clone(), t.defences ^ bit);
            self.tile(name, art, name, name.into(), t.defences & bit != 0, on(move |(), _, cx: &mut App| if next != 0 { put(&p, cx, |_, x| lv::set_switch(x, "lvdef", Some(next.into()))) }), cx)
        }).collect();
        let mut boxes = vec![self.boxed("Armour", armour, None, self.spot(ARMOUR))];
        for (hands, title) in HANDS {
            let tiles: Vec<_> = build_art::group(two, all, hands).into_iter().map(|k| {
                let (art, short, _) = build_art::weapon(two, k).unwrap_or(("", "", hands));
                let p = self.p.clone();
                self.tile(k, art, short, k.to_string().into(), t.weapons.as_ref().is_none_or(|w| w.contains(k)), on(move |(), _, cx: &mut App| weapons(&p, cx, |c, _, w, b| w.toggle(c, b.weapons, k))), cx)
            }).collect();
            if !tiles.is_empty() { boxes.push(self.boxed(title, tiles, None, None)) }
        }
        let off = off_hands(&c).iter().map(|k| {
            let p = self.p.clone();
            self.tile(&format!("off-{}", k.key), build_art::off_hand(two, &k.key), k.key.as_str(), k.key.to_string().into(), t.off_hands.contains(&k.key), on(move |(), _, cx: &mut App| weapons(&p, cx, |c, cur, w, b| toggle_off_hand(c, cur, w, b, &k.key))), cx)
        }).collect();
        let p = self.p.clone();
        let under = if t.picked {
            div().placed("follow").body(XS).text_color(ACCENT).underline().cursor_pointer().hover(|s| s.text_color(GOLD_HI)).child("Picked by hand · follow my weapons").on_click(move |_, _, cx| weapons(&p, cx, |_, _, w, _| w.off_hands = None)).into_any_element()
        } else { div().body(XS).text_color(FAINT).child("Follows your weapons").into_any_element() };
        boxes.push(self.boxed("Off-hand", off, Some(under), None));
        div().flex().flex_none().flex_col().gap(px(6.))
            .child(div().flex().items_center().gap(px(10.)).child(div().w(px(84.)).body(SM).text_color(DIM).child("Build type")).child(kind)
                .child(info("build-info", "The gear that shows while levelling.\n- Other builds' white and blue gear hides; their rares show Small.\n- Auto (PoB) reads your active PoB build.\n- Off-hands follow your weapons (a shield with a one-hander, a quiver with a bow) until you click one.")))
            .child(div().flex().flex_wrap().gap(px(8.)).children(boxes))
            .map(|d| match f.build() {
                Some(b) => d.child(div().flex().items_center().gap(px(8.)).pt(px(8.)).body(SM).text_color(DIM).child(div().flex().child("Rules for\u{a0}").child(div().text_color(ACCENT).child(b.build_name.to_string())))
                    .child(info("rules-info", "Rules for your active build's gems, link colours and uniques.\n- They go at the top of your saved copy, ahead of the filter's own.\n- They show louder than the levelling looks above."))).children(self.rules(b, all, cx)),
                None => d.child(div().pt(px(8.)).body(XS).text_color(DIM).child("No PoB build in use. Press Use build in PoB builds to add rules for its gems, links and uniques.")),
            }).into_any_element()
    }
    /// A switch for each kind of rule your build adds, and what it looks like.
    fn rules(&self, b: &BuildInput, all: &[Str], cx: &App) -> Vec<AnyElement> {
        let f = self.p.filter.read(cx);
        let now = f.cfg.build_rules;
        rule_rows(b, all, f.poe2()).into_iter().map(|r| {
            let (lit, p, at) = ((r.at)(&mut now.clone()).to_owned(), self.p.clone(), r.at);
            let block = f.built.as_ref().filter(|_| lit).and_then(|x| x.doc.blocks().find(|b| b.kind == build_rules::TYPE && b.tier == r.tier));
            div().flex().items_center().gap(px(10.)).px(px(4.)).py(px(6.)).border_b_1().border_color(LINE)
                .child(chip(r.tier, lit).flex_none().child(if lit { "On" } else { "Off" }).tooltip(tip(if lit { "Turn off" } else { "Turn on" })).on_click(move |_, _, cx| p.filter.update(cx, |f, cx| f.edit(cx, |c| { let s = at(&mut c.build_rules); *s = !*s }))))
                .child(div().flex().flex_col().flex_1().min_w_0().child(div().body(MD).child(r.name)).child(div().placed("detail").body(XS).text_color(DIM).truncate().child(r.detail.clone()).tooltip(tip(r.detail))))
                .map(|d| match block {
                    Some(x) => { let (look, hidden) = (style::read(&x.actions), x.visibility == Visibility::Hide); d.child(label(r.sample, &look, 1., hidden)).when(!hidden, |d| d.child(extras(&look, &self.p.filter))) }
                    None if lit => d.child(div().body(XS).text_color(FAINT).child("nothing to add")),
                    None => d,
                }).into_any_element()
        }).collect()
    }
}
struct RuleRow { tier: &'static str, name: &'static str, detail: String, sample: String, at: fn(&mut Switches) -> &mut bool }
fn rule_rows(b: &BuildInput, all: &[Str], two: bool) -> Vec<RuleRow> {
    let few = |l: &[Str]| if l.len() > 4 { format!("{} +{}", l[..4].join(", "), l.len() - 4) } else { l.join(", ") };
    let first = |l: &[Str], or: &str| l.first().map_or(or, |s| s.as_str()).to_string();
    let or = |l: &[Str], some: String, none: &str| if l.is_empty() { none.to_string() } else { some };
    let colours: Vec<&str> = b.link_colours.iter().filter_map(|c| match c.as_str() { "r" => Some("red"), "g" => Some("green"), "b" => Some("blue"), _ => None }).collect();
    let mut out = vec![];
    // PoE 2's gems drop uncut and its sockets have no colours.
    if !two {
        out.push(RuleRow { tier: "gems", name: "Show my gems", detail: format!("{} gems, while levelling (area level below 68)", b.gems.len()), sample: first(&b.gems, "Gem"), at: |s| &mut s.gems });
        out.push(RuleRow { tier: if colours.len() >= 4 { "links4" } else { "links3" }, name: "Linked items in my colours", detail: if colours.len() >= 2 { format!("{} main link, 3- and 4-links, while levelling", colours.join("-")) } else { "The main link needs 2+ coloured gems".into() }, sample: "Linked item".into(), at: |s| &mut s.links });
    }
    out.push(RuleRow { tier: "uniques", name: "My uniques", detail: or(&b.unique_bases, format!("Bases: {}", few(&b.unique_bases)), "No uniques in the build"), sample: first(&b.unique_bases, "Unique"), at: |s| &mut s.uniques });
    out.push(RuleRow { tier: "bases", name: "My rare bases", detail: or(&b.rare_bases, few(&b.rare_bases), "No rare items in the item set for your level"), sample: first(&b.rare_bases, "Rare"), at: |s| &mut s.bases });
    out.push(RuleRow { tier: "otherweapons", name: "Hide other weapon types while levelling", detail: or(&b.weapon_classes, format!("White and blue only; keeps {} ({} types hidden)", b.weapon_classes.join(", "), all.len().saturating_sub(b.weapon_classes.len())), "No weapon in the build"), sample: "Other weapon".into(), at: |s| &mut s.hide_weapons });
    out
}
/// What the build in use wears; nothing without one.
fn worn(f: &crate::Filter) -> Build<'_> { f.build().map_or_else(Build::default, |b| Build { weapons: &b.weapon_classes, rare_bases: &b.rare_bases }) }
fn c_black() -> gpui::Rgba { c(0x120e0a) }
fn weapons(p: &PageCx, cx: &mut App, f: impl FnOnce(&Ctx, &Currency, &mut woke_loot::presets::Weapons, &Build)) {
    p.filter.update(cx, |x, cx| {
        let mut w = x.cfg.presets.weapons.clone();
        let Some(c) = x.ctx() else { return };
        f(&c, x.currency(), &mut w, &worn(x));
        x.edit(cx, |c| c.presets.weapons = w);
    })
}

impl Render for Levelling {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.p.filter.read(cx);
        let Some(c) = f.ctx() else { return div().placed("levelling").size_full() };
        let (two, cur) = (f.poe2(), f.currency());
        let (gate, layer, prices, boots) = (lv::gate(&c, cur), lv::is_on(cur), cur.on, f.cfg.presets.ms_boots.on);
        let gates: Vec<(u8, &'static str, &'static str)> = [
            (2, "Everywhere", if two { "From Act 1 to the endgame, hideouts too." } else { "From Act 1 to the endgame, hideouts too (area level 1, no levelling floor there)." }),
            (1, "From act 8", "Area level 60 and up: the Act 8 town and the Harbour Bridge, then maps."),
            (0, "Maps only", if two { "Area level 65 and up (waystones). Below that, the filter rules decide." } else { "Area level 68 and up. Below that, and in the hideout, the filter's plain rules decide." }),
        ].into_iter().filter(|g| !two || g.0 != 1).collect();
        let note = gates.iter().find(|g| g.0 == gate).map_or("", |g| g.2);
        let says = match (gate, two, layer) {
            (0, ..) => "Only with the Loot looks below maps.",
            (_, true, true) => "On: in the campaign your build template decides weapons and armour.",
            (_, true, false) => "Off: every weapon and armour type shows in the campaign.",
            (_, false, true) => "On: below maps these rules decide.",
            (_, false, false) => "Off: prices and the filter's plain rules decide below maps.",
        };
        let (p1, p2, p3) = (self.p.clone(), self.p.clone(), self.p.clone());
        let small = |t: String| div().flex_none().body(XS).text_color(DIM).child(t);
        let seg = gates.iter().enumerate().map(|(i, (v, words, _))| {
            let (p, v, lit) = (self.p.clone(), *v, *v == gate);
            div().placed(*words).flex().items_center().h(woke_ui::look::tall(22.)).px(px(10.)).label(SM).cursor_pointer().text_color(if lit { GOLD_HI } else { DIM }).when(i > 0, |d| d.border_l_1().border_color(CHIP_LINE)).when(lit, |d| d.bg(CHIP_ON)).hover(|s| s.text_color(GOLD_HI)).child(*words)
                .on_click(move |_, _, cx| if !lit { put(&p, cx, |_, x| lv::set_switch(x, "lvgate", Some(v.into()))) })
        }).collect::<Vec<_>>();
        let currency = self.currency(cx);
        let rules = (!two).then(|| self.timeline(cx));
        let build = self.build(cx);
        div().placed("levelling").flex().flex_col().size_full().overflow_y_scroll().track_scroll(&self.scroll).gap(px(6.)).p(px(10.))
            .child(div().flex().flex_none().items_center().gap(px(8.)).mb(px(4.)).child(toggle("prices", prices, "Prices decide endgame loot", on(move |v, _, cx: &mut App| put(&p1, cx, |_, x| x.on = v))))
                .child(div().body(XS).text_color(DIM).border_1().border_color(LINE).rounded(px(2.)).px(px(4.)).child("Beta")).child(info("info", if two { TWO } else { ONE })))
            .child(div().flex().flex_none().items_center().gap(px(10.)).child(div().min_w(px(110.)).body(SM).text_color(DIM).child("Loot looks apply")).child(div().flex().border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).rounded(px(2.)).overflow_hidden().children(seg)))
            .child(small(note.into()))
            .child(div().flex().flex_none().items_center().gap(px(10.)).child(toggle("layer", layer, "Levelling rules", on(move |v: bool, _: &mut Window, cx: &mut App| if gate != 0 { put(&p2, cx, |_, x| lv::set_switch(x, "lvon", Some(v.into()))) })).when(gate == 0, |d| d.opacity(0.45))).child(small(says.into())))
            .child(self.head("Scroll of Wisdom", "Currency while levelling", cx))
            .child(small(format!("At least {} below {}, whatever it's worth. Alt+F on any currency adds it or takes it off.", if two { "Small" } else { "Normal" }, if two { "waystones" } else { "maps" })))
            .child(currency)
            .when_some(rules, |d, r| d.child(self.head("Quicksilver Flask", "Also below maps", cx)).child(r))
            .child(self.head("Orb of Regret", "Your build", cx)).child(build)
            .child(div().flex().flex_none().items_center().gap(px(8.)).mt(px(6.)).px(px(10.)).py(px(8.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2)
                .child(toggle("ms-boots", boots, "Highlight boots with movement speed while levelling", on(move |v, _, cx: &mut App| p3.filter.update(cx, |f, cx| f.edit(cx, |c| c.presets.ms_boots.on = v)))))
                .child(info("ms-info", "Magic and rare boots with Runner's or better, with a border and a sound.")))
    }
}
