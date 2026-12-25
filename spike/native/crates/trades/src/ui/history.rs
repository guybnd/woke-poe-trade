//! The offers that closed before, folded away under the open ones (OfferHistory.vue).
use woke_ui::parts::moves::Folds as _;
use super::offer::{Look, offer};
use super::{PAD, Tell};
use crate::feature::{Do, Shown};
use gpui::{Div, Entity, Stateful, div, prelude::*, px};
use woke_base::time::now_ms;
use woke_ui::parts::On;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey;
use woke_ui::places::Placed as _;

/// This many rows at a time: a long history doesn't draw hundreds.
pub const PAGE: usize = 100;

fn line(id: &'static str) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(6.)).h(woke_ui::look::tall(24.)).px(px(PAD)).text_size(SM).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(FG))
}
pub fn history(s: &Shown, most: usize, more: On<()>, popups: Option<&Entity<Popups>>, tell: &Tell) -> Option<Div> {
    if s.older.is_empty() { return None }
    let (open, now, all) = (s.history_open, now_ms(), s.older.len());
    let fold = { let tell = tell.clone(); line("history").folds(open).child(div().w(px(10.)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, XS))).child("History").child(div().num(SM).text_color(FAINT).child(all.to_string())).on_click(move |_, _, _| tell(Do::HistoryOpen(!open))) };
    let rows = s.older.iter().take(if open { most } else { 0 }).map(|o| offer(o, None, Look { now, game: s.game, rows: s.rows, first: false, open: false, key: None, popups }, tell));
    let rest = (open && all > most).then(|| line("older").border_t_1().border_color(LINE).child(format!("Show older ({} more)", all - most)).on_click(move |_, w, cx| more((), w, cx)));
    Some(div().flex().flex_none().flex_col().border_t_1().border_color(LINE).child(fold).children(rows).children(rest))
}
