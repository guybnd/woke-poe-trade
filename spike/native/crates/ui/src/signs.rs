//! Font Awesome's signs by the names today's app has them under.
use crate::theme::{icon, outline_icon};
use gpui::{AnyElement, Bounds, Hsla, PathBuilder, Pixels, Rgba, Window, canvas, point, prelude::*, px};

/// Font Awesome's signs the tools use. A window's own sign that isn't here shows a plain window.
pub fn glyph(name: &str) -> char {
    match name {
        "fa-chart-line" => '\u{f201}', "fa-recycle" => '\u{f1b8}', "fa-hammer" => '\u{f6e3}', "fa-gem" => '\u{f3a5}', "fa-layer-group" => '\u{f5fd}',
        "fa-chart-bar" => '\u{f080}', "fa-bone" => '\u{f5d7}', "fa-eye" => '\u{f06e}', "fa-skull" => '\u{f54c}', "fa-map" => '\u{f279}', "fa-flask" => '\u{f0c3}',
        "fa-filter" => '\u{f0b0}', "fa-globe" => '\u{f0ac}', "fa-puzzle-piece" => '\u{f12e}', "fa-route" => '\u{f4d7}', "fa-stopwatch" => '\u{f2f2}',
        "fa-dungeon" => '\u{f6d9}', "fa-trophy" => '\u{f091}', "fa-diagram-project" => '\u{f542}', "fa-search-dollar" => '\u{f688}', "fa-handshake" => '\u{f2b5}',
        "fa-circle-nodes" => '\u{e4e2}', "fa-search" => '\u{f002}', "fa-cog" => '\u{f013}', "fa-scale-balanced" => '\u{f24e}',
        "fa-adjust" => '\u{f042}', "fa-exclamation" => '!', "fa-gift" => '\u{f06b}', "fa-bolt" => '\u{f0e7}', "fa-thumbtack" => '\u{f08d}', "fa-thumbtack-slash" => '\u{e68f}', "fa-external-link-alt" => '\u{f35d}',
        "fa-redo" => '\u{f01e}', "fa-plus" => '+', "fa-copy" => '\u{f0c5}', "fa-keyboard" => '\u{f11c}', "fa-gamepad" => '\u{f11b}', "fa-expand-alt" => '\u{f424}', "fa-check" => '\u{f00c}',
        "fa-bell-slash" => '\u{f1f6}', "fa-bell" => '\u{f0f3}', "fa-power-off" => '\u{f011}', "fa-times" => '\u{f00d}', "fa-exclamation-triangle" => '\u{f071}', "fa-chevron-right" => '\u{f054}',
        "fa-grip-vertical" => '\u{f58e}', "fa-sync-alt" => '\u{f2f1}', "fa-pause" => '\u{f04c}', "fa-play" => '\u{f04b}', "fa-stop" => '\u{f04d}', "fa-circle" => '\u{f111}', "fa-coins" => '\u{f51e}',
        "fa-clock" => '\u{f017}', "fa-border-none" => '\u{f850}', "fa-file-export" => '\u{f56e}', "fa-tree" => '\u{f1bb}', "fa-arrow-left" => '\u{f060}', "fa-arrow-right" => '\u{f061}',
        "fa-anchor" => '\u{f13d}', "fa-angle-double-left" => '\u{f100}', "fa-angle-double-right" => '\u{f101}', "fa-angle-down" => '\u{f107}',
        "fa-angle-right" => '\u{f105}', "fa-archway" => '\u{f557}', "fa-arrow-circle-up" => '\u{f0aa}', "fa-arrow-down" => '\u{f063}',
        "fa-arrow-down-wide-short" => '\u{f160}', "fa-arrow-trend-down" => '\u{e097}', "fa-arrow-up" => '\u{f062}', "fa-arrow-up-right-from-square" => '\u{f08e}',
        "fa-arrows-alt" => '\u{f0b2}', "fa-arrows-alt-h" => '\u{f337}', "fa-arrows-rotate" => '\u{f021}', "fa-balance-scale" => '\u{f24e}', "fa-ban" => '\u{f05e}',
        "fa-biohazard" => '\u{f780}', "fa-bomb" => '\u{f1e2}', "fa-book" => '\u{f02d}', "fa-book-open" => '\u{f518}', "fa-bookmark" => '\u{f02e}', "fa-box" => '\u{f466}',
        "fa-box-archive" => '\u{f187}', "fa-box-open" => '\u{f49e}', "fa-broom" => '\u{f51a}', "fa-bug" => '\u{f188}', "fa-calculator" => '\u{f1ec}',
        "fa-calendar-day" => '\u{f783}', "fa-campground" => '\u{f6bb}', "fa-caret-down" => '\u{f0d7}', "fa-caret-right" => '\u{f0da}', "fa-caret-up" => '\u{f0d8}',
        "fa-check-circle" => '\u{f058}', "fa-check-double" => '\u{f560}', "fa-check-square" => '\u{f14a}', "fa-chess-rook" => '\u{f447}', "fa-chevron-down" => '\u{f078}',
        "fa-chevron-left" => '\u{f053}', "fa-chevron-up" => '\u{f077}', "fa-child" => '\u{f1ae}', "fa-circle-dot" => '\u{f192}', "fa-circle-minus" => '\u{f056}',
        "fa-circle-notch" => '\u{f1ce}', "fa-circle-plus" => '\u{f055}', "fa-circle-question" => '\u{f059}', "fa-clock-rotate-left" => '\u{f1da}',
        "fa-clone" => '\u{f24d}', "fa-cloud" => '\u{f0c2}', "fa-columns" => '\u{f0db}', "fa-comment-dots" => '\u{f4ad}', "fa-compass" => '\u{f14e}',
        "fa-compress" => '\u{f066}', "fa-compress-alt" => '\u{f422}', "fa-compress-arrows-alt" => '\u{f78c}', "fa-crown" => '\u{f521}', "fa-cube" => '\u{f1b2}',
        "fa-cut" => '\u{f0c4}', "fa-database" => '\u{f1c0}', "fa-dharmachakra" => '\u{f655}', "fa-dice" => '\u{f522}', "fa-dice-one" => '\u{f525}',
        "fa-dice-three" => '\u{f527}', "fa-dice-two" => '\u{f528}', "fa-dna" => '\u{f471}', "fa-door-closed" => '\u{f52a}', "fa-door-open" => '\u{f52b}',
        "fa-dot-circle" => '\u{f192}', "fa-download" => '\u{f019}', "fa-dragon" => '\u{f6d5}', "fa-droplet" => '\u{f043}', "fa-egg" => '\u{f7fb}',
        "fa-ellipsis-h" => '\u{f141}', "fa-ellipsis-vertical" => '\u{f142}', "fa-eraser" => '\u{f12d}', "fa-exchange-alt" => '\u{f362}',
        "fa-exclamation-circle" => '\u{f06a}', "fa-eye-slash" => '\u{f070}', "fa-feather" => '\u{f52d}', "fa-file-code" => '\u{f1c9}', "fa-file-csv" => '\u{f6dd}',
        "fa-file-import" => '\u{f56f}', "fa-file-lines" => '\u{f15c}', "fa-fire" => '\u{f06d}', "fa-flag" => '\u{f024}', "fa-flag-checkered" => '\u{f11e}',
        "fa-flask-vial" => '\u{e4f3}', "fa-folder" => '\u{f07b}', "fa-folder-open" => '\u{f07c}', "fa-folder-plus" => '\u{f65e}', "fa-font" => '\u{f031}',
        "fa-gear" => '\u{f013}', "fa-gopuram" => '\u{f664}', "fa-grip-lines" => '\u{f7a4}', "fa-hand-paper" => '\u{f256}', "fa-heart" => '\u{f004}',
        "fa-helmet-safety" => '\u{f807}', "fa-history" => '\u{f1da}', "fa-home" => '\u{f015}', "fa-hourglass-end" => '\u{f253}', "fa-hourglass-half" => '\u{f252}',
        "fa-i-cursor" => '\u{f246}', "fa-image" => '\u{f03e}', "fa-info-circle" => '\u{f05a}', "fa-key" => '\u{f084}', "fa-khanda" => '\u{f66d}',
        "fa-level-up-alt" => '\u{f3bf}', "fa-life-ring" => '\u{f1cd}', "fa-link" => '\u{f0c1}', "fa-list" => '\u{f03a}', "fa-list-check" => '\u{f0ae}',
        "fa-list-ul" => '\u{f0ca}', "fa-lock" => '\u{f023}', "fa-long-arrow-alt-right" => '\u{f30b}', "fa-low-vision" => '\u{f2a8}', "fa-magnifying-glass" => '\u{f002}',
        "fa-magnifying-glass-chart" => '\u{e522}', "fa-magnifying-glass-dollar" => '\u{f688}', "fa-magnifying-glass-plus" => '\u{f00e}',
        "fa-map-location-dot" => '\u{f5a0}', "fa-map-marked-alt" => '\u{f5a0}', "fa-mask" => '\u{f6fa}', "fa-minus" => '\u{f068}', "fa-minus-square" => '\u{f146}',
        "fa-mitten" => '\u{f7b5}', "fa-moon" => '\u{f186}', "fa-mountain" => '\u{f6fc}', "fa-mouse" => '\u{f8cc}', "fa-mouse-pointer" => '\u{f245}',
        "fa-music" => '\u{f001}', "fa-paint-brush" => '\u{f1fc}', "fa-paintbrush" => '\u{f1fc}', "fa-palette" => '\u{f53f}', "fa-paste" => '\u{f0ea}',
        "fa-pause-circle" => '\u{f28b}', "fa-paw" => '\u{f1b0}', "fa-pen" => '\u{f304}', "fa-percent" => '\u{25}', "fa-place-of-worship" => '\u{f67f}',
        "fa-plus-circle" => '\u{f055}', "fa-plus-minus" => '\u{e43c}', "fa-project-diagram" => '\u{f542}', "fa-question" => '\u{3f}', "fa-question-circle" => '\u{f059}',
        "fa-random" => '\u{f074}', "fa-ranking-star" => '\u{e561}', "fa-receipt" => '\u{f543}', "fa-reply" => '\u{f3e5}', "fa-right-left" => '\u{f362}',
        "fa-ring" => '\u{f70b}', "fa-rotate-left" => '\u{f2ea}', "fa-rotate-right" => '\u{f2f9}', "fa-running" => '\u{f70c}', "fa-save" => '\u{f0c7}',
        "fa-scissors" => '\u{f0c4}', "fa-scroll" => '\u{f70e}', "fa-search-minus" => '\u{f010}', "fa-search-plus" => '\u{f00e}', "fa-seedling" => '\u{f4d8}',
        "fa-share-alt" => '\u{f1e0}', "fa-share-from-square" => '\u{f14d}', "fa-share-square" => '\u{f14d}', "fa-shield-alt" => '\u{f3ed}',
        "fa-shield-halved" => '\u{f3ed}', "fa-ship" => '\u{f21a}', "fa-shirt" => '\u{f553}', "fa-shoe-prints" => '\u{f54b}', "fa-shuffle" => '\u{f074}',
        "fa-signal" => '\u{f012}', "fa-sitemap" => '\u{f0e8}', "fa-skull-crossbones" => '\u{f714}', "fa-sliders" => '\u{f1de}', "fa-sliders-h" => '\u{f1de}',
        "fa-sort-alpha-down" => '\u{f15d}', "fa-sort-amount-down" => '\u{f160}', "fa-sort-numeric-up" => '\u{f163}', "fa-spinner" => '\u{f110}',
        "fa-square" => '\u{f0c8}', "fa-square-check" => '\u{f14a}', "fa-star" => '\u{f005}', "fa-step-backward" => '\u{f048}', "fa-step-forward" => '\u{f051}',
        "fa-store" => '\u{f54e}', "fa-sun" => '\u{f185}', "fa-sync" => '\u{f021}', "fa-table" => '\u{f0ce}', "fa-table-cells-large" => '\u{f009}',
        "fa-tablet-alt" => '\u{f3fa}', "fa-tachometer-alt" => '\u{f625}', "fa-tag" => '\u{f02b}', "fa-tags" => '\u{f02c}', "fa-th" => '\u{f00a}',
        "fa-th-large" => '\u{f009}', "fa-tint" => '\u{f043}', "fa-toggle-off" => '\u{f204}', "fa-toggle-on" => '\u{f205}', "fa-trash" => '\u{f1f8}',
        "fa-trash-alt" => '\u{f2ed}', "fa-tshirt" => '\u{f553}', "fa-undo" => '\u{f0e2}', "fa-unlink" => '\u{f127}', "fa-unlock" => '\u{f09c}',
        "fa-up-right-from-square" => '\u{f35d}', "fa-user" => '\u{f007}', "fa-user-check" => '\u{f4fc}', "fa-user-secret" => '\u{f21b}', "fa-users" => '\u{f0c0}',
        "fa-vault" => '\u{e2c5}', "fa-vector-square" => '\u{f5cb}', "fa-vial" => '\u{f492}', "fa-volume-up" => '\u{f028}', "fa-wand-sparkles" => '\u{f72b}',
        "fa-wave-square" => '\u{f83e}', "fa-weight-hanging" => '\u{f5cd}', "fa-window-close" => '\u{f410}', "fa-window-maximize" => '\u{f2d0}', "fa-xmark" => '\u{f00d}',
        "fa-comments-dollar" => '\u{f653}',
        _ => '\u{f2d0}',
    }
}
/// The sign of a class as cards and tools name it: "fas fa-store", "far fa-copy", "fab fa-discord".
pub fn sign(class: &str, size: Pixels, ink: Rgba) -> AnyElement {
    let (style, name) = class.split_once(' ').unwrap_or(("fas", class));
    match style {
        "fab" if name == "fa-discord" => discord(size, move |_| ink).into_any_element(),
        "far" => outline_icon(glyph(name), size).text_color(ink).into_any_element(),
        _ => icon(glyph(name), size).text_color(ink).into_any_element(),
    }
}

/// Stands for Discord's mark where a sign is one letter: none of the fonts here has it, `discord_in_text` draws it.
pub const DISCORD: char = '\u{f392}';
/// Discord's mark: the solid signs' font has none of the brands.
/// `ink`: its colour, and with the mouse on it.
pub fn discord(high: Pixels, ink: impl Fn(bool) -> Rgba + 'static) -> impl IntoElement {
    discord_mark(high, move |b, w| ink(b.dilate(px(4.)).contains(&w.mouse_position())).into())
}
/// The same in the colour of the words beside it.
pub fn discord_in_text(high: Pixels) -> impl IntoElement { discord_mark(high, |_, w| w.text_style().color) }
fn discord_mark(high: Pixels, ink: impl Fn(Bounds<Pixels>, &Window) -> Hsla + 'static) -> impl IntoElement {
    // Font Awesome's drawing (CC BY 4.0), 640 by 512, its curves in short lines.
    const FACE: &[(f32, f32)] = &[(525., 70.), (493., 56.), (460., 45.), (404., 32.), (387., 62.), (344., 59.), (309., 59.), (252., 62.), (236., 31.), (192., 42.), (116., 69.), (104., 88.), (86., 118.), (71., 149.), (58., 180.), (46., 213.), (38., 246.), (31., 280.), (27., 314.), (26., 349.), (28., 405.), (68., 431.), (98., 448.), (129., 463.), (177., 480.), (208., 430.), (161., 406.), (172., 395.), (228., 416.), (262., 423.), (296., 428.), (331., 428.), (365., 425.), (399., 419.), (432., 410.), (469., 395.), (480., 405.), (433., 429.), (463., 478.), (499., 468.), (531., 454.), (561., 438.), (611., 405.), (614., 362.), (613., 327.), (610., 293.), (605., 259.), (597., 225.), (587., 192.), (574., 160.), (560., 129.), (543., 99.)];
    const EYE: &[(f32, f32)] = &[(222., 338.), (198., 331.), (180., 314.), (171., 291.), (171., 266.), (180., 243.), (199., 225.), (223., 219.), (247., 226.), (265., 243.), (274., 266.), (274., 291.), (265., 314.), (247., 331.)];
    canvas(|_, _, _| (), move |b, _, w, _| {
        let k = b.size.width / 640.;
        let mut p = PathBuilder::fill();
        for (of, right) in [(FACE, 0.), (EYE, 0.), (EYE, 195.)] {
            for (i, (x, y)) in of.iter().enumerate() {
                let at = b.origin + point(k * (x + right), k * *y);
                if i == 0 { p.move_to(at) } else { p.line_to(at) }
            }
            p.close();
        }
        let ink = ink(b, w);
        if let Ok(p) = p.build() { w.paint_path(p, ink) }
    }).w(high * 1.25).h(high).flex_none()
}
