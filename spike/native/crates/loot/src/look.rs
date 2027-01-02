//! How each Loot step looks, by section (currency-weights.ts currencyLook).

use crate::cats::{Cat, Kind, Mode};
use crate::currency::Currency;
use crate::doc::{Action, Cond};
use crate::js::round;
use crate::style::{self, Colour, Effect, Icon, Patch, Sound};
use crate::tables::{CatLook, get};
use crate::{Str, act, l, tables_gen as t};

pub type Rgb = [f64; 3];
const WHITE: Rgb = [255.0; 3];
const BLACK: Rgb = [0.0; 3];

pub fn step_actions(step: u8) -> Vec<Action> {
    match step {
        0 => vec![act!("SetFontSize", "18"), act!("DisableDropSound", "True")],
        1 => vec![act!("SetFontSize", "32"), act!("SetTextColor", "235", "210", "150", "255"), act!("SetBorderColor", "106", "95", "68", "255"), act!("SetBackgroundColor", "0", "0", "0", "215")],
        2 => vec![
            act!("SetFontSize", "37"),
            act!("SetTextColor", "255", "219", "111", "255"),
            act!("SetBorderColor", "255", "219", "111", "255"),
            act!("SetBackgroundColor", "51", "44", "22", "255"),
            act!("PlayAlertSound", "2", "180"),
            act!("MinimapIcon", "2", "Yellow", "Circle"),
        ],
        3 => vec![
            act!("SetFontSize", "41"),
            act!("SetTextColor", "0", "0", "0", "255"),
            act!("SetBorderColor", "235", "210", "150", "255"),
            act!("SetBackgroundColor", "255", "190", "0", "255"),
            act!("PlayAlertSound", "3", "250"),
            act!("PlayEffect", "Yellow", "Temp"),
            act!("MinimapIcon", "1", "Yellow", "Circle"),
        ],
        4 => vec![
            act!("SetFontSize", "45"),
            act!("SetTextColor", "0", "0", "0", "255"),
            act!("SetBorderColor", "235", "210", "150", "255"),
            act!("SetBackgroundColor", "255", "93", "27", "255"),
            act!("PlayAlertSound", "3", "300"),
            act!("PlayEffect", "Yellow"),
            act!("MinimapIcon", "0", "Yellow", "Circle"),
        ],
        _ => vec![
            act!("SetFontSize", "45"),
            act!("SetTextColor", "255", "0", "0", "255"),
            act!("SetBorderColor", "255", "0", "0", "255"),
            act!("SetBackgroundColor", "255", "255", "255", "255"),
            act!("PlayAlertSound", "6", "300"),
            act!("PlayEffect", "Red"),
            act!("MinimapIcon", "0", "Red", "Circle"),
        ],
    }
}

fn col(c: Rgb) -> Colour {
    Colour::new(c, 255.0)
}
fn mix(c: Rgb, to: f64, f: f64) -> Rgb {
    c.map(|v| round(v + (to - v) * f))
}
fn vivid(c: Rgb) -> Rgb {
    let g = (c[0] + c[1] + c[2]) / 3.0;
    c.map(|v| round(v + (v - g) * 0.8).min(255.0).max(0.0))
}
fn lum(c: Rgb) -> f64 {
    (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255.0
}
fn tint_dark(c: Rgb, top: f64) -> Rgb {
    let m = c.iter().fold(1.0f64, |a, b| a.max(*b));
    c.map(|v| round(v * top / m))
}

struct Fill {
    decent: (Rgb, Rgb),
    big: (Rgb, Rgb, Rgb),
}
fn fill(kind: Kind) -> Option<Fill> {
    let (decent, big) = match kind {
        Kind::Gems => (([27., 200., 190.], BLACK), ([0., 100., 95.], WHITE, [190., 255., 250.])),
        Kind::Uniques => (([185., 125., 75.], BLACK), ([125., 55., 15.], WHITE, [255., 225., 190.])),
        Kind::Cards => (([120., 200., 255.], BLACK), ([0., 75., 190.], WHITE, [205., 235., 255.])),
        Kind::Fragments => (([195., 145., 255.], BLACK), ([90., 30., 150.], WHITE, [235., 215., 255.])),
        Kind::Maps => ((WHITE, BLACK), (WHITE, BLACK, WHITE)),
        Kind::Special => (([110., 225., 160.], BLACK), ([10., 95., 55.], WHITE, [200., 255., 220.])),
        _ => return None,
    };
    Some(Fill { decent, big })
}
const GOLD_TEXT: [Rgb; 5] = [[170., 140., 70.], [215., 180., 90.], [245., 205., 105.], [255., 225., 140.], [255., 245., 200.]];
const DARK: Rgb = [20., 20., 0.];

/// Text and ground of steps 1 to 4, one ladder per page.
fn ladder(kind: Kind) -> Option<[(Rgb, Rgb); 4]> {
    let rare = [255., 255., 119.];
    let magic = [136., 136., 255.];
    let uniq = [175., 96., 37.];
    Some(match kind {
        Kind::Currency => [([190., 178., 135.], DARK), (BLACK, [210., 178., 135.]), (BLACK, [213., 159., 0.]), (BLACK, [240., 90., 35.])],
        Kind::League => [([190., 200., 215.], DARK), ([190., 200., 215.], [40., 50., 65.]), ([210., 220., 235.], [60., 75., 95.]), (WHITE, [85., 100., 125.])],
        Kind::Flasks => [(magic, DARK), (magic, [40., 40., 10.]), (magic, [70., 70., 15.]), (magic, [100., 100., 20.])],
        Kind::Uniques => [(uniq, DARK), (uniq, [53., 13., 13.]), (uniq, [95., 35., 10.]), ([255., 215., 170.], [125., 55., 15.])],
        Kind::Cards => [([39., 141., 192.], DARK), (BLACK, [39., 141., 192.]), (BLACK, [0., 220., 240.]), (WHITE, [0., 20., 180.])],
        Kind::Fragments => [([175., 120., 230.], DARK), (BLACK, [175., 120., 230.]), (BLACK, [180., 0., 255.]), (WHITE, [110., 0., 170.])],
        Kind::Gems => [([30., 190., 190.], DARK), (BLACK, [30., 190., 190.]), (BLACK, [20., 240., 240.]), ([20., 240., 240.], [6., 0., 60.])],
        Kind::Jewels => [(rare, DARK), (rare, [55., 10., 40.]), (rare, [90., 15., 65.]), (rare, [125., 20., 90.])],
        Kind::Special => [(rare, DARK), (rare, [0., 55., 30.]), (rare, [0., 85., 45.]), (rare, [0., 115., 60.])],
        _ => return None,
    })
}
const LEAGUE_GROUND: [f64; 4] = [64., 76., 88., 100.];

fn page_icon(kind: Kind) -> Option<(Str, Str)> {
    Some(match kind {
        Kind::Currency => (l!("Yellow"), l!("Circle")),
        Kind::Uniques => (l!("Brown"), l!("Star")),
        Kind::Cards => (l!("Blue"), l!("Moon")),
        Kind::Fragments => (l!("Purple"), l!("UpsideDownHouse")),
        Kind::Gems => (l!("Cyan"), l!("Triangle")),
        Kind::Jewels => (l!("Pink"), l!("Diamond")),
        Kind::Special => (l!("White"), l!("Hexagon")),
        Kind::League => (l!("Grey"), l!("Pentagon")),
        Kind::Flasks => (l!("Pink"), l!("Raindrop")),
        _ => return None,
    })
}
/// Currency of a league mechanic, and tablets, keep their own icon colour.
fn mechanic_icon(cat: Cat) -> bool {
    use Cat::*;
    let core = matches!(cat, Orbs | Other | Orbs2 | Essences2 | Omens2 | Runes2 | Cores2 | Idols2 | Augments2 | Legacy2 | Currother2);
    cat == Tablets2 || cat.kind() == Kind::League || (cat.kind() == Kind::Currency && !core)
}
/// High variance while it always shows: one look below Tink whatever the price,
/// so a drop to identify stands out. By price it looks like any other unique.
fn high_variance(cat: Cat, c: &Currency) -> bool {
    cat == Cat::Uniqvar && c.mode(cat) == Mode::Always
}
const HIGH_TEXT: Rgb = [138., 67., 16.];
const HIGH_EDGE: Rgb = [175., 96., 37.];
const HIGH_GROUND: Rgb = [255., 233., 166.];
pub fn classic(cat: Cat, c: &Currency) -> bool {
    !c.vivid() && !high_variance(cat, c) && !matches!(cat, Cat::Uniqchase | Cat::Uniqlinks | Cat::Gold)
}
fn chase_look(c: &Currency) -> &'static crate::tables::ChaseLook {
    let id = c.chase_look.as_deref().unwrap_or("T6");
    t::CHASE_LOOKS.iter().find(|x| x.id == id).unwrap_or(&t::CHASE_LOOKS[0])
}
fn cat_look(cat: Cat) -> &'static CatLook {
    let tables = [t::CAT_LOOK, t::FRAGMENT_LOOK, t::CARD_LOOK, t::UNIQUE_LOOK, t::GEM_LOOK, t::MAP_LOOK, t::JEWEL_LOOK, t::LEAGUE_LOOK, t::SPECIAL_LOOK, t::FLASK_LOOK];
    tables.iter().find_map(|x| get(x, cat.as_str())).or_else(|| get(t::CAT_LOOK, "other")).unwrap()
}

pub struct CatColour {
    pub rgb: Rgb,
    pub color: Str,
    pub shape: Str,
}
pub fn cat_colour(cat: Cat, c: &Currency) -> CatColour {
    let d = cat_look(cat);
    let yellow = l!("Yellow");
    let (text, color) = if high_variance(cat, c) { (HIGH_TEXT, &yellow) } else if cat == Cat::Uniqchase { (chase_look(c).text, &chase_look(c).color) } else { (d.text, &d.color) };
    let own = c.cats.get(cat.as_str());
    let icon = own.and_then(|o| o.icon.as_ref()?.as_ref());
    let page = if classic(cat, c) { page_icon(cat.kind()) } else { None };
    let mechanic = page.is_some() && mechanic_icon(cat);
    let (page_color, page_shape) = page.unzip();
    CatColour {
        rgb: own.and_then(|o| o.text.as_ref()).map_or(text, Colour::rgb),
        color: icon.map(|i| i.color.clone()).or(page_color.filter(|_| !mechanic)).unwrap_or_else(|| color.clone()),
        shape: icon.map(|i| i.shape.clone()).or(page_shape.filter(|_| mechanic || cat != Cat::Gemlineage2)).unwrap_or_else(|| d.shape.clone()),
    }
}

/// A special map's outline says its kind, readable on a white, blue or yellow box.
fn map_edge(cat: Cat) -> Option<Rgb> {
    Some(match cat {
        Cat::Mapend => [215., 85., 0.],
        Cat::Mapguard => [130., 60., 220.],
        Cat::Maporig => [130., 95., 0.],
        Cat::Mapmods => [0., 125., 155.],
        Cat::Mapcorr => [215., 0., 0.],
        Cat::Mapblight => [50., 150., 20.],
        Cat::Mapravaged => [130., 70., 10.],
        _ => return None,
    })
}
/// Maps stay cards: black on a box that `map_floor::tint` colours by rarity, dimmer on a lower step.
/// Unique maps and the styles saved before keep their own.
fn map_card(step: u8, rgb: Rgb, style: Option<&str>, edge: Option<Rgb>) -> Option<(Rgb, Rgb, Rgb)> {
    if !(2..=4).contains(&step) {
        return None;
    }
    Some(match style {
        Some("edge") => (if step == 2 { [205.0; 3] } else { WHITE }, rgb, BLACK),
        Some("dark") => (mix(rgb, 0.0, if step == 4 { 0.62 } else if step == 3 { 0.8 } else { 0.85 }), rgb, if step == 4 || lum(rgb) < 0.45 { WHITE } else { rgb }),
        _ if edge.is_some() => ([[168.; 3], [214.; 3], WHITE][step as usize - 2], edge.unwrap_or(rgb), BLACK),
        _ => {
            let bg = if step == 4 { rgb } else { mix(rgb, 255.0, if step == 3 { 0.3 } else { 0.5 }) };
            (bg, if step == 4 { WHITE } else { mix(rgb, 0.0, if step == 3 { 0.45 } else { 0.35 }) }, if lum(bg) < 0.4 { WHITE } else { BLACK })
        }
    })
}

/// A tablet's box heats up with its price: Small charcoal, Normal umber, Decent bronze, Big ember.
const TABLET_GROUND: [Rgb; 4] = [[18., 17., 16.], [50., 38., 20.], [82., 56., 12.], [120., 50., 10.]];
/// One stone box for every tablet, in both palettes: the outline is its mechanic, the text its rarity (`rarity_text`).
/// Tink stays red on white, with that outline.
fn tablet(step: u8, name: Option<&str>, out: &mut Patch, own_sound: bool, rgb: Rgb, text: Option<Rgb>) {
    let base = style::read(&step_actions(step));
    let m = name.and_then(|n| n.strip_suffix(" Tablet")).and_then(|w| get(t::TABLET_LOOK, w));
    out.border = Some(Some(col(m.map_or(rgb, |m| m.0))));
    if step > 4 {
        return;
    }
    out.text = Some(col(text.unwrap_or([200.0; 3])));
    out.background = Some(col(TABLET_GROUND[step as usize - 1]));
    out.font_size = Some(out.font_size.or(base.font_size).unwrap_or(0.0).max(40.0));
    let had = out.icon.clone().flatten();
    let size = had.as_ref().or(base.icon.as_ref().and_then(|i| i.as_ref())).map_or(1.0, |i| i.size).min(1.0);
    let color = m.map(|m| m.1.clone()).or(had.map(|i| i.color)).unwrap_or(l!("Brown"));
    out.icon = Some(Some(Icon { size, color, shape: l!("Kite") }));
    if !own_sound && step <= 2 {
        out.sound = Some(Some(Sound { id: l!("5"), volume: 250.0 }));
    }
    if let (Some(m), Some(Some(e))) = (m, &mut out.effect) {
        e.color = m.1.clone();
    }
}

/// What a step looks like in a section, laid over the step's own actions.
pub fn look(step: u8, cat: Cat, c: &Currency, name: Option<&str>) -> Patch {
    let mut out = Patch::default();
    if step == 0 {
        return out;
    }
    let CatColour { rgb, color, shape } = cat_colour(cat, c);
    let own = &c.steps[step as usize];
    let base = style::read(&step_actions(step));
    let size = own.icon.as_ref().or(base.icon.as_ref()).and_then(|i| i.as_ref()).map(|i| i.size);
    let effect = own.effect.as_ref().or(base.effect.as_ref()).and_then(|e| e.as_ref());
    let sec = c.cats.get(cat.as_str());
    let sec_text = sec.and_then(|s| s.text.as_ref()).map(Colour::rgb);
    out.font_size = own.font_size;
    out.sound = own.sound.clone();
    let kind = cat.kind();
    let put = |out: &mut Patch, text: Rgb, border: Rgb, background: Colour| {
        out.text = Some(col(text));
        out.border = Some(Some(col(border)));
        out.background = Some(background);
    };
    match step {
        1 => put(&mut out, rgb, mix(rgb, 0.0, 0.55), Colour::new(BLACK, 215.0)),
        2 => {
            let k = vivid(rgb);
            put(&mut out, k, k, col(mix(k, 0.0, 0.8)));
        }
        3 => match fill(kind) {
            Some(f) => put(&mut out, f.decent.1, mix(rgb, 0.0, 0.55), col(f.decent.0)),
            None => put(&mut out, BLACK, rgb, col([255., 190., 0.])),
        },
        4 => match fill(kind) {
            Some(f) => put(&mut out, f.big.1, if sec_text.is_some() { rgb } else { f.big.2 }, col(f.big.0)),
            None => put(&mut out, BLACK, rgb, col([255., 93., 27.])),
        },
        _ => out.border = Some(Some(col(rgb))),
    }
    if let Some(l) = ladder(kind).filter(|_| step <= 4 && classic(cat, c)) {
        let (text, ground) = l[step as usize - 1];
        let league = kind == Kind::League;
        let mine = step == 1 && sec_text.is_some();
        let text = if mine { rgb } else if league && step == 4 { [255., 214., 90.] } else { text };
        let ground = if league {
            let top = if mine { LEAGUE_GROUND[0].min(rgb[0].max(rgb[1]).max(rgb[2]) * 0.4) } else if step == 4 { 70.0 } else { LEAGUE_GROUND[step as usize - 1] };
            tint_dark(rgb, top)
        } else {
            ground
        };
        let edge = if step == 1 || league { rgb } else if lum(ground) < 0.3 { mix(rgb, 255.0, 0.5) } else { mix(rgb, 0.0, 0.35) };
        put(&mut out, text, edge, col(ground));
    }
    if kind == Kind::Maps {
        // Every map's sound is 30% quieter, unless you set the step's yourself.
        if let (None, Some(Some(s))) = (&own.sound, &base.sound) {
            out.sound = Some(Some(Sound { volume: round(s.volume * 0.7), ..s.clone() }));
        }
        if let Some((bg, edge, text)) = map_card(step, rgb, c.map_look.as_deref(), map_edge(cat).map(|e| if c.cats.get(cat.as_str()).is_some_and(|p| p.text.is_some()) { mix(rgb, 0.0, 0.35) } else { e })) {
            put(&mut out, text, edge, col(bg));
        }
    }
    let top = if cat == Cat::Gold { l!("Orange") } else { l!("Red") };
    let shade = if step == 5 { top } else { color.clone() };
    out.icon = Some(size.map(|size| Icon { size, color: shade.clone(), shape: shape.clone() }));
    // A red beam is Tink's alone.
    let beam = if cat == Cat::Mapcorr && step < 5 && shade == "Red" { l!("Pink") } else { shade };
    out.effect = Some(effect.map(|e| Effect { color: beam, temp: e.temp }));
    if cat == Cat::Tablets2 {
        tablet(step, name, &mut out, own.sound.is_some(), rgb, sec_text);
    }
    if cat == Cat::Gold {
        out.text = Some(col(sec_text.unwrap_or(GOLD_TEXT[step as usize - 1])));
        out.border = Some(None);
        out.background = Some(Colour::new([45., 33., 0.], 179.0));
        let v = [None, None, None, Some(200.0), Some(300.0)][step as usize - 1].filter(|_| c.gold_sound.is_none());
        out.sound = Some(v.map(|volume| Sound { id: l!("14"), volume }));
    }
    if cat == Cat::Uniqlinks && step < 5 {
        out.font_size = own.font_size.or(Some(45.0));
        put(&mut out, [175., 96., 37.], sec_text.unwrap_or([130., 235., 130.]), col([53., 13., 13.]));
        out.icon = Some(Some(Icon { size: 0.0, color: color.clone(), shape: shape.clone() }));
        out.effect = Some(Some(Effect { color: color.clone(), temp: false }));
    }
    if high_variance(cat, c) && step < 5 {
        out.font_size = own.font_size.or(Some(45.0));
        put(&mut out, sec_text.unwrap_or(HIGH_TEXT), sec_text.unwrap_or(HIGH_EDGE), col(HIGH_GROUND));
        out.icon = Some(Some(Icon { size: 1.0, color: color.clone(), shape: shape.clone() }));
        out.effect = Some(Some(Effect { color: color.clone(), temp: true }));
    }
    if cat == Cat::Uniqchase && step < 5 {
        let l = chase_look(c);
        out.font_size = own.font_size.or(Some(45.0));
        put(&mut out, sec_text.unwrap_or(l.text), sec_text.unwrap_or(l.edge), col(l.bg));
        out.icon = Some(Some(Icon { size: 1.0, color: color.clone(), shape }));
        out.effect = Some(Some(Effect { color, temp: true }));
        if own.sound.is_none() {
            out.sound = Some(Some(Sound { id: l!("3"), volume: 250.0 }));
        }
    }
    if cat == Cat::Gemlineage2 {
        out.border = Some(Some(col([240., 170., 50.])));
    }
    if let Some(s) = sec.filter(|_| step < 5) {
        out.font_size = s.font_size.or(out.font_size);
        out.border = s.border.or(out.border);
        out.background = s.background.or(out.background);
        if !(cat == Cat::Gold && c.gold_sound.is_some()) {
            out.sound = s.sound.clone().or(out.sound);
        }
        out.effect = s.effect.clone().or(out.effect);
        if s.icon == Some(None) {
            out.icon = Some(None);
        }
    }
    out
}

/// What shows under the line when Faint is on.
pub fn faint(rgb: Rgb) -> Patch {
    let none = Colour::new(BLACK, 0.0);
    Patch { font_size: Some(20.0), text: Some(Colour::new(rgb, 100.0)), border: Some(Some(none)), background: Some(none), icon: Some(None), effect: Some(None), sound: None }
}

/// Classic colours leave these pages' text to the game, by rarity; tablets always do.
pub fn rarity_text(cat: Cat, c: &Currency) -> bool {
    (cat == Cat::Tablets2 || matches!(cat.kind(), Kind::Uniques | Kind::Jewels | Kind::Special | Kind::Flasks | Kind::League) && classic(cat, c)) && c.cats.get(cat.as_str()).is_none_or(|p| p.text.is_none())
}
/// The game's own text colour of a row.
pub fn game_text(cat: Cat, conds: Option<&[Cond]>) -> Rgb {
    let rare = [255., 255., 119.];
    let by = |r: &str| match r {
        "Normal" => Some([200.0; 3]),
        "Magic" => Some([136., 136., 255.]),
        "Rare" => Some(rare),
        "Unique" => Some([175., 96., 37.]),
        _ => None,
    };
    let r = conds.and_then(|c| c.iter().find(|x| x.key == "Rarity" && matches!(x.op.as_str(), "" | "=" | "==")));
    if let Some(c) = r.filter(|r| r.values.len() == 1).and_then(|r| by(r.first())) {
        return c;
    }
    match cat.kind() {
        _ if matches!(cat, Cat::Lgheist | Cat::Lgexped | Cat::Lgheistgear) => rare,
        Kind::Uniques => [175., 96., 37.],
        Kind::Jewels | Kind::Special => rare,
        Kind::Flasks => [136., 136., 255.],
        _ => [200.0; 3],
    }
}
pub fn map_band(tier: i64) -> Patch {
    let b = t::MAP_BANDS.iter().find(|b| tier >= b.from).unwrap_or(&t::MAP_BANDS[0]);
    Patch { text: Some(Colour::of(b.text)), border: Some(Some(Colour::of(b.border))), background: Some(Colour::of(b.background)), ..Patch::default() }
}
pub fn map_icon() -> Icon {
    Icon { size: 2.0, color: l!("White"), shape: l!("Square") }
}

/// A row's whole look, for the editor (currencyFullLook).
pub fn full(step: u8, cat: Cat, c: &Currency, conds: Option<&[Cond]>, name: Option<&str>, hidden: bool) -> Patch {
    let base = |s: u8| style::read(&step_actions(s));
    if cat == Cat::Mapnormal {
        let tier = conds.and_then(|c| c.iter().find(|x| x.key == "MapTier")).map_or(16.0, |x| crate::js::number(x.first()));
        return Patch { sound: Some(None), effect: Some(None), icon: Some(Some(map_icon())), ..base(2).under(&map_band(tier as i64)) };
    }
    let mut p = base(step).under(&look(step, cat, c, name));
    if !hidden && (1..=4).contains(&step) && rarity_text(cat, c) {
        p.text = Some(col(game_text(cat, conds)));
    }
    p
}
