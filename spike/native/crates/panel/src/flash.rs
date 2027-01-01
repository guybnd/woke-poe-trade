//! What's new's "Show me" on a sample check: the part the line is about is
//! scrolled to and flashed, once it's there. The page's goto-flash.ts.
use gpui::{AnyElement, ScrollHandle, canvas, point, prelude::*, px, size};
use std::cell::RefCell;
use std::time::{Duration, Instant};
use woke_ui::theme::*;

/// How long a part has to turn up, and to stand still before it flashes.
const COMES: Duration = Duration::from_secs(15);
const STANDS: Duration = Duration::from_millis(300);
const PULSE: f32 = 0.7;
const PULSES: f32 = 3.;

struct Flash { spot: &'static str, scroll: Option<ScrollHandle>, asked: Instant, scrolled: bool, still: Option<(gpui::Bounds<gpui::Pixels>, Instant)>, from: Option<Instant>, /** Only into sight. */ quiet: bool }
thread_local! { static NOW: RefCell<Option<Flash>> = const { RefCell::new(None) } }

/// The parts a line can be about.
pub(crate) const SPOTS: [&str; 13] = ["ninja-price", "card-set", "req-level", "links-box", "socket-box", "uses-box", "mageblood-lookup", "item-picker", "rarity-chip", "seller-hover", "add-mod", "related", "mod-tiers"];

/// The part each price check line of What's new is about (news-demos.ts).
pub fn spot_of(line: &str) -> Option<&'static str> {
    Some(match line.trim_end_matches("-poe2") {
        "price-check-imbued-price" | "price-check-scrying-orb" => "ninja-price",
        "price-check-req-level" => "req-level",
        "price-check-mageblood-lookup" => "mageblood-lookup",
        "price-check-item-pickers" => "item-picker",
        "price-check-white-base" => "rarity-chip",
        "price-check-seller-hover" => "seller-hover",
        "price-check-card-set" => "card-set",
        "price-check-add-mod-build" => "add-mod",
        "price-check-tablet-uses" => "uses-box",
        "price-check-related-upgrades" | "price-check-unique-recipe" => "related",
        "price-check-socket-box" => "socket-box",
        "price-check-links-box" => "links-box",
        "wk-mod-ctrl-click" => "mod-tiers",
        _ => return None,
    })
}
pub(crate) fn start(spot: &'static str, scroll: Option<ScrollHandle>) {
    NOW.with_borrow_mut(|n| *n = Some(Flash { spot, scroll, asked: Instant::now(), scrolled: false, still: None, from: None, quiet: false }));
}
/// Scrolls that part into sight when it's next drawn, without a flash.
pub(crate) fn reveal(spot: &'static str, scroll: ScrollHandle) {
    NOW.with_borrow_mut(|n| *n = Some(Flash { spot, scroll: Some(scroll), asked: Instant::now(), scrolled: false, still: None, from: None, quiet: true }));
}
/// Goes in the part of that name, which must be `relative`. Nothing unless it's to be shown.
pub(crate) fn mark(spot: &'static str) -> Option<AnyElement> {
    let wanted = NOW.with_borrow(|n| n.as_ref().is_some_and(|f| f.spot == spot));
    let still = woke_ui::parts::moves::here();
    wanted.then(|| canvas(|_, _, _| (), move |b, _, w, cx| NOW.with_borrow_mut(|n| {
        let Some(f) = n.as_mut().filter(|f| f.spot == spot) else { return };
        let done = match f.from { Some(t) => t.elapsed().as_secs_f32() >= PULSE * PULSES, None => f.asked.elapsed() > COMES };
        if done { *n = None; return w.refresh() }
        w.request_animation_frame();
        if f.quiet {
            if let Some(s) = &f.scroll && let seen = s.bounds() && (b.top() < seen.top() || b.bottom() > seen.bottom()) {
                // Near the top: its list comes under it.
                let to = s.offset().y + seen.top() + px(40.) - b.top();
                s.set_offset(point(s.offset().x, to.clamp(-s.max_offset().y, px(0.))));
            }
            *n = None;
            return
        }
        if let Some(from) = f.from {
            // With animations off its frame just stays as long.
            let fade = if still || cx.reduce_motion() { 1. } else { 1. - from.elapsed().as_secs_f32() % PULSE / PULSE };
            let out = gpui::bounds(b.origin - point(px(3.), px(3.)), b.size + size(px(6.), px(6.)));
            return w.paint_quad(gpui::outline(out, gpui::Hsla::from(ACCENT).opacity(fade), gpui::BorderStyle::Solid).border_widths(px(2.)));
        }
        // A check still filling in moves it about.
        match f.still { Some((was, since)) if was == b => if since.elapsed() < STANDS { return }, _ => { f.still = Some((b, Instant::now())); return } }
        if let Some(s) = f.scroll.as_ref().filter(|_| !f.scrolled) {
            f.scrolled = true;
            let seen = s.bounds();
            if b.top() < seen.top() || b.bottom() > seen.bottom() {
                let to = s.offset().y + seen.center().y - b.center().y;
                s.set_offset(point(s.offset().x, to.clamp(-s.max_offset().y, px(0.))));
                f.still = None;
                return;
            }
        }
        f.from = Some(Instant::now());
    })).absolute().top_0().left_0().size_full().into_any_element())
}
