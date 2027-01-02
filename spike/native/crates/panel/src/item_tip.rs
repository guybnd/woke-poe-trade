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
#[path = "item_tip_here.rs"]
pub(crate) mod here;
pub use inspect::{explained, explained_in, explained_on, skill_tip};
pub use here::{Granted, Here, base_in_place, gem_in_place, granted, implicits_of, in_place, is_gear, is_prepared, prepare};
use here::Place;
#[path = "item_tip_mods.rs"]
mod mods;
pub(crate) use mods::spot_box;
#[path = "item_tip_list.rs"]
pub(crate) mod list;
#[path = "item_tip_stack.rs"]
pub(crate) mod stack;
#[path = "item_tip_text.rs"]
pub(crate) mod text;

use gpui::{AnyElement, AnyView, App, Bounds, Context, Div, FontWeight, Pixels, Rgba, Window, canvas, div, prelude::*, px};
use inspect::wrap;
use mods::{Group, clusters};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use crate::tables::{self, Table};
use text::*;
use woke_core::GameData;
use woke_net::table::detail::{self, ImplicitTable, LineKind, PropPart, Tone};
use woke_net::related::tips::GRANTS;
use woke_net::table::tip::{TipItem, tip_item};
use woke_ui::{art, parts::{item_bar, passive}};
use woke_ui::theme::*;
use woke_ui::widgets::picture;

/// Where the game data is: the folder with `data` in it. Before the first tooltip, and
/// again when newer data or the other game's is used: what was read of the last is dropped.
/// Without it the tooltip has no underlined keywords and no altar or corruption marks.
pub fn set_data_root(public: PathBuf) { tables::use_root(public) }
fn data_file(root: &Path, path: &str) -> Option<String> { std::fs::read_to_string(root.join("data").join(path)).ok() }
/// A big one, of which only what is asked for is read.
fn data_records(root: &Path, path: &str, inside: Option<&str>) -> Option<woke_core::data::Records> { woke_core::data::Records::open(&root.join("data").join(path), inside).ok() }

/// The files a tooltip reads, each on the first tooltip that needs it.
fn keywords(poe2: bool) -> Arc<Keywords> {
    static BOTH: [Table<Keywords>; 2] = [Table::new(), Table::new()];
    BOTH[poe2 as usize].get_or_read(|root| Keywords::read(&data_file(root, if poe2 { "poe2/keywords.json" } else { "tips/keywords.json" })?)).unwrap_or_default()
}
/// A weapon base as it drops: its damage, speed and crit. Reads the file the first time.
pub(crate) fn weapon_of(poe2: bool, base: &str) -> Option<woke_core::weapon::WeaponStats> {
    use woke_core::weapon::Weapons;
    static BOTH: [Table<Weapons>; 2] = [Table::new(), Table::new()];
    BOTH[poe2 as usize].get_or_read(|root| Weapons::load(root, poe2).ok())?.stats(base, base, std::iter::empty(), 0)
}
fn implicits() -> Arc<ImplicitTable> {
    static TABLE: Table<ImplicitTable> = Table::new();
    TABLE.get_or_read(|root| ImplicitTable::read(&data_file(root, "implicit-sources.json")?).ok()).unwrap_or_default()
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
    /// One of the game's frames by its name, for what has no rarity.
    fn framed(poe2: bool, frame: &'static str) -> Look {
        let look = Look::new(poe2, match frame { "unique" => "UNIQUE", "rare" => "RARE", "magic" => "MAGIC", _ => "NORMAL" });
        let (name, edge) = match frame {
            "currency" => (CURRENCY, 0xaa9e82),
            "card" => (DIVINATION, 0x7fb5d6),
            "gem" => (GEM, 0x1ba29b),
            _ => return look,
        };
        Look { frame, name, edge, ..look }
    }
    fn flavour(&self) -> Rgba { if self.poe2 { c(0x9b6b42) } else { UNIQUE } }
    /// Whose pictures its bars are.
    fn kind(&self) -> &'static str { if self.relic { "relic" } else { self.frame } }
    /// The tooltip's box: its ground, edge and shadow.
    fn shell(&self, w: f32) -> Div {
        let ground = if self.poe2 { ca(0x0a0a0a, 0.97) } else { TIP_BG };
        let edge = if self.poe2 { ca(0xffffff, 0.06) } else { ca(self.edge, 0.55) };
        div().relative().flex().flex_col().flex_none().w(px(w)).bg(ground).border_1().border_color(edge).shadow(vec![shadow(0., 6., 24., 0., ca(0, 0.7), false)])
    }
    /// The line between two sections: the game's own, or one that fades out at both ends.
    fn separator(&self) -> AnyElement {
        // PoE 1 has no relic line.
        item_bar::section_line((!self.relic || self.poe2).then_some(self.kind()), self.poe2, c(self.edge))
    }
}

struct Head { lines: Vec<Rc<Rich>>, pad: f32, least: f32, influences: Vec<String> }

enum Block {
    /// Lines of words, one under the other.
    Lines(Vec<Rc<Rich>>),
    Sockets { label: Rc<Rich>, count: String, full: bool, groups: Vec<Vec<char>> },
    Mods(Vec<Group>),
    /// What it does on each kind of gear.
    Slots(stack::Rows),
    /// Goes on from the one above it: no line between them.
    On(Box<Block>),
    /// Names with their prices, on a ground of their own.
    List(list::Lines),
    /// A mod's tiers in three columns: which, its values, the item level it needs.
    Ladder(Vec<[Rc<Rich>; 3]>),
}

struct Foot { /** With whether the top says it already. */ stats: Vec<(Rc<Rich>, bool)>, note: Option<Rc<Rich>> }
/// What a tooltip has only with Alt, and how wide it then has to be. 0: it has none.
#[derive(Clone, Copy, Default)]
struct More { bonded: f32, names: f32, /** A foot with something the top says already. */ foot: f32 }
/// What is drawn of those.
#[derive(Clone, Copy)]
struct Shown { bonded: bool, names: bool }
/// This number of the foot stands at the top already.
fn repeats(d: &detail::Detail, s: &detail::FootStat) -> bool {
    let number = |t: &str| t.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect::<String>();
    d.foot_note.is_empty() && d.props.iter().any(|l| {
        let Some((label, value)) = l.split_first() else { return false };
        label.text.contains(s.label) && number(&value.iter().map(|p| p.text.as_str()).collect::<String>()) == number(&s.value)
    })
}

struct ItemTip { look: Look, w: f32, head: Head, blocks: Vec<Block>, foot: Option<Foot>, strip: Option<Rc<named::Priced>>, /** What waits for Alt. */ more: More, /** As wide as it can be. */ max: f32, /** Drawn in place, where the pointer reaches its words. */ live: bool }

impl Head {
    fn read(tip: &TipItem, look: &Look, max: f32, window: &Window) -> Head {
        let names: Vec<&str> = [tip.name.as_str(), tip.base.as_str()].into_iter().filter(|n| !n.is_empty()).collect();
        let double = names.len() > 1;
        let pad = if double { 46. } else { 34. };
        let lines = names.iter().enumerate().map(|(i, n)| {
            let f = if i == 0 { NAME_FACE } else { LINE_FACE };
            Rc::new(lay(&[span(*n, f, look.name)], f, max - 2. - 2. * pad, false, window))
        }).collect();
        Head { lines, pad, least: if double { 54. } else { 34. }, influences: tip.influences.iter().take(2).cloned().collect() }
    }
    fn width(&self) -> f32 {
        self.lines.iter().map(|l| l.w).fold(0., f32::max) + 2. * self.pad
    }
    fn draw(&self, look: &Look) -> Div {
        div().relative().flex().flex_col().items_center().justify_center().min_h(px(self.least)).py(px(2.))
            .child(item_bar::name_bar(Some(look.kind()), self.lines.len() > 1, look.poe2, c(look.edge)))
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
/// The same small enough for a line of text.
pub(crate) fn small_sockets(colours: &[char]) -> Div {
    div().flex().items_center().children(colours.iter().enumerate().map(|(i, ch)| {
        let ink = match ch { 'r' => c(0xc8463d), 'g' => c(0x59a64a), 'b' => c(0x4a78d0), _ => c(0xd9d4c8) };
        div().flex().items_center().when(i > 0, |d| d.child(div().w(px(4.)).h(px(2.)).bg(c(0xa8884f)))).child(div().size(px(9.)).rounded_full().border_2().border_color(ink).bg(c(0x050403)))
    }))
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
    fn read(data: &GameData, item: &Value, tip: TipItem, place: &Place, window: &Window) -> ItemTip {
        let poe2 = data.is_poe2();
        let look = Look::new(poe2, tip.rarity);
        let detail = detail::detail(data, item);
        let kw = keywords(poe2);
        let max = place.max;
        let line = |spans: Vec<Span>| Rc::new(lay(&spans, LINE_FACE, max - 2. - 28., false, window));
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
        // By name its numbers are ranges, which no steps lead to and no roll stands out in.
        let by_name = item["byName"] == true;
        let place = &place.clone().of_ranges(by_name);
        let adds_up = |l: &[PropPart]| {
            if by_name { return None }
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
        lines(tip.granted_skills.iter().map(|g| {
            let color = place.shade(&format!("{GRANTS}{g}")).unwrap_or(look.value);
            line([vec![span(GRANTS, LINE_FACE, look.label)], kw.line(g, LINE_FACE, color, here::granted_on(&format!("{GRANTS}{g}"), &worded, poe2).as_ref())].concat())
        }).collect(), &mut blocks);

        let spots = clusters(item);
        let (enchants, own): (Vec<_>, Vec<_>) = detail.implicits.iter().partition(|l| l.kind == LineKind::Enchant);
        for set in [enchants, own] {
            let groups: Vec<Group> = set.into_iter().map(|l| Group::read("", &[l], look, &kw, &spots, place, window)).collect();
            if !groups.is_empty() { blocks.push(Block::Mods(groups)) }
        }
        let mut mods: Vec<Group> = vec![];
        for (i, g) in detail.groups.iter().enumerate() {
            let all: Vec<_> = g.lines.iter().collect();
            let gap = if i == 0 { 0. } else if g.heading.is_empty() || detail.groups[i - 1].heading.is_empty() { 8. } else { 6. };
            // Lines with no name to share, as on a unique, each stand alone.
            let sets: Vec<&[_]> = if g.heading.is_empty() { all.chunks(1).collect() } else { vec![&all[..]] };
            for (n, set) in sets.into_iter().enumerate() {
                let mut group = Group::read(&g.heading, set, look, &kw, &spots, place, window);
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
        mark(tip.sanctified, "Sanctified", woke_ui::theme::c(0xf2dc96));
        mark(tip.corrupted, if tip.twice_corrupted { "Twice Corrupted" } else { "Corrupted" }, look.corrupted);
        lines(tail, &mut blocks);

        let small = |spans: Vec<Span>| Rc::new(lay(&spans, FOOT_FACE, MAX, false, window));
        let foot = (!detail.foot.is_empty()).then(|| Foot {
            stats: detail.foot.iter().map(|s| (small(vec![span(format!("{} ", s.label), FOOT_FACE, look.label), span(s.value.as_str(), FOOT_FACE, look.value)]), repeats(&detail, s))).collect(),
            note: (!detail.foot_note.is_empty()).then(|| small(vec![span(detail.foot_note, FOOT_FACE, FAINT)])),
        });
        let head = Head::read(&tip, &look, max, window);
        let inner = blocks.iter().map(|b| b.width(window)).chain([head.width(), foot.as_ref().map_or(0., |f| f.width(false))]).fold(0., f32::max);
        let fit = |inner: f32| (inner + 2.).ceil().clamp(MIN.min(max), max);
        let need = |of: fn(&Group) -> bool| Some(blocks.iter().map(|b| b.need(of)).fold(0., f32::max)).filter(|w| *w > 0.).map_or(0., fit);
        let more = More { bonded: need(|g| g.bonded), names: need(|g| g.waits), foot: foot.as_ref().filter(|f| f.stats.iter().any(|s| s.1)).map_or(0., |f| fit(f.width(true))) };
        ItemTip { w: fit(inner), more, look, head, blocks, foot, strip: None, max, live: place.here }
    }
}

impl ItemTip {
    /// More lines under its own.
    fn add(&mut self, groups: Vec<Vec<Vec<(String, Rgba)>>>, window: &Window) {
        let kw = keywords(self.look.poe2);
        for g in groups {
            let block = Block::Lines(g.into_iter().map(|l| {
                let spans: Vec<Span> = l.into_iter().flat_map(|(t, ink)| if ink == MAGIC { kw.spans(&t, LINE_FACE, ink) } else { vec![span(t, LINE_FACE, ink)] }).collect();
                Rc::new(lay(&spans, LINE_FACE, self.max - 2. - 28., false, window))
            }).collect());
            self.push(block, window);
        }
    }
    fn push(&mut self, block: Block, window: &Window) {
        self.w = self.w.max((block.width(window) + 2.).ceil()).min(self.max);
        self.blocks.push(block);
    }
    /// Its price, as the last row of its box.
    fn sell(&mut self, price: Option<Rc<named::Priced>>) {
        if price.is_some() { self.w = self.w.max(named::ROOM).min(self.max) }
        self.strip = price;
    }
}

impl Block {
    fn width(&self, window: &Window) -> f32 {
        match self {
            Block::Lines(l) => l.iter().map(|l| l.w).fold(0., f32::max) + 28.,
            Block::Ladder(rows) => (0..3).map(|i| rows.iter().map(|r| r[i].w).fold(0., f32::max)).sum::<f32>() + 24. + 28.,
            Block::Slots(r) => r.width(),
            Block::List(l) => l.width(),
            Block::On(b) => b.width(window),
            Block::Mods(g) => g.iter().filter(|g| !g.bonded).map(|g| g.width(false)).fold(0., f32::max),
            Block::Sockets { label, count, groups, .. } => {
                let count = lay(&[span(count.as_str(), BADGE_FACE, FG)], LINE_FACE, MAX, false, window).w + 14.;
                let group = |g: &Vec<char>| if g.len() > 1 { 24. * g.len() as f32 + 2. } else { 18. };
                28. + label.w + count + groups.iter().map(group).sum::<f32>() + 14. * (groups.len() + 1) as f32
            }
        }
    }
    /// What these mods of it need with all they have, 0 for none.
    fn need(&self, of: fn(&Group) -> bool) -> f32 { if let Block::Mods(g) = self { g.iter().filter(|g| of(g)).map(|g| g.width(true)).fold(0., f32::max) } else { 0. } }
    /// Something is left of it without its Bonded lines.
    fn shows(&self, bonded: bool) -> bool { bonded || !matches!(self, Block::Mods(g) if g.iter().all(|g| g.bonded)) }
    /// `live`: in place, and in which game.
    fn draw(&self, live: Option<bool>, shown: Shown) -> Div {
        let body = div().relative().flex().flex_col().items_center().px(px(14.)).py(px(5.));
        match self {
            Block::Lines(l) => match live { Some(poe2) => body.child(stack_live(l, poe2)), None => body.child(stack(l, true)) },
            Block::Ladder(rows) => {
                let column = |i: usize| div().flex().flex_col().gap(px(1.)).children(rows.iter().map(|r| r[i].draw()));
                body.child(div().w_full().flex().gap(px(12.)).child(column(0)).child(column(1).flex_1()).child(column(2)))
            }
            Block::Slots(r) => body.child(r.draw()),
            Block::List(l) => return l.draw(),
            Block::On(b) => return b.draw(live, shown).pt(px(0.)),
            Block::Mods(g) => body.px(px(6.)).items_stretch().children(g.iter().filter(|g| shown.bonded || !g.bonded).map(|g| g.draw(live, shown.names))),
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
    /// `all`: with what the top says already.
    fn parts(&self, all: bool) -> impl Iterator<Item = &Rc<Rich>> + Clone { self.stats.iter().filter(move |s| all || !s.1).map(|s| &s.0) }
    fn width(&self, all: bool) -> f32 {
        let parts = self.parts(all).chain(&self.note);
        24. + parts.clone().map(|p| p.w).sum::<f32>() + 8. * parts.count().saturating_sub(1) as f32
    }
    fn draw(&self, look: &Look, all: bool) -> Div {
        div().flex().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(2.)).px(px(12.)).py(px(6.)).bg(ca(0xffffff, 0.03)).border_t_1().border_color(ca(look.edge, 0.4))
            .children(self.parts(all).map(Rich::draw_plain)).children(self.note.iter().map(|n| div().ml_auto().child(n.draw_plain())))
    }
}

impl Render for ItemTip {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look;
        let live = self.live.then_some(look.poe2);
        let More { bonded, names, foot } = self.more;
        let always = bonded > 0. && (self.live || cx.try_global::<crate::ties::Ties>().and_then(|t| t.kit.as_ref()).is_some_and(|k| k.player().bonded_always));
        let all = self.live || woke_ui::kept::shows_all(w);
        if !self.live && (bonded > 0. && !always || names > 0. || foot > 0.) { woke_ui::kept::says() }
        let shown = Shown { bonded: always || all, names: all };
        let wide = [(shown.bonded, bonded), (all, names), (all, foot)].into_iter().filter(|s| s.0).fold(self.w, |w, s| w.max(s.1));
        look.shell(wide).child(self.head.draw(&look))
            .children(self.blocks.iter().filter(|b| b.shows(shown.bonded)).enumerate().map(|(i, b)| b.draw(live, shown).when(i > 0 && !matches!(b, Block::On(_) | Block::List(_)), |d| d.child(look.separator()))))
            .children(self.foot.as_ref().filter(|f| f.parts(all).next().is_some()).map(|f| f.draw(&look, all)))
            .children(self.strip.as_ref().map(|s| s.draw(look.edge, w)))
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
pub(crate) fn bare(data: &Arc<GameData>, item: &Value, window: &mut Window, cx: &mut App) -> AnyView {
    let view = bare_now(data, item, window, cx);
    let poe2 = data.is_poe2();
    if !here::waits(item, poe2) { return view }
    // Drawn again once what its skill says is read.
    let (data, item) = (data.clone(), item.clone());
    cx.new(|cx| {
        let done = cx.background_spawn(async move { named::read(poe2) });
        cx.spawn(async move |this: gpui::WeakEntity<Late>, cx| { done.await; let _ = this.update(cx, |_, cx| cx.notify()); }).detach();
        Late { view, of: Some((data, item)) }
    }).into()
}
struct Late { view: AnyView, of: Option<(Arc<GameData>, Value)> }
impl Render for Late {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((data, item)) = self.of.take_if(|o| named::is_read(o.0.is_poe2())) { self.view = bare_now(&data, &item, w, cx) }
        self.view.clone()
    }
}
fn bare_now(data: &GameData, item: &Value, window: &mut Window, cx: &mut App) -> AnyView {
    // A unique by name whose mods are all from a pool has none of its own.
    let pooled = || item["byName"].as_bool().filter(|b| *b).map(|_| TipItem { rarity: "UNIQUE", name: item["name"].as_str().unwrap_or("").into(), base: item["baseType"].as_str().unwrap_or("").into(), ..TipItem::default() });
    if let Some(tip) = tip_item(item).or_else(pooled) {
        let view = here::read(data, item, tip, &Place::default(), window, cx);
        return cx.new(|_| view).into();
    }
    let gem = data.is_poe2().then(|| gem::GemView::read(item, window)).flatten();
    match gem {
        Some(view) => cx.new(|_| view).into(),
        None => cx.new(|_| gpui::EmptyView).into(),
    }
}

/// What a row adds to its item's tooltip: groups of lines, its own words, a list, a price.
#[derive(Default)]
pub(crate) struct Added<'a> { pub more: &'a [Vec<Vec<(String, Rgba)>>], pub note: Option<&'a str>, pub list: Option<&'a list::List>, pub price: Option<Rc<named::Priced>> }
/// An item's tooltip with those in the same box. False: it is one that can't take them.
pub(crate) fn finish(view: &AnyView, with: Added, window: &Window, cx: &mut App) -> bool {
    let Ok(tip) = view.clone().downcast::<ItemTip>() else { return false };
    tip.update(cx, |t, _| {
        t.add(with.more.to_vec(), window);
        if let Some(n) = with.note { t.add(vec![n.lines().map(|l| vec![(l.to_string(), DIM)]).collect()], window) }
        if let Some(l) = with.list { t.push(Block::List(list::Lines::read(l, &t.look, t.max, window)), window) }
        t.sell(with.price);
    });
    true
}

/// A mod row's tiers (`ladder`: each tier's name, values and item level, with its colour).
pub(crate) fn ladder_tip(poe2: bool, name: &str, sub: &str, ladder: &[([String; 3], Rgba)], sections: [Vec<(String, Rgba, Face)>; 2], window: &mut Window, cx: &mut App) -> AnyView {
    let look = Look::new(poe2, "NORMAL");
    let head = Head::read(&TipItem { name: name.to_owned(), ..TipItem::default() }, &look, MAX, window);
    let line = |text: &str, face: Face, color: Rgba| Rc::new(lay(&[span(text, face, color)], face, MAX - 2. - 28., false, window));
    let cell = |text: &String, color: Rgba| Rc::new(lay(&[span(text.as_str(), FOOT_FACE, color)], FOOT_FACE, MAX, true, window));
    let mut blocks = vec![Block::Lines(vec![line(sub, LINE_FACE, look.label)]), Block::Ladder(ladder.iter().map(|(t, color)| [cell(&t[0], *color), cell(&t[1], *color), cell(&t[2], *color)]).collect())];
    blocks.extend(sections.iter().filter(|s| !s.is_empty()).map(|s| Block::Lines(s.iter().map(|(t, color, face)| line(t, *face, *color)).collect())));
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
    let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None, more: Default::default(), max: MAX, live: false };
    let view = cx.new(|_| view).into();
    wrap(view, poe2, cx)
}

/// A tooltip from words alone, for a row that names an item no listing holds:
/// `frame` is its picture set ("currency", "unique", ...), each section its
/// lines with their colours.
pub fn words_tip(poe2: bool, frame: &'static str, name: String, sections: Vec<Vec<(String, Rgba)>>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| { let view = bare_words(poe2, frame, &name, &sections, window, cx); wrap(view, poe2, cx) }
}
pub(crate) fn bare_words(poe2: bool, frame: &'static str, name: &str, sections: &[Vec<(String, Rgba)>], window: &mut Window, cx: &mut App) -> AnyView {
    let look = Look::framed(poe2, frame);
    let tip = TipItem { name: name.to_owned(), ..TipItem::default() };
    const WIDE: f32 = 420.;
    let blocks: Vec<Block> = sections.iter().filter(|s| !s.is_empty()).map(|s| {
        Block::Lines(s.iter().map(|(text, color)| Rc::new(lay(&[span(text.as_str(), LINE_FACE, *color)], LINE_FACE, WIDE, false, window))).collect())
    }).collect();
    let head = Head::read(&tip, &look, MAX, window);
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
    let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None, more: Default::default(), max: MAX, live: false };
    cx.new(|_| view).into()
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
    let head = Head::read(&TipItem { name: of.name.to_string(), ..TipItem::default() }, &look, MAX, window);
    let inner = blocks.iter().map(|b| b.width(window)).chain([head.width()]).fold(0., f32::max);
    let view = ItemTip { w: (inner + 2.).ceil().clamp(MIN, MAX), look, head, blocks, foot: None, strip: None, more: Default::default(), max: MAX, live: false };
    let view = cx.new(|_| view).into();
    wrap(view, poe2, cx)
}
