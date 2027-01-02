//! A listed item's mods as the game's Alt view lays them out: the mod's name and
//! tier, then its lines, each that can roll with a bar filled to its roll.
use super::text::*;
use super::{Look, Place, implicits};
use gpui::{AnyElement, Bounds, Div, FontWeight, Hsla, PathBuilder, Pixels, Rgba, Window, canvas, div, fill, hsla, linear_color_stop, linear_gradient, point, prelude::*, px, relative};
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;
use woke_net::table::detail::{Altar, EldritchMark, LineKind, ModLine};
use woke_net::table::tip::mod_text;
use woke_price::filters::pseudo::cluster::{ClusterSpot, cluster_spots, size_of};
use woke_price::filters::types::Side;
use woke_price::look::kind::{CULTIVATION_ORB, VAAL_ORB};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::picture;

/// The margins either side of the mods: tiers with no name go in the left one,
/// and the right one keeps the text in the middle.
pub(super) const MARGIN: f32 = 52. + 8.;
const RANGE: Rgba = c(0xd9c48f);

struct Line {
    tight: bool,
    text: Rc<Rich>,
    quality: Option<(f32, Rc<Rich>)>,
    /// The orb that gave it.
    orb: Option<&'static str>,
    icon: Option<String>,
    spot: Option<(ClusterSpot, Rc<Rich>)>,
}

pub struct Group {
    /// Room above it.
    pub gap: f32,
    /// Room either side of its lines.
    margin: f32,
    /// The mods' names: there with Alt. Without them the tiers stand beside the lines.
    heading: Option<(Rc<Rich>, Option<String>)>,
    /// It has a heading, and its tiers have room beside its lines.
    pub waits: bool,
    tags: Vec<(String, bool)>,
    mark: Option<EldritchMark>,
    lines: Vec<Line>,
    /// A rune's line that only a Shaman's passive turns on (PoE 2): there with Alt, or always by the player's choice.
    pub bonded: bool,
}

/// Where each notable of a cluster jewel sits, by its name.
pub fn clusters(item: &Value) -> HashMap<String, ClusterSpot> {
    let none = HashMap::new();
    let unique = item["rarity"] == "Unique" || item["frameType"] == 3;
    let Some(size) = item["baseType"].as_str().and_then(size_of).filter(|_| !unique) else { return none };
    let lists = ["enchantMods", "implicitMods", "fracturedMods", "explicitMods", "craftedMods"];
    let texts: Vec<String> = lists.iter().filter_map(|l| item[*l].as_array()).flatten().map(mod_text).collect();
    let (mut nodes, mut sockets, mut names) = (None, 0, vec![]);
    for line in texts.iter().flat_map(|t| t.split('\n')).map(str::trim) {
        if let Some(n) = line.strip_prefix("Adds ").and_then(|l| l.strip_suffix(" Passive Skills")).and_then(|n| n.parse().ok()) {
            nodes = Some(n);
        } else if let Some(n) = ["s are Jewel Sockets", " is a Jewel Socket"].iter().find_map(|e| line.strip_suffix(e)?.strip_suffix(" Added Passive Skill")?.parse().ok()) {
            sockets = n;
        } else if let Some(name) = line.strip_prefix("1 Added Passive Skill is ") {
            names.push(name);
        }
    }
    let spots = cluster_spots(size, nodes, sockets, &names);
    // A notable the tree data doesn't know shifts every place: no marks beat wrong ones.
    if names.iter().any(|n| !spots.contains_key(n)) { return none }
    spots.into_iter().map(|(n, s)| (n.to_string(), s)).collect()
}

fn roll_colour(q: f32) -> Hsla { hsla(q * 1.2 / 360., 0.75, 0.5, 1.) }
fn side_colour(side: Option<Side>) -> Rgba {
    match side { Some(Side::Front) => UP, Some(Side::Back) => c(0xe0a060), Some(Side::Middle) => FG, None => DIM }
}

impl Line {
    fn read(line: &ModLine, look: Look, kw: &Keywords, spots: &HashMap<String, ClusterSpot>, place: &Place, window: &Window) -> Line {
        let color = match line.kind {
            LineKind::Plain => MAGIC,
            LineKind::Crafted => MOD_CRAFTED,
            LineKind::Fractured => MOD_FRACTURED,
            LineKind::Enchant => look.enchant,
            LineKind::Scourge => MOD_SCOURGE,
            LineKind::Vestigial => MOD_VESTIGIAL,
            LineKind::Foulborn => MOD_FOULBORN,
            LineKind::Cultivated => MOD_CULTIVATED,
            LineKind::Desecrated => MOD_DESECRATED,
        };
        let whole: String = line.parts.iter().filter(|p| !p.raw).map(|p| p.text.as_str()).collect();
        let color = place.shade(&whole).unwrap_or(color);
        let skill = super::granted(&whole, look.poe2);
        let mut spans: Vec<Span> = line.parts.iter().flat_map(|p| match p {
            // The game writes what a mod can roll as the rest of its line.
            p if p.number && !place.ranges => vec![span(p.text.as_str(), NUMBER_FACE, c(0xffffff))],
            p if p.raw => vec![span(p.text.as_str(), RAW_FACE, c(0x8888ff))],
            p if p.range => vec![span(p.text.as_str(), RANGE_FACE, RANGE)],
            p => kw.line(&p.text, LINE_FACE, color, skill.as_ref()),
        }).collect();
        if place.faint(&whole) { for s in &mut spans { s.color.a *= 0.6 } }
        let small = Face { size: 11., lead: 1., ..BADGE_FACE };
        let quality = line.quality.map(|q| {
            let s = Span { color: roll_colour(q as f32), ..span(format!("{q}%"), small, FG) };
            (q as f32, Rc::new(lay(&[s], small, 100., true, window)))
        });
        let spot = line.notable.as_ref().and_then(|n| spots.get(n)).map(|s| {
            let f = Face { size: 11., lead: 1.5, ..LINE_FACE };
            (*s, Rc::new(lay(&[span(format!("{} pts", s.points), f, side_colour(s.side))], f, 100., true, window)))
        });
        Line {
            tight: place.tight, text: Rc::new(lay(&spans, LINE_FACE, place.middle(), false, window)), quality, spot,
            orb: if line.kind == LineKind::Cultivated { Some(CULTIVATION_ORB) } else { (line.vaal || line.corruption.as_ref().is_some_and(|k| implicits().is_corruption(k))).then_some(VAAL_ORB) },
            icon: line.source.as_ref().map(|s| file(&s.icon)),
        }
    }

    /// `icon`: with what its mod is from, where no heading has it.
    fn draw(&self, live: Option<bool>, icon: bool) -> Div {
        let under = if self.tight { 0. } else if self.quality.is_some() { 4. } else { 2. };
        let hang = |d: Div| d.absolute().left(relative(1.));
        div().flex().justify_center().child(div().relative().flex_none().w(px(self.text.w)).pb(px(under)).map(|d| match live { Some(poe2) => d.child(self.text.draw_live(poe2)), None => d.child(self.text.draw()) })
            .children(self.orb.map(|orb| div().absolute().left(px(-21.)).top(px((self.text.h + under) / 2. - 9.)).child(picture_of(orb))))
            .children(self.icon.iter().filter(|_| icon).map(|i| div().absolute().left(px(-21.)).top(px((self.text.h + under) / 2. - 9.)).child(picture(i, 16.))))
            .children(self.spot.iter().map(|(s, t)| hang(div()).top_0().bottom_0().flex().items_center().child(spot(s, t))))
            .children(self.quality.iter().flat_map(|(q, text)| [
                track(*q).into_any_element(),
                hang(div()).bottom(px(1.)).ml(px(5.)).child(text.draw()).into_any_element(),
            ])))
    }
}

/// A picture's path as the page has it, under the images folder.
fn file(path: &str) -> String { path.trim_start_matches("/images/").into() }

/// A bronze groove that fills with gold, brighter for a better roll.
fn track(q: f32) -> Div {
    let glow = ((q - 70.) / 30.).max(0.);
    let lit = hsla(40. / 360., 0.6, 0.32 + q * 0.003, 1.);
    div().absolute().left_0().right_0().bottom(px(-1.)).h(px(3.)).rounded(px(1.)).bg(c(0x1a130a)).shadow(vec![shadow(0., 0., 0., 1., c(0x4a381c), false)])
        .child(div().h_full().w(relative(q / 100.)).bg(linear_gradient(90., linear_color_stop(c(0x6b4f22), 0.), linear_color_stop(lit, 1.)))
            .when(glow > 0., |d| d.shadow(vec![shadow(0., 0., glow * 3., 0., hsla(42. / 360., 0.8, 0.6, glow * 0.45), false)])))
}

fn picture_of(orb: &'static str) -> AnyElement { woke_ui::parts::item::art(&woke_ui::parts::item::Named::new(orb), 18., '\u{f219}') }
fn shape(size: f32, color: Rgba, points: &'static [(f32, f32)]) -> Div {
    div().flex_none().size(px(size)).child(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
        let mut path = PathBuilder::fill();
        for (i, (x, y)) in points.iter().enumerate() {
            let at = b.origin + point(px(x * size), px(y * size));
            if i == 0 { path.move_to(at) } else { path.line_to(at) }
        }
        path.close();
        if let Ok(path) = path.build() { w.paint_path(path, color) }
    }).size_full())
}

/// The altar's sign and a pip for each tier up to Perfect.
fn altar(m: &EldritchMark) -> Div {
    let (color, sign) = match m.source {
        Altar::Exarch => (c(0xe8743a), shape(10., c(0xe8743a), &[(0.5, 0.), (0.64, 0.34), (1., 0.4), (0.7, 0.62), (0.8, 1.), (0.5, 0.78), (0.2, 1.), (0.3, 0.62), (0., 0.4), (0.36, 0.34)])),
        Altar::Eater => (c(0x4fc2b0), div().flex_none().size(px(10.)).rounded_full().border(px(3.)).border_color(c(0x4fc2b0))),
    };
    div().flex().flex_none().items_center().gap(px(4.)).child(sign)
        .child(div().flex().gap(px(2.)).children((1..=6).map(|i| div().flex_none().size(px(5.)).rounded(px(1.)).bg(if i <= m.rank { color } else { c(0x2a2218) }))))
}

/// The ring of a cluster jewel's places with the notable's lit, and the points to reach it.
fn spot(s: &ClusterSpot, text: &Rc<Rich>) -> Div { spot_box(s).child(text.draw()) }
pub(crate) fn spot_box(s: &ClusterSpot) -> Div {
    let (color, edge) = (side_colour(s.side), match s.side { Some(Side::Front | Side::Back) => Rgba { a: 0.4, ..side_colour(s.side) }, _ => LINE });
    let lit = if s.side == Some(Side::Middle) || s.side.is_none() { FG } else { color };
    let (index, slots) = (s.index, s.slots);
    div().flex().flex_none().items_center().gap(px(3.)).ml(px(6.)).pl(px(3.)).pr(px(5.)).border_1().border_color(edge).text_color(color)
        .child(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| for i in 0..slots {
            // The entry at the bottom, then round clockwise.
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / slots as f32;
            let (r, color) = if i == 0 { (1.6, DIM) } else if i == index { (1.9, lit) } else { (1., LINE_STRONG) };
            let (x, y) = (f32::from(b.origin.x) + 8. + 6. * a.cos(), f32::from(b.origin.y) + 8. + 6. * a.sin());
            w.paint_quad(fill(woke_ui::art::rect(x - r, y - r, 2. * r, 2. * r), color).corner_radii(px(r)));
        }).flex_none().size(px(16.)))
}

/// "P1", as a gold badge; lower tiers are plainer, and the lowest have none.
fn badge(tag: &str, crafted: bool, by_name: bool) -> AnyElement {
    let tier: u32 = tag.chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0);
    let d = div().flex().flex_none().items_center().justify_center().px(px(3.)).rounded(px(2.)).num(if by_name { XS } else { SM }).font_weight(FontWeight::SEMIBOLD)
        .map(|d| if by_name { d.h(look::tall(13.75)).line_height(px(13.75)) } else { d.min_w(px(24.)).h(look::tall(15.5)).line_height(px(15.5)) });
    let edge = |color: Rgba| shadow(0., 0., 0., 1., color, false);
    let d = if crafted {
        d.text_color(MOD_CRAFTED).shadow(vec![shadow(0., 0., 0., 1., MOD_CRAFTED, true)])
    } else {
        match tier {
            1 => d.text_color(c(0x1a1209)).bg(vertical(c(0xf3cf7a), c(0x7a5518))).shadow(vec![edge(c(0x3a2a10)), shadow(0., 1., 0., 0., ca(0xffffff, 0.5), true), shadow(0., -1., 0., 0., ca(0, 0.4), true)]),
            2 => d.text_color(c(0xf0dcb0)).bg(vertical(c(0x8a6a3c), c(0x4a3518))).shadow(vec![edge(c(0x2a1d0c)), shadow(0., 1., 0., 0., ca(0xffffff, 0.25), true)]),
            3 => d.text_color(c(0xb39b74)).bg(c(0x16110b)).shadow(vec![edge(c(0x3a2c18)), shadow(0., 1., 2., 0., c(0), true)]),
            4 | 5 => d.text_color(c(0x8f897e)),
            6 | 7 => d.text_color(c(0x6e695f)),
            _ => d.text_color(c(0x504b43)),
        }
    };
    d.relative().child(tag.to_string()).children(woke_ui::places::word(|| format!("tier {tag}"))).into_any_element()
}

impl Group {
    pub fn read(heading: &str, lines: &[&ModLine], look: Look, kw: &Keywords, spots: &HashMap<String, ClusterSpot>, place: &Place, window: &Window) -> Group {
        let named = !heading.is_empty();
        // Two mods can share a name, so a group can hold more than one tier.
        let mut tags: Vec<(String, bool)> = vec![];
        for tag in lines.iter().flat_map(|l| &l.tags) {
            if !tags.iter().any(|t| t.0 == *tag) { tags.push((tag.clone(), lines[0].kind == LineKind::Crafted)) }
        }
        let mut group = Group {
            waits: named, gap: 0., margin: place.margin(), tags,
            heading: named.then(|| (Rc::new(lay(&[span(heading, HEADING_FACE, DIM)], HEADING_FACE, place.middle() - 80., false, window)), lines.iter().find_map(|l| l.source.as_ref()).map(|s| file(&s.icon)))),
            mark: lines[0].eldritch.as_ref().filter(|_| !named).and_then(|k| implicits().eldritch_mark(k)),
            lines: lines.iter().map(|l| Line::read(l, look, kw, spots, place, window)).collect(),
            bonded: look.poe2 && lines[0].parts.first().is_some_and(|p| p.text.starts_with("Bonded:")),
        };
        group.waits = named && group.width(false) + 2. <= place.max;
        group
    }

    /// Its heading, if it is drawn.
    fn named(&self, names: bool) -> Option<&(Rc<Rich>, Option<String>)> { self.heading.as_ref().filter(|_| names || !self.waits) }
    /// Room either side of its lines: what its tiers and its source's picture need beside them.
    fn side(&self, names: bool) -> f32 {
        let Some((_, icon)) = self.heading.as_ref().filter(|_| self.named(names).is_none()) else { return self.margin };
        self.margin.max(26. * self.tags.len() as f32 + if icon.is_some() { 25. } else { 6. })
    }

    /// With the section's own sides. `names`: with its heading.
    pub fn width(&self, names: bool) -> f32 {
        let head = self.named(names).map_or(0., |(t, icon)| t.w + if icon.is_some() { 20. } else { 0. } + 4. + 26. * self.tags.len() as f32);
        self.lines.iter().map(|l| l.text.w).fold(head, f32::max) + 2. * self.side(names) + 12.
    }

    pub fn draw(&self, live: Option<bool>, names: bool) -> Div {
        let heading = self.named(names);
        let badges = |by_name: bool| self.tags.iter().map(move |(t, crafted)| badge(t, *crafted, by_name));
        div().relative().flex().flex_col().px(px(self.side(names))).mt(px(self.gap))
            .children(heading.map(|(text, icon)| div().flex().justify_center().h(px(text.h))
                .children(icon.iter().map(|i| div().flex_none().mr(px(5.)).pt(px(0.5)).child(picture(i, 15.))))
                .child(text.draw())
                .when(!self.tags.is_empty(), |d| d.child(div().flex().flex_none().ml(px(6.)).gap(px(2.)).children(badges(true))))))
            .when(heading.is_none(), |d| d.child(div().absolute().left_0().top_0().bottom_0().flex().items_center().gap(px(2.)).map(|d| match &self.mark {
                Some(m) => d.child(altar(m)),
                None => d.children(badges(false)),
            })))
            .children(self.lines.iter().enumerate().map(|(i, l)| l.draw(live, self.heading.is_none() || heading.is_none() && i == 0)))
    }
}
