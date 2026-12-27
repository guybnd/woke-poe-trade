//! The number tiles' icons, and which tiles keep their word: every one while they all
//! stand on one line, then fewer, the ones an icon says best first.
use gpui::{Font, FontFeatures, FontWeight, Pixels, SharedString, TextRun, Window, font, px};
use woke_price::look::tiles::{Cell, Paint};
use woke_ui::theme::*;

pub(crate) const ICON: f32 = 22.;
/// Between a tile's icon, number and word.
const GAP: f32 = 5.;
/// Between two tiles.
pub(crate) const BETWEEN: f32 = 4.;
/// A tile's sides: its line and what it keeps free inside.
const SIDES: f32 = 16.;
/// What a tile without its word can do without, for one line: at its sides, and after its icon.
const TIGHT: (f32, f32) = (6., 2.);
const CHIP_SIDES: f32 = 14.;
const CHIP_ART: f32 = 20.;
/// Measured and drawn widths differ by parts of a pixel.
const SPARE: f32 = 2.;

/// The tile's picture; none where only the word says what it is.
pub(crate) fn icon_of(cell: &Cell) -> Option<&'static str> {
    Some(match cell.key {
        "dps" => "tag-icons/stats/dps.png",
        "aps" => "tag-icons/stats/aps.png",
        "crit" => "tag-icons/stats/crit.png",
        "phys" => "tag-icons/stats/phys.png",
        "chaos" => "tag-icons/stats/chaos.png",
        "armour" => "tag-icons/stats/armour.png",
        "evasion" => "tag-icons/stats/evasion.png",
        "es" => "tag-icons/stats/energy-shield.png",
        "ward" => "runeshape/ward.png",
        "block" => "tag-icons/stats/block.png",
        // Only the elements it has.
        "ele" => match cell.paint[..] {
            [Paint::Fire] => "tag-icons/stats/fire.png",
            [Paint::Cold] => "tag-icons/stats/cold.png",
            [Paint::Lightning] => "tag-icons/stats/lightning.png",
            [Paint::Fire, Paint::Cold] => "tag-icons/stats/fire-cold.png",
            [Paint::Fire, Paint::Lightning] => "tag-icons/stats/fire-lightning.png",
            [Paint::Cold, Paint::Lightning] => "tag-icons/stats/cold-lightning.png",
            _ => "tag-icons/stats/ele.png",
        },
        _ => return None,
    })
}

/// When its word goes, the lowest first. One without an icon keeps it.
fn step(cell: &Cell) -> u8 {
    match cell.key {
        _ if icon_of(cell).is_none() => u8::MAX,
        "phys" | "ele" | "chaos" => 0,
        "armour" | "evasion" | "es" | "ward" => 1,
        _ => 2,
    }
}

/// How the tiles stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fit { gone: u8, tight: bool, pub one_line: bool }
impl Fit {
    pub fn side(&self) -> f32 { if self.tight { 7. - TIGHT.0 / 2. } else { 7. } }
    pub fn gap(&self) -> f32 { if self.tight { GAP - TIGHT.1 } else { GAP } }
    pub fn word(&self, cell: &Cell) -> bool { step(cell) >= self.gone }
}

/// One tile, measured.
#[derive(Clone, Copy)]
struct Wide { step: u8, bare: f32, word: f32 }
fn group(g: &[Wide], gone: u8) -> f32 {
    g.iter().map(|t| t.bare + if t.step >= gone { t.word } else { 0. }).sum()
}
fn arrange(groups: &[Vec<Wide>], chips: &[f32], width: f32) -> Fit {
    let gaps = BETWEEN * (groups.len() + chips.len()).saturating_sub(1) as f32;
    let line = |gone: u8| groups.iter().map(|g| group(g, gone)).sum::<f32>() + chips.iter().sum::<f32>() + gaps;
    if let Some(gone) = (0..=3).find(|n| line(*n) <= width) { return Fit { gone, tight: false, one_line: true } }
    let all = groups.iter().map(Vec::len).sum::<usize>() as f32;
    if line(3) - all * (TIGHT.0 + TIGHT.1) <= width { return Fit { gone: 3, tight: true, one_line: true } }
    // On more lines there is room for words again, as long as each strip fits its own.
    let gone = (0..=3).find(|n| groups.iter().all(|g| group(g, *n) <= width)).unwrap_or(3);
    Fit { gone, tight: false, one_line: false }
}

fn wide(text: String, size: Pixels, weight: FontWeight, w: &Window) -> f32 {
    let even = FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]));
    let run = TextRun { len: text.len(), font: Font { weight, features: even, ..font(NUM) }, color: FG.into(), background_color: None, underline: None, strikethrough: None };
    w.text_system().shape_line(SharedString::from(text), size, &[run], None).width.into()
}
/// `chips`: each one's words, and whether a picture is before them.
pub(crate) fn fit(groups: &[Vec<Cell>], chips: &[(String, bool)], width: f32, w: &Window) -> Fit {
    let groups: Vec<Vec<Wide>> = groups.iter().map(|g| g.iter().map(|c| Wide {
        step: step(c),
        bare: SIDES + icon_of(c).map_or(0., |_| ICON - 2. + GAP) + wide(c.text.clone(), px(16.), FontWeight::MEDIUM, w),
        word: GAP + wide(c.label.to_uppercase(), XS, FontWeight::SEMIBOLD, w),
    }).collect()).collect();
    let chips: Vec<f32> = chips.iter().map(|(t, art)| CHIP_SIDES + if *art { CHIP_ART + 4. } else { 0. } + wide(t.clone(), MD, FontWeight::NORMAL, w)).collect();
    arrange(&groups, &chips, width - SPARE)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(step: u8) -> Wide { Wide { step, bare: 60., word: 30. } }

    #[test]
    fn words_go_only_when_the_tiles_need_the_room() {
        // DPS with three kinds of damage, attacks and crit: 360 bare, 540 with every word, 8 between.
        let weapon = [vec![t(2), t(0), t(0), t(0)], vec![t(2)], vec![t(2)]];
        let at = |width| arrange(&weapon, &[], width);
        assert_eq!(at(548.), Fit { gone: 0, tight: false, one_line: true });
        assert_eq!(at(547.), Fit { gone: 1, tight: false, one_line: true });
        assert_eq!(at(457.), Fit { gone: 3, tight: false, one_line: true });
        assert_eq!(at(368.), Fit { gone: 3, tight: false, one_line: true });
        // Then closer together, 8 a tile.
        assert_eq!(at(367.), Fit { gone: 3, tight: true, one_line: true });
        assert_eq!(at(320.), Fit { gone: 3, tight: true, one_line: true });
        // Too narrow for one line: the strip gets its own, with its words where they fit.
        assert_eq!(at(319.), Fit { gone: 1, tight: false, one_line: false });
    }
    #[test]
    fn chips_take_room_too_and_a_tile_without_an_icon_keeps_its_word() {
        let armour = [vec![t(1)], vec![t(u8::MAX)]];
        assert_eq!(arrange(&armour, &[], 184.), Fit { gone: 0, tight: false, one_line: true });
        assert_eq!(arrange(&armour, &[50.], 208.), Fit { gone: 2, tight: false, one_line: true });
        assert_eq!(arrange(&armour, &[50.], 191.), Fit { gone: 0, tight: false, one_line: false });
    }
}
