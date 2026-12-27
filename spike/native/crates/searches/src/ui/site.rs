//! The trade site beside the list. A live search is read with the window shut
//! too, so its page goes by the feature's state and not by the window.
use super::SearchesWindow;
use crate::feature::{Do, Searches, Shown};
use crate::live;
use gpui::{App, Context, EntityId, Subscription, Task, div, prelude::*, px};
use std::time::Duration;
use woke_feature::Handle;
use woke_pages::signed;
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;
use woke_window::site::{self, News, Wish};

/// How long something new lights its edge.
const FLASH: Duration = Duration::from_millis(900);

/// One line in `sites` of crates/app/src/features.rs.
pub fn led(feature: &Handle<Searches>, cx: &mut App) { site::led_by(feature, wish, tell, cx) }
fn wish(s: &Shown) -> Option<Wish> {
    let s = s.site.as_ref()?;
    Some(Wish { url: s.url.clone(), visit: s.visit, reads: s.live.then_some((signed::LIVE_ROWS, live::EVERY)) })
}
fn tell(visit: u32, news: News) -> Option<Do> {
    match news {
        News::Read(v) => live::read(&v).map(|rows| Do::Rows(visit, rows)),
        News::Over => Some(Do::SiteOver(visit)),
    }
}

#[derive(Default)]
pub(super) struct Beside {
    /// Draws the bar anew: another title, a load.
    follows: Option<(EntityId, Subscription)>,
    /// The visit, and how often something new had come.
    came: (u32, u32),
    lit: Option<Task<()>>,
}
impl SearchesWindow {
    /// Something new came while the ping is on.
    pub(super) fn flash(&mut self, cx: &mut Context<Self>) {
        let Some((now, ping)) = self.state().and_then(|s| Some(((s.site.as_ref()?.visit, s.live.came), s.ping))) else { return };
        let was = std::mem::replace(&mut self.site.came, now);
        if !self.seen || !ping || was.0 != now.0 || was.1 >= now.1 { return }
        self.site.lit = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FLASH).await;
            let _ = this.update(cx, |this, cx| { this.site.lit = None; cx.notify() });
        }));
        cx.notify();
    }
    pub(super) fn site(&mut self, cx: &mut Context<Self>) -> Option<woke_window::Beside> {
        let s = self.state()?;
        let (open, one, page) = (s.site.as_ref()?, s.open()?, site::of(&self.feature, cx)?);
        if self.site.follows.as_ref().is_none_or(|f| f.0 != page.entity_id()) { self.site.follows = Some((page.entity_id(), cx.observe(&page, |_, _, cx| cx.notify()))) }
        let feature = self.feature.clone();
        let mut ends = vec![];
        if open.live {
            let (feature, on) = (feature.clone(), s.ping);
            ends.push(div().placed("site-ping").flex().flex_none().items_center().gap(px(4.)).h(px(20.)).px(px(7.)).rounded(px(2.)).border_1().body(XS).cursor_pointer().reach()
                .map(|d| if on { d.border_color(ACCENT).bg(ACCENT_SOFT).text_color(ACCENT) } else { d.border_color(LINE).text_color(DIM).hover(|s| s.text_color(FG)) })
                .child(icon('\u{f0f3}', XS)).child("Ping").tooltip(tip(if on { "Beeps when a new result appears" } else { "Beep and flash when a new result appears on this page" }))
                .on_click(move |_, _, _| feature.act(Do::Ping(!on))).into_any_element());
        }
        ends.push(icon_button("site-close", '\u{f00d}', "Close").on_click(move |_, _, _| feature.act(Do::Close)).into_any_element());
        let name = if one.name.is_empty() { open.url.clone() } else { one.name.clone() };
        let lit = self.site.lit.is_some();
        // The page is over what is drawn here, so the light has an edge of its own round it.
        let view = div().flex().flex_col().flex_1().min_h_0().p(px(2.)).when(lit, |d| d.bg(ACCENT))
            .child(div().flex().flex_col().flex_1().min_h_0().bg(PANEL_SOLID).child(site::bar_as(&page, Some(name.into()), ends, cx)).child(div().flex_1().min_h_0().child(site::pane(&page, cx))));
        Some(woke_window::Beside { width: 0.6, tall: 0.75, view: view.into_any_element() })
    }
}
