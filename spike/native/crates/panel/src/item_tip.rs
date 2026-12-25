//! The tooltip of a listed item, as the game draws it: name bar, what it is,
//! its mods with their tiers and rolls, and the numbers the filters search on.
//! Everything is measured once when the tooltip opens; drawing only places it.
#[path = "item_tip_gem.rs"]
pub(crate) mod gem;
pub use gem::{GemView, cut_from};
/// Reads what a gem's tooltip says, off the window's thread. Till then the two above have nothing.
pub fn warm(poe2: bool) { named::read(poe2) }
#[path = "item_tip_inspect.rs"]
pub(crate) mod inspect;
#[path = "item_tip_named.rs"]
pub(crate) mod named;
#[path = "item_tip_mods.rs"]
mod mods;
pub(crate) use mods::spot_box;
#[path = "item_tip_text.rs"]
pub(crate) mod text;

use gpui::{AnyElement, AnyView, App, Bounds, Context, Div, FontWeight, Pixels, Rgba, Window, canvas, div, fill, linear_color_stop, linear_gradient, prelude::*, px};
use inspect::wrap;
use mods::{Group, clusters};
use serde_json::Value;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use text::*;
use woke_core::GameData;
use woke_net::table::detail::{self, ImplicitTable, LineKind, PropPart, Tone};
use woke_net::table::tip::{TipItem, tip_item};
use woke_ui::{art, parts::passive};
use woke_ui::theme::*;
use woke_ui::widgets::picture;

static PUBLIC: OnceLock<PathBuf> = OnceLock::new();

/// Where the game data is: the folder with `data` in it. Call once at the start.
/// Without it the tooltip has no underlined keywords and no altar or corruption marks.
pub fn set_data_root(public: PathBuf) {
    let _ = PUBLIC.set(public);
}
pub(crate) fn data_root() -> Option<&'static std::path::Path> {
    PUBLIC.get().map(PathBuf::as_path)
}
pub(crate) fn data_file(path: &str) -> Option<String> {
    std::fs::read_to_string(PUBLIC.get()?.join("data").join(path)).ok()
}

/// A big one, of which only what is asked for is read.
pub(crate) fn data_records(path: &str, inside: Option<&str>) -> Option<woke_core::data::Records> {
    woke_core::data::Records::open(&PUBLIC.get()?.join("data").join(path), inside).ok()
}

/// The files a tooltip reads, each on the first tooltip that needs it.
fn keywords(poe2: bool) -> &'static Keywords {
    static BOTH: [OnceLock<Keywords>; 2] = [OnceLock::new(), OnceLock::new()];
    BOTH[poe2 as usize].get_or_init(|| data_file(if poe2 { "poe2/keywords.json" } else { "tips/keywords.json" }).and_then(|j| Keywords::read(&j)).unwrap_or_default())
}
fn implicits() -> &'static ImplicitTable {
    static TABLE: OnceLock<ImplicitTable> = OnceLock::new();
    TABLE.get_or_init(|| data_file("implicit-sources.json").and_then(|j| ImplicitTable::read(&j).ok()).unwrap_or_default())
}

/// The widest a listing's tooltip gets, its edge included.
const MAX: f32 = 736.;
const MIN: f32 = 240.;

/// The colours of a frame in each game.
#[derive(Clone, Copy)]
struct Look {
    poe2: bool,
    frame: &'static str,
    relic: bool,
    name: Rgba,
    edge: u32,
    label: Rgba,
    value: Rgba,
    aug: Rgba,
    corrupted: Rgba,
    enchant: Rgba,
}
impl Look {
    fn new(poe2: bool, rarity: &str) -> Look {
        let (frame, name, edge) = match rarity {
            "UNIQUE" | "RELIC" => ("unique", if poe2 { c(0xcf7745) } else { UNIQUE }, 0xaf6025),
            "RARE" => ("rare", if poe2 { c(0xeedc99) } else { RARE }, 0xffff77),
            "MAGIC" => ("magic", MAGIC, 0x8888ff),
            _ => ("normal", NORMAL, 0xc8c8c8),
        };
        let look = Look { poe2, frame, relic: rarity == "RELIC", name, edge, label: FAINT, value: c(0xffffff), aug: MAGIC, corrupted: DOWN, enchant: MOD_ENCHANT };
        if poe2 { Look { label: c(0x858585), value: c(0xdedcd8), aug: c(0x8e8cf0), corrupted: c(0xbf6669), enchant: c(0xc5def1), ..look } } else { look }
    }
    fn art(&self, part: &str) -> Option<Arc<gpui::RenderImage>> {
        let name = if self.relic { "relic" } else { self.frame };
        art::image(&format!("item-frame/{}{}.png", if self.poe2 { "poe2/" } else { "" }, part.replace('*', name)))
    }
    /// The tooltip's box: its ground, edge and shadow.
    fn shell(&self, w: f32) -> Div {
        let ground = if self.poe2 { ca(0x0a0a0a, 0.97) } else { TIP_BG };
        let edge = if self.poe2 { ca(0xffffff, 0.06) } else { ca(self.edge, 0.55) };
        div().relative().flex().flex_col().flex_none().w(px(w)).bg(ground).border_1().border_color(edge).shadow(vec![shadow(0., 6., 24., 0., ca(0, 0.7), false)])
    }
    /// The line between two sections: the game's own, or one that fades out at both ends.
    fn separator(&self) -> AnyElement {
        let color = ca(self.edge, 0.6);
        // PoE 1 has no relic line.
        let line = if self.relic && !self.poe2 { None } else { self.art("separator-*") };
        canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| match &line {
            Some(img) => {
                let s = img.size(0);
                let wide = 8. * s.width.0 as f32 / s.height.0 as f32;
                art::whole(w, img, art::rect(f32::from(b.center().x) - wide / 2., f32::from(b.origin.y), wide, 8.));
            }
            None => fading(w, b, 0.8, color),
        }).absolute().top_0().left_0().w_full().h(px(8.)).into_any_element()
    }
}

/// A 1px line at the top of `b`, `part` of its width, solid only in the middle.
fn fading(w: &mut Window, b: Bounds<Pixels>, part: f32, color: Rgba) {
    let (half, none) = (f32::from(b.size.width) * part / 2., Rgba { a: 0., ..color });
    let (x, y) = (f32::from(b.center().x), f32::from(b.origin.y));
    w.paint_quad(fill(art::rect(x - half, y, half, 1.), linear_gradient(90., linear_color_stop(none, 0.), linear_color_stop(color, 1.))));
    w.paint_quad(fill(art::rect(x, y, half, 1.), linear_gradient(90., linear_color_stop(color, 0.), linear_color_stop(none, 1.))));
}

struct Head { lines: Vec<Rc<Rich>>, pad: f32, least: f32, influences: Vec<String> }

enum Block {
    /// Lines of words, one under the other.
    Lines(Vec<Rc<Rich>>),
    Sockets { label: Rc<Rich>, count: String, full: bool, groups: Vec<Vec<char>> },
    Mods(Vec<Group>),
    /// A mod's tiers in three columns: which, its values, the item level it needs.
    Ladder(Vec<[Rc<Rich>; 3]>),
}

struct Foot { stats: Vec<Rc<Rich>>, note: Option<Rc<Rich>> }

struct ItemTip { look: Look, w: f32, head: Head, blocks: Vec<Block>, foot: Option<Foot>, strip: Option<named::Strip> }

impl Head {
    fn read(tip: &TipItem, look: &Look, window: &Window) -> Head {
        let names: Vec<&str> = [tip.name.as_str(), tip.base.as_str()].into_iter().filter(|n| !n.is_empty()).collect();
        let double = names.len() > 1;
        let pad = if double { 46. } else { 34. };
        let lines = names.iter().enumerate().map(|(i, n)| {
            let f = if i == 0 { NAME_FACE } else { LINE_FACE };
            Rc::new(lay(&[span(*n, f, look.name)], f, MAX - 2. - 2. * pad, false, window))
        }).collect();
        Head { lines, pad, least: if double { 54. } else { 34. }, influences: tip.influences.iter().take(2).cloned().collect() }
    }
    fn width(&self) -> f32 {
        self.lines.iter().map(|l| l.w).fold(0., f32::max) + 2. * self.pad
    }
    fn draw(&self, look: &Look) -> Div {
        let kind = if self.lines.len() > 1 { "double-" } else { "" };
        let bar = ["left", "middle", "right"].map(|side| look.art(&format!("header-{kind}*-{side}")));
        let edge = look.edge;
        div().relative().flex().flex_col().items_center().justify_center().min_h(px(self.least)).py(px(2.))
            .child(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
                let [Some(left), Some(middle), Some(right)] = &bar else {
                    let (x, y, wide, h) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
                    let (lo, hi) = (ca(edge, 0.08), ca(edge, 0.26));
                    let side = wide * 0.22;
                    w.paint_quad(fill(art::rect(x, y, side, h), linear_gradient(90., linear_color_stop(lo, 0.), linear_color_stop(hi, 1.))));
                    w.paint_quad(fill(art::rect(x + side, y, wide - 2. * side, h), hi));
                    w.paint_quad(fill(art::rect(x + wide - side, y, side, h), linear_gradient(90., linear_color_stop(hi, 0.), linear_color_stop(lo, 1.))));
                    w.paint_quad(fill(art::rect(x, y + h - 1., wide, 1.), ca(edge, 0.7)));
                    return;
                };
                let (wide, h) = (f32::from(b.size.width), f32::from(b.size.height));
                let scaled = |img: &gpui::RenderImage| { let s = img.size(0); s.width.0 as f32 * h / s.height.0 as f32 };
                let m = scaled(middle);
                art::tile(w, middle, b, (m, h), ((wide - m) / 2., 0.));
                let (x, y, r) = (f32::from(b.origin.x), f32::from(b.origin.y), scaled(right));
                art::whole(w, right, art::rect(x + wide - r, y, r, h));
                art::whole(w, left, art::rect(x, y, scaled(left), h));
            }).absolute().top_0().left_0().size_full())
            .children(self.influences.iter().enumerate().map(|(i, name)| {
                div().absolute().top_0().bottom_0().flex().items_center().map(|d| if i == 0 { d.left(px(5.)) } else { d.right(px(5.)) }).child(picture(&format!("influence-{name}.png"), 24.))
            }))
            .child(stack(&self.lines, false))
    }
}

/// "5L · 6S" before the sockets; "6L" when all are linked.
fn link_text(groups: &[Vec<char>]) -> (String, bool) {
    let total: usize = groups.iter().map(Vec::len).sum();
    let most = groups.iter().map(Vec::len).max().unwrap_or(0);
    let text = match most {
        2.. if most == total => format!("{total}L"),
        2.. => format!("{most}L · {total}S"),
        _ => format!("{total}S"),
    };
    (text, most >= 6)
}

/// An empty socket: a ring in its colour round a dark core.
fn ring(colour: char) -> Div {
    let base = match colour { 'r' => c(0xc8463d), 'g' => c(0x59a64a), 'b' => c(0x4a78d0), _ => c(0xd9d4c8) };
    let mix = |k: f32, to: f32| Rgba { r: base.r * k + to * (1. - k), g: base.g * k + to * (1. - k), b: base.b * k + to * (1. - k), a: 1. };
    let stops = [(0.40, c(0x050403)), (0.48, c(0x1a140e)), (0.54, mix(0.55, 0.)), (0.64, base), (0.72, mix(0.7, 1.)), (0.80, base), (0.94, mix(0.4, 0.)), (1., c(0))];
    let at = move |r: f32| {
        let i = stops.iter().position(|s| s.0 >= r).unwrap_or(stops.len() - 1);
        if i == 0 { return stops[0].1 }
        let ((a, from), (b, to)) = (stops[i - 1], stops[i]);
        let k = (r - a) / (b - a);
        let m = |x: f32, y: f32| x + (y - x) * k;
        Rgba { r: m(from.r, to.r), g: m(from.g, to.g), b: m(from.b, to.b), a: 1. }
    };
    div().flex_none().size(px(18.)).rounded_full().shadow(vec![shadow(0., 0., 0., 1., c(0), false)]).child(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
        let (x, y) = (f32::from(b.center().x), f32::from(b.center().y));
        // gpui has no round gradient: smaller and smaller discs.
        for step in 0..=11 {
            let r = 1. - step as f32 * 0.055;
            let q = 9. * r;
            w.paint_quad(gpui::quad(art::rect(x - q, y - q, 2. * q, 2. * q), px(q), at(r - 0.0275), px(0.), c(0), gpui::BorderStyle::Solid));
        }
    }).size_full())
}
fn socket_group(colours: &[char]) -> Div {
    let linked = colours.len() > 1;
    let mut row = div().flex().flex_none().items_center().when(linked, |d| {
        d.px(px(4.)).py(px(3.)).rounded(px(12.)).bg(vertical(c(0x3a2a12), c(0x1a1208))).shadow(vec![shadow(0., 0., 0., 1., c(0x6b4f22), true)])
    });
    for colour in colours { row = row.child(ring(*colour)) }
    if !linked { return row }
    // Drawn after the rings, so a link lies over their edges.
    row.relative().children((1..colours.len()).map(|i| {
        div().absolute().left(px(4. + 24. * i as f32 - 7.)).top(px(9.)).w(px(8.)).h(px(6.)).rounded(px(3.)).overflow_hidden().border_1().border_color(c(0x2a1d0c)).bg(vertical(c(0xf0d090), c(0x5a4020)))
    })).gap(px(6.))
}

impl ItemTip {
    fn read(data: &GameData, item: &Value, tip: TipItem, window: &Window) -> ItemTip {
        let poe2 = data.is_poe2();
        let look = Look::new(poe2, tip.rarity);
        let detail = detail::detail(data, item);
        let kw = keywords(poe2);
        let line = |spans: Vec<Span>| Rc::new(lay(&spans, LINE_FACE, MAX - 2. - 28., false, window));
        let one = |label: &str, value: &str| line(vec![span(label, LINE_FACE, look.label), span(value, LINE_FACE, look.value)]);
        let part = |p: &PropPart, linked: bool| {
            let color = match p.tone {
                Tone::Label => look.label,
                Tone::Value => look.value,
                Tone::Aug => look.aug,
                Tone::Fire => c(0xd9543f),
                Tone::Cold => c(0x6a9fd8),
                Tone::Lightning => c(0xffd700),
                Tone::Chaos => c(0xd02090),
            };
            if linked && p.tone == Tone::Label { kw.spans(&p.text, LINE_FACE, color) } else { vec![span(p.text.as_str(), LINE_FACE, color)] }
        };

        let mut blocks = vec![];
        let lines = |l: Vec<Rc<Rich>>, blocks: &mut Vec<Block>| if !l.is_empty() { blocks.push(Block::Lines(l)) };
        let worded: Vec<String> = detail.implicits.iter().chain(detail.groups.iter().flat_map(|g| &g.lines)).map(|l| l.parts.iter().filter(|p| !p.range && !p.raw).map(|p| p.text.as_str()).collect()).collect();
        let base = if tip.base.is_empty() { &tip.name } else { &tip.base };
        let base = data.items_by_ref(woke_core::data::Namespace::Item, base.split(" (").next().unwrap_or(base)).and_then(|l| l.first()?.armour.clone());
        let adds_up = |l: &[PropPart]| {
            let label = l.first().filter(|p| p.tone == Tone::Label)?.text.trim_end().trim_end_matches(':');
            inspect::steps(label, &l[1..].iter().map(|p| p.text.as_str()).collect::<String>(), &worded, tip.quality.unwrap_or(0.), base.as_ref()).map(Arc::new)
        };
        lines(detail.props.iter().map(|l| {
            let say = adds_up(l);
            line(l.iter().flat_map(|p| part(p, true)).map(|s| if say.is_some() { Span { say: say.clone(), ..s } } else { s }).collect())
        }).collect(), &mut blocks);
        if !detail.requires.is_empty() { lines(vec![line(detail.requires.iter().flat_map(|p| part(p, false)).collect())], &mut blocks) }
        let groups: Vec<Vec<char>> = tip.sockets.to_lowercase().split(' ').map(|g| g.chars().filter(|c| "rgbw".contains(*c)).collect()).filter(|g: &Vec<char>| !g.is_empty()).collect();
        if !groups.is_empty() {
            let (count, full) = link_text(&groups);
            blocks.push(Block::Sockets { label: line(vec![span("Sockets:", LINE_FACE, look.label)]), count, full, groups });
        }
        if let Some(level) = tip.item_level.filter(|l| *l != 0.) { lines(vec![one("Item Level: ", &level.to_string())], &mut blocks) }
        lines(tip.granted_skills.iter().map(|g| one("Grants Skill: ", g)).collect(), &mut blocks);

        let spots = clusters(item);
        let (enchants, own): (Vec<_>, Vec<_>) = detail.implicits.iter().partition(|l| l.kind == LineKind::Enchant);
        for set in [enchants, own] {
            let groups: Vec<Group> = set.into_iter().map(|l| Group::read("", &[l], look, kw, &spots, window)).collect();
            if !groups.is_empty() { blocks.push(Block::Mods(groups)) }
        }
        let mut mods: Vec<Group> = vec![];
        for (i, g) in detail.groups.iter().enumerate() {
            let all: Vec<_> = g.lines.iter().collect();
            let gap = if i == 0 { 0. } else if g.heading.is_empty() || detail.groups[i - 1].heading.is_empty() { 8. } else { 6. };
            // Lines with no name to share, as on a unique, each stand alone.
            let sets: Vec<&[_]> = if g.heading.is_empty() { all.chunks(1).collect() } else { vec![&all[..]] };
            for (n, set) in sets.into_iter().enumerate() {
                let mut group = Group::read(&g.heading, set, look, kw, &spots, window);
                group.gap = if n == 0 { gap } else { 0. };
                mods.push(group);
            }
        }
        if !mods.is_empty() { blocks.push(Block::Mods(mods)) }

        let mut tail = vec![];
        let mut mark = |on: bool, text: &str, color: Rgba| if on { tail.push(line(vec![span(text, LINE_FACE, color)])) };
        mark(detail.fractured, "Fractured Item", MOD_FRACTURED);
        mark(detail.synthesised, "Synthesised Item", look.label);
        mark(tip.mirrored, "Mirrored", look.aug);
        mark(tip.corrupted, if tip.twice_corrupted { "Twice Corrupted" } else { "Corrupted" }, look.corrupted);
        lines(tail, &mut blocks);

        let small = |spans: Vec<Span>| Rc::new(lay(&spans, FOOT_FACE, MAX, false, window));
        let foot = (!detail.foot.is_empty()).then(|| Foot {
            stats: detail.foot.iter().map(|s| small(vec![span(format!("{} ", s.label), FOOT_FACE, look.label), span(s.value.as_str(), FOOT_FACE, look.value)])).collect(),
            note: (!detail.foot_note.is_empty()).then(|| small(vec![span(detail.foot_note, FOOT_FACE, FAINT)])),
        });
        let head = Head::read(&tip, &look, window);
        let inner = blocks.iter().map(|b| b.width(window)).chain([head.width(), foot.as_ref().map_or(0., Foot::width)]).fold(0., f32::max);
        ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot, strip: None }
    }
}

impl ItemTip {
    /// More lines under its own.
    fn add(&mut self, groups: Vec<Vec<Vec<(String, Rgba)>>>, window: &Window) {
        let kw = keywords(self.look.poe2);
        for g in groups {
            let block = Block::Lines(g.into_iter().map(|l| {
                let spans: Vec<Span> = l.into_iter().flat_map(|(t, ink)| if ink == MAGIC { kw.spans(&t, LINE_FACE, ink) } else { vec![span(t, LINE_FACE, ink)] }).collect();
                Rc::new(lay(&spans, LINE_FACE, MAX - 2. - 28., false, window))
            }).collect());
            self.w = self.w.max((block.width(window) + 2.).ceil()).min(MAX);
            self.blocks.push(block);
        }
    }
}

impl Block {
    fn width(&self, window: &Window) -> f32 {
        match self {
            Block::Lines(l) => l.iter().map(|l| l.w).fold(0., f32::max) + 28.,
            Block::Ladder(rows) => (0..3).map(|i| rows.iter().map(|r| r[i].w).fold(0., f32::max)).sum::<f32>() + 24. + 28.,
            Block::Mods(g) => g.iter().map(Group::width).fold(0., f32::max),
            Block::Sockets { label, count, groups, .. } => {
                let count = lay(&[span(count.as_str(), Face { size: 11.5, ..NUMBER_FACE }, FG)], LINE_FACE, MAX, false, window).w + 14.;
                let group = |g: &Vec<char>| if g.len() > 1 { 24. * g.len() as f32 + 2. } else { 18. };
                28. + label.w + count + groups.iter().map(group).sum::<f32>() + 14. * (groups.len() + 1) as f32
            }
        }
    }
    fn draw(&self) -> Div {
        let body = div().relative().flex().flex_col().items_center().px(px(14.)).py(px(5.));
        match self {
            Block::Lines(l) => body.child(stack(l, true)),
            Block::Ladder(rows) => {
                let column = |i: usize| div().flex().flex_col().gap(px(1.)).children(rows.iter().map(|r| r[i].draw()));
                body.child(div().w_full().flex().gap(px(12.)).child(column(0)).child(column(1).flex_1()).child(column(2)))
            }
            Block::Mods(g) => body.px(px(6.)).items_stretch().children(g.iter().map(Group::draw)),
            Block::Sockets { label, count, full, groups } => {
                let count = div().flex_none().num(SM).font_weight(FontWeight::SEMIBOLD).line_height(px(17.25)).px(px(6.)).border_1().map(|d| if *full {
                    d.text_color(c(0x1a1209)).bg(vertical(c(0xe8c470), c(0xa8792a))).border_color(c(0x7a5518))
                } else {
                    d.text_color(c(0xe8dcc0)).bg(c(0x0f0b07)).border_color(c(0x3a2c18))
                }).child(count.clone());
                body.child(div().flex().items_center().justify_center().gap(px(14.)).child(label.draw()).child(count).children(groups.iter().map(|g| socket_group(g))))
            }
        }
    }
}

impl Foot {
    fn width(&self) -> f32 {
        let parts = self.stats.iter().chain(&self.note);
        24. + parts.clone().map(|p| p.w).sum::<f32>() + 8. * parts.count().saturating_sub(1) as f32
    }
    fn draw(&self, look: &Look) -> Div {
        div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(2.)).px(px(12.)).py(px(6.)).bg(ca(0xffffff, 0.03)).border_t_1().border_color(ca(look.edge, 0.4))
            .children(self.stats.iter().map(Rich::draw_plain)).children(self.note.iter().map(|n| div().ml_auto().child(n.draw_plain())))
    }
}

impl Render for ItemTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let look = self.look;
        look.shell(self.w).child(self.head.draw(&look))
            .children(self.blocks.iter().enumerate().map(|(i, b)| b.draw().when(i > 0, |d| d.child(look.separator()))))
            .children(self.foot.as_ref().map(|f| f.draw(&look)))
            .children(self.strip.as_ref().map(|s| s.draw(look.edge)))
    }
}

/// Whether a listing's row has a tooltip: currency and the like have none,
/// and neither has a PoE 1 gem.
pub fn has_item_tip(data: &GameData, item: &Value) -> bool {
    tip_item(item).is_some() || (data.is_poe2() && gem::is_gem(item))
}

/// For a listing row's `.tooltip(...)`. `item` is the listing's `item` as the
/// trade site sent it. Ask `has_item_tip` first: an item without one draws nothing.
pub fn item_tip(data: Arc<GameData>, item: Arc<Value>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        let view = bare(&data, &item, window, cx);
        wrap(view, data.is_poe2(), cx)
    }
}
/// Without what stands around every tooltip: for one inside another.
pub(crate) fn bare(data: &GameData, item: &Value, window: &mut Window, cx: &mut App) -> AnyView {
    if let Some(tip) = tip_item(item) {
        let mut view = ItemTip::read(data, item, tip, window);
        if item["byName"] == true && let (Some(name), Some(tips)) = (item["name"].as_str(), crate::related::tips_ready(data)) {
            let asked = cx.try_global::<crate::ties::Ties>().and_then(crate::name_facts::Asked::now);
            view.add(crate::name_facts::unique(data, tips, name, item["kind"].as_str(), asked.as_ref()), window);
        }
        return cx.new(|_| view).into();
    }
    let gem = data.is_poe2().then(|| gem::GemView::read(item, window)).flatten();
    match gem {
        Some(view) => cx.new(|_| view).into(),
        None => cx.new(|_| gpui::EmptyView).into(),
    }
}

/// A mod row's tiers (`ladder`: each tier's name, values and item level, with its colour).
pub(crate) fn ladder_tip(poe2: bool, name: &str, sub: &str, ladder: &[([String; 3], Rgba)], sections: [Vec<(String, Rgba, Face)>; 2], window: &mut Window, cx: &mut App) -> AnyView {
    let look = Look::new(poe2, "NORMAL");
    let head = Head::read(&TipItem { name: name.to_owned(), ..TipItem::default() }, &look, window);
    let line = |text: &str, face: Face, color: Rgba| Rc::new(lay(&[span(text, face, color)], face, MAX - 2. - 28., false, window));
    let cell = |text: &String, color: Rgba| Rc::new(lay(&[span(text.as_str(), FOOT_FACE, color)], FOOT_FACE, MAX, true, window));
    let mut blocks = vec![Block::Lines(vec![line(sub, LINE_FACE, look.label)]), Block::Ladder(ladder.iter().map(|(t, color)| [cell(&t[0], *color), cell(&t[1], *color), cell(&t[2], *color)]).collect())];
    blocks.extend(sections.iter().filter(|s| !s.is_empty()).map(|s| Block::Lines(s.iter().map(|(t, color, face)| line(t, *face, *color)).collect())));
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
    let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None };
    let view = cx.new(|_| view).into();
    wrap(view, poe2, cx)
}

/// A tooltip from words alone, for a row that names an item no listing holds:
/// `frame` is its picture set ("currency", "unique", ...), each section its
/// lines with their colours.
pub fn words_tip(poe2: bool, frame: &'static str, name: String, sections: Vec<Vec<(String, Rgba)>>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        let mut look = Look::new(poe2, "NORMAL");
        let (color, edge) = match frame {
            "currency" => (CURRENCY, 0xaa9e82),
            "unique" => (if poe2 { c(0xcf7745) } else { UNIQUE }, 0xaf6025),
            "gem" => (GEM, 0x1ba29b),
            "rare" => (if poe2 { c(0xeedc99) } else { RARE }, 0xffff77),
            "magic" => (MAGIC, 0x8888ff),
            _ => (NORMAL, 0xc8c8c8),
        };
        (look.frame, look.name, look.edge) = (frame, color, edge);
        let tip = TipItem { name: name.clone(), ..TipItem::default() };
        const WIDE: f32 = 420.;
        let blocks: Vec<Block> = sections.iter().filter(|s| !s.is_empty()).map(|s| {
            Block::Lines(s.iter().map(|(text, color)| Rc::new(lay(&[span(text.as_str(), LINE_FACE, *color)], LINE_FACE, WIDE, false, window))).collect())
        }).collect();
        let head = Head::read(&tip, &look, window);
        let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
        let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None };
        let view = cx.new(|_| view).into();
        wrap(view, poe2, cx)
    }
}
/// A passive's, for `woke_ui::parts::passive::set`. Its stats have the game's underlined words.
pub fn passive_tip(poe2: bool, of: &passive::Passive, window: &mut Window, cx: &mut App) -> AnyView {
    use passive::Frame::*;
    let look = Look::new(poe2, match of.frame { Keystone => "UNIQUE", Notable | Jewel | Ascendancy => "RARE", Small => "NORMAL" });
    let kw = keywords(poe2);
    let line = |spans: &[Span]| Rc::new(lay(spans, LINE_FACE, 420., false, window));
    let stats: Vec<_> = of.stats.iter().flat_map(|s| s.lines()).filter(|l| !l.is_empty()).map(|l| line(&kw.spans(l, LINE_FACE, MAGIC))).collect();
    let note: Vec<_> = of.note.lines().map(|l| line(&[span(l, LINE_FACE, look.label)])).collect();
    let blocks: Vec<Block> = [stats, note].into_iter().filter(|l| !l.is_empty()).map(Block::Lines).collect();
    let head = Head::read(&TipItem { name: of.name.to_string(), ..TipItem::default() }, &look, window);
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
    let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None };
    let view = cx.new(|_| view).into();
    wrap(view, poe2, cx)
}
