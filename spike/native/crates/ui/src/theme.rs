//! Colours, sizes and fonts of today's default look (ui/theme.css and
//! ui/game-look.css), at text size 100%.
use gpui::{Background, BoxShadow, Div, FontFeatures, FontWeight, Hsla, Pixels, Rgba, Styled, linear_color_stop, linear_gradient, point, prelude::*, px, rgba};
use std::sync::{Arc, LazyLock};

pub const fn c(hex: u32) -> Rgba {
    ca(hex, 1.0)
}
pub const fn ca(hex: u32, a: f32) -> Rgba {
    Rgba { r: ((hex >> 16) & 255) as f32 / 255., g: ((hex >> 8) & 255) as f32 / 255., b: (hex & 255) as f32 / 255., a }
}

pub const FG: Rgba = c(0xe8e2d6);
pub const DIM: Rgba = c(0xa0978a);
pub const FAINT: Rgba = c(0x6a6256);
pub const ACCENT: Rgba = c(0xd4a64a);
pub const ACCENT_SOFT: Rgba = ca(0xd4a64a, 0.12);
pub const LINE: Rgba = ca(0xd4a64a, 0.16);
pub const LINE_SOFT: Rgba = ca(0xd4a64a, 0.07);
pub const LINE_STRONG: Rgba = ca(0xd4a64a, 0.38);
pub const UP: Rgba = c(0x6cc77a);
pub const DOWN: Rgba = c(0xe0675a);
pub const WARN: Rgba = c(0xe3b341);
pub const HIGHER: Rgba = c(0xf5a04a);
pub const LOWER: Rgba = c(0x5eb0f2);
pub const INFO: Rgba = c(0x7fb5d6);

pub const PANEL_SOLID: Rgba = c(0x0a0806);
/// The ground of what opens over a window: a hair off `PANEL_SOLID`, so that "Panel opacity" leaves it solid and its words readable.
pub const POPUP: Rgba = c(0x0a0807);
pub const TIP_BG: Rgba = ca(0x0a0806, 0.97);
pub const FRAME: Rgba = c(0x6b5636);
pub const FRAME_HI: Rgba = c(0xa8884f);
pub const FRAME_LIT: Rgba = c(0xc7a25a);
pub const GOLD: Rgba = c(0xd9c08a);
pub const GOLD_HI: Rgba = c(0xffe2a0);
pub const GOLD_FADE: Rgba = c(0x7a6340);
pub const BEVEL: Rgba = c(0x201b15);
pub const BEVEL_PRIMARY: Rgba = c(0x553c18);
pub const PRESSED: Rgba = c(0x15110c);
pub const WELL: Rgba = c(0x070605);
pub const WELL_LINE: Rgba = c(0x3a3023);
pub const CHIP_LINE: Rgba = c(0x4a3d29);
pub const CHIP_GROUND: Rgba = c(0x110e0a);
pub const CHIP_ON: Rgba = c(0x221b12);
pub const ROW_FADE: Rgba = ca(0x8a7040, 0.35);
pub const BAD_LINE: Rgba = c(0x8a3a30);
pub const BAD_FG: Rgba = c(0xff8a7a);

pub const NORMAL: Rgba = c(0xc8c8c8);
pub const MAGIC: Rgba = c(0x8888ff);
pub const RARE: Rgba = c(0xffff77);
pub const UNIQUE: Rgba = c(0xaf6025);
pub const GEM: Rgba = c(0x1ba29b);
/// A gem's name by its socket colour: 'r', 'g', 'b', or 'w' for any.
pub const fn gem_ink(letter: char) -> Rgba { match letter { 'r' => c(0xea6f5f), 'g' => c(0x72cf64), 'b' => c(0x7fa8f2), _ => c(0xe6e2d8) } }
pub const CURRENCY: Rgba = c(0xaa9e82);
pub const DIVINATION: Rgba = c(0x7fb5d6);
pub const QUEST: Rgba = c(0x4ae63a);
pub const MOD_CRAFTED: Rgba = c(0xb4b4ff);
pub const MOD_FRACTURED: Rgba = c(0xa29162);
pub const MOD_DESECRATED: Rgba = c(0x9fd36a);
pub const MOD_ENCHANT: Rgba = c(0xb8daf2);
pub const MOD_SCOURGE: Rgba = c(0xff9b52);
pub const MOD_FOULBORN: Rgba = c(0xe8889c);
pub const MOD_VESTIGIAL: Rgba = c(0xcba5f2);
/// What a Vaal Cultivation Orb gave.
pub const MOD_CULTIVATED: Rgba = c(0xffffff);
pub const MOD_PSEUDO: Rgba = c(0x5ec8c0);
pub const MOD_CORRUPTED: Rgba = c(0xd23a2a);

pub const XS: Pixels = px(11.);
pub const SM: Pixels = px(11.5);
pub const MD: Pixels = px(13.);
pub const LG: Pixels = px(15.);
pub const XL: Pixels = px(18.);

pub const NUM: &str = "Inter";
pub const BODY: &str = "Fontin";
pub const LABEL: &str = "Fontin SmallCaps";
// Windows goes by the font's own name, Linux (pictures only) by its family.
/// Windows drops "Regular" from a family's name, so the outline signs go by the plain one everywhere.
const OUTLINE_ICONS: &str = "Font Awesome 6 Free";
pub const ICONS: &str = if cfg!(windows) { "Font Awesome 6 Free Solid" } else { "Font Awesome 6 Free" };

static TABULAR: LazyLock<FontFeatures> = LazyLock::new(|| FontFeatures(Arc::new(vec![("tnum".into(), 1)])));

pub fn vertical(from: impl Into<Hsla>, to: impl Into<Hsla>) -> Background {
    linear_gradient(180., linear_color_stop(from, 0.), linear_color_stop(to, 1.))
}

pub fn shadow(x: f32, y: f32, blur: f32, spread: f32, color: impl Into<Hsla>, inset: bool) -> BoxShadow {
    BoxShadow { color: color.into(), offset: point(px(x), px(y)), blur_radius: px(blur), spread_radius: px(spread), inset }
}
pub fn bevel_shadow() -> Vec<BoxShadow> {
    vec![shadow(0., 1., 0., 0., ca(0xffe2a0, 0.09), true)]
}
pub fn well_shadow() -> Vec<BoxShadow> {
    vec![shadow(0., 1., 4., 0., rgba(0x000000e6), true)]
}

/// The type styles every screen uses.
pub trait Type: Styled + Sized {
    /// Fontin small caps: buttons, chips, mod lines, headings.
    fn label(self, size: Pixels) -> Self {
        self.font_family(LABEL).font_weight(FontWeight::NORMAL).text_size(size)
    }
    /// Inter with even-width digits: numbers, prices, key caps and fields. Words are in `body` at any size, in a table too;
    /// only the price check is in Inter all over (game-look.css).
    fn num(self, size: Pixels) -> Self {
        self.digits().text_size(size)
    }
    /// The same at the size of the text round it, for a number among words.
    fn digits(self) -> Self {
        self.font_family(NUM).font_features(TABULAR.clone())
    }
    /// Numbers in an item's tooltip and big prices on a card: the game's own font, as its tooltips have them.
    /// What stands in columns or is typed in stays in `num`, whose digits line up.
    fn game_num(self, size: Pixels) -> Self { self.label(size) }
    /// Every letter so much further from the next, in ems (the page's `letter-spacing`). Numbers and
    /// key caps in it (`num`) stand as they do.
    fn spaced(self, em: f32) -> Self {
        self.font_features(FontFeatures::default().with_letter_spacing(em))
    }
    fn body(self, size: Pixels) -> Self {
        self.font_family(BODY).font_weight(FontWeight::NORMAL).text_size(size)
    }
    /// Every letter as wide as the next: code, a search as the game takes it.
    fn mono(self, size: Pixels) -> Self {
        self.font_family("JetBrains Mono").font_weight(FontWeight::NORMAL).text_size(size)
    }
    fn semibold(self) -> Self {
        self.font_weight(FontWeight::SEMIBOLD)
    }
    fn bold(self) -> Self {
        self.font_weight(FontWeight::BOLD)
    }
}
impl<T: Styled> Type for T {}

/// A Font Awesome sign, as today's app uses.
pub fn icon(code: char, size: Pixels) -> Div {
    // Off Windows the solid and outline signs share one family name: the weight tells them apart.
    sign(code, size, ICONS, if cfg!(windows) { FontWeight::NORMAL } else { FontWeight::BLACK })
}
/// A tick box: its empty one is an outline.
pub fn tick_box(on: bool, size: Pixels) -> Div {
    if on { icon('\u{f14a}', size) } else { sign('\u{f0c8}', size, OUTLINE_ICONS, FontWeight::NORMAL) }
}
/// The same sign's outline, for the few the free font has.
pub fn outline_icon(code: char, size: Pixels) -> Div { sign(code, size, OUTLINE_ICONS, FontWeight::NORMAL) }
fn sign(code: char, size: Pixels, family: &'static str, weight: FontWeight) -> Div {
    gpui::div().flex_none().font_family(family).font_weight(weight).text_size(size).line_height(size).child(code.to_string())
}
