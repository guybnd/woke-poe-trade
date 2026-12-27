//! An item's label as the filter draws it in game (LabelPreview.vue).
use woke_ui::places::Placed as _;
use super::bits::{NONE, css, game_colour, glyph};
use crate::model::Filter;
use crate::sound::{can_play, is_file};
use gpui::{Div, Entity, SharedString, div, prelude::*, px, relative};
use woke_loot::style::Patch;
use crate::look::*;
use woke_ui::widgets::tip;

/// The game's own numbers for a label no rule touches.
pub const SIZE: f64 = 32.;
/// Letter height on screen for a label size of 18 to 45.
pub fn text_px(size: f64, scale: f32) -> f32 { (11. + (size as f32 - 18.) * 0.28) * scale }

/// The same whatever "Text size" says: the game draws these, not the app.
pub fn as_in_game(size: f32) -> f32 { size / gpui::text_scale() }

pub fn label(text: impl Into<SharedString>, look: &Patch, scale: f32, hidden: bool) -> Div {
    let edge = look.border.as_ref().and_then(|b| b.as_ref());
    div().min_w_0().max_w_full().px(px(7.)).py(px(1.)).border_1().border_color(edge.map_or(NONE, css))
        .bg(look.background.as_ref().map_or(ca(0, 240. / 255.), css)).text_color(look.text.as_ref().map_or(NORMAL, css))
        .label(px(as_in_game(text_px(look.font_size.unwrap_or(SIZE), scale)))).line_height(relative(1.35)).truncate()
        .when(hidden, |d| d.opacity(0.45).line_through()).child(text.into())
}
/// The beam, the map icon and the sound a look has, to stand beside its label. A click on the sound plays it.
pub fn extras(look: &Patch, filter: &Entity<Filter>) -> Div {
    let beam = look.effect.clone().flatten();
    let mark = look.icon.clone().flatten();
    let sound = look.sound.clone().flatten();
    div().flex().flex_none().items_center().gap(px(6.)).body(SM)
        .children(beam.map(|b| div().placed("beam").w(px(3.)).h(px(14.)).rounded(px(2.)).bg(game_colour(&b.color)).tooltip(tip(format!("Beam: {}{}", b.color, if b.temp { " (temporary)" } else { "" })))))
        .children(mark.map(|m| div().placed("icon").text_color(game_colour(&m.color)).child(glyph(&m.shape)).tooltip(tip(format!("Minimap: {} {}", m.color, m.shape)))))
        .children(sound.map(|s| {
            let (own, plays, filter) = (is_file(&s.id), can_play(&s.id), filter.clone());
            div().placed("sound").flex().items_center().gap(px(3.)).text_color(DIM).child(icon(if own { '\u{f001}' } else { '\u{f028}' }, XS)).when(!own, |d| d.child(s.id.to_string()))
                .tooltip(tip(format!("{}, volume {}{}", sound_name(&s.id), woke_loot::js::num(s.volume), if plays { " (click to play)" } else { "" })))
                .when(plays, |d| d.cursor_pointer().hover(|x| x.text_color(ACCENT)).on_click(move |_, _, cx| { cx.stop_propagation(); filter.update(cx, |f, cx| f.play(&s.id, s.volume, cx)) }))
        }))
}

const GAME_SOUNDS: [(&str, &str); 7] = [("1", "Shboong (big)"), ("2", "Normal"), ("3", "Decent"), ("4", "Map drop"), ("5", "Big map"), ("6", "Tink"), ("9", "Small")];
pub const PACK: [(&str, &str); 8] = [
    ("6veryvaluable.mp3", "Very valuable"), ("1maybevaluable.mp3", "Maybe valuable"), ("2currency.mp3", "Currency"), ("3uniques.mp3", "Uniques"),
    ("4maps.mp3", "Maps"), ("5highmaps.mp3", "High maps"), ("7chancing.mp3", "Chancing base"), ("12leveling.mp3", "Leveling"),
];
pub const NAMED: [&str; 10] = ["ShAlchemy", "ShBlessed", "ShChaos", "ShDivine", "ShExalted", "ShFusing", "ShGeneral", "ShMirror", "ShRegal", "ShVaal"];
/// "6 Tink", as a list of the game's sounds shows it.
pub fn numbered(id: &str) -> String { GAME_SOUNDS.iter().find(|s| s.0 == id).map_or(id.to_string(), |s| format!("{id} {}", s.1)) }
pub fn sound_name(id: &str) -> String {
    let file = [".mp3", ".wav", ".ogg"].iter().find_map(|e| id.to_lowercase().strip_suffix(e).map(|s| id[..s.len()].to_string()));
    match (PACK.iter().find(|p| p.0.eq_ignore_ascii_case(id)), file, GAME_SOUNDS.iter().find(|s| s.0 == id)) {
        (Some(p), ..) => format!("NeverSink: {}", p.1),
        (_, Some(f), _) => f,
        (.., Some(g)) => format!("Game sound {id}: {}", g.1),
        _ => format!("Game sound {id}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sounds() {
        assert_eq!(sound_name("6"), "Game sound 6: Tink");
        assert_eq!(sound_name("7"), "Game sound 7");
        assert_eq!(sound_name("mine.MP3"), "mine");
        assert_eq!(numbered("12"), "12");
        assert_eq!(text_px(18., 1.), 11.);
    }
}
