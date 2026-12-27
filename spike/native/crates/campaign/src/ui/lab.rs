//! The Labyrinth's window: the four labs, and the day's layout beside them.
use super::*;
use crate::lab::{FIND_LAYOUT, Fit, LABS, Lab, until_reset};
use crate::labs::{Do, LAB, Labs, Layout, Picture, Shown};
use crate::words::duration;
use gpui::{AnyElement, Context, EventEmitter, FocusHandle, Focusable, Subscription, Task};
use serde_json::{Value, json};
use std::time::Duration;
use woke_feature::Handle;
use woke_ui::art;
use woke_ui::parts::bits::{ghost, icon_button, keys};
use woke_ui::parts::choose::segmented_told;
use woke_ui::parts::zoomable::zoomable;
use woke_ui::widgets::item_picture;
use woke_window::site::{self, Site, SiteEvent};
use woke_window::{At, Body, Head, Say, Spec, Tall};

const ART: &str = "/images/app-icons/offering-to-the-goddess.png";
const BROWSER: char = '\u{f35d}';

/// poelab's own page: where the app got no picture from it, or you asked for all of it.
struct Page { lab: Lab, site: Entity<Site>, _follows: [Subscription; 2] }
pub struct LabWindow { page: Option<Page>, labs: Handle<Labs>, focus: FocusHandle, /** The layout at its real size. */ big: bool, seen: bool, beat: Option<Task<()>> }
impl EventEmitter<Say> for LabWindow {}
impl Focusable for LabWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl Body for LabWindow {
    const KIND: &'static str = LAB;
    fn spec(_: bool) -> Spec { Spec { title: "Labyrinth", picture: Some(ART), width: 1080., tall: Tall::Px(530.), least: (460., 260.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Labyrinth", "urls": { "normal": "", "cruel": "", "merciless": "", "uber": "" }, "defaultDifficulty": "uber", "hotkeyOverlay": null, "hotkeyExternal": null, "notes": "" }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let left = duration(until_reset(woke_base::time::now_ms()));
        let resets = div().placed("resets").flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(DIM).whitespace_nowrap().child(outline_icon('\u{f017}', XS)).child(left.clone()).tooltip(tip(format!("Resets in {left} (labs reset at midnight UTC)")));
        // Only where there is a picture to go back to: else the page is all there is.
        let s = self.labs.state();
        let there = s.as_ref().is_some_and(|s| matches!(s.layout, Some(Layout { picture: Picture::Here(_), .. })));
        let switch = there.then(|| {
            let labs = self.labs.clone();
            segmented_told("whole-page", s.is_some_and(|s| s.whole_page), &[(false, "Layout", "Show just the layout"), (true, "poelab page", "Show poelab's whole page")], on(move |whole, _: &mut Window, _: &mut App| labs.act(Do::WholePage(whole)))).into_any_element()
        });
        Head { buttons: switch.into_iter().chain([resets.into_any_element()]).collect(), ..Head::default() }
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) { self.seen = on; self.beat = None; cx.notify() }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool { cx.notify(); std::mem::take(&mut self.big) }
}
impl LabWindow {
    pub fn new(labs: Handle<Labs>, _: At, _: &mut Window, cx: &mut Context<Self>) -> LabWindow {
        woke_window::follow(&labs, cx);
        LabWindow { page: None, labs, focus: cx.focus_handle(), big: false, seen: false, beat: None }
    }
    fn ask(&self, what: impl Fn() -> Do + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static { let labs = self.labs.clone(); move |_, _, cx| { cx.stop_propagation(); labs.act(what()) } }

    fn list(&self, s: &Shown) -> Div {
        let open = s.lab();
        div().flex().flex_col().flex_none().w(wide(196.)).border_r_1().border_color(LINE)
            .children(LABS.into_iter().map(|l| {
                let fit = l.fit(s.level);
                let ink = match fit { Some(Fit::Fits) => FG, Some(Fit::Below) => FAINT, Some(Fit::Above) => DOWN, None => DIM };
                row(l.id()).min_h(tall(33.)).pr(px(6.)).when(open == Some(l), here).cursor_pointer().reach_row().tooltip(tip(l.fit_title(s.level))).on_click(self.ask(move || Do::Open(l)))
                    // The one for your level has its edge lit, also when another is open.
                    .when(fit == Some(Fit::Fits), |d| d.shadow(vec![shadow(2., 0., 0., 0., ACCENT, true)]))
                    .child(first().when(fit == Some(Fit::Below), |d| d.text_color(FAINT)).child(l.name()))
                    .children(s.key.as_ref().filter(|k| s.usual == Some(l) && !k.is_empty()).map(|k| keys(k)))
                    .child(div().flex_none().num(XS).text_color(ink).child(l.level().to_string()))
                    .child(icon_button("browser", BROWSER, "Open in your browser").on_click(self.ask(move || Do::Browser(l))))
            }))
            .when(!s.notes.is_empty(), |d| d.child(div().id("notes").flex_1().min_h_0().overflow_y_scroll().px(px(PAD)).py(px(8.)).body(MD).text_color(DIM).child(s.notes.clone())))
    }
    fn failed(&self, lab: Lab, why: &str, cx: &mut Context<Self>) -> Div {
        banner(DOWN, format!("Couldn't load the layout: {why}"))
            .child(ghost("again").child(icon('\u{f01e}', XS)).child("Try again").on_click(cx.listener(|this, _, _, cx| { this.page = None; this.labs.act(Do::Again); cx.notify() })))
            .child(icon_button("page", BROWSER, "Open poelab's page in your browser").on_click(self.ask(move || Do::Browser(lab))))
    }
    /// With no picture: poelab's page as a browser shows it, and the picture from there once
    /// it can be read. When that doesn't load either, what went wrong.
    fn page(&mut self, lab: Lab, why: &str, cx: &mut Context<Self>) -> Div {
        if self.page.as_ref().is_none_or(|p| p.lab != lab) {
            let (site, url) = (Site::new(LAB, cx), self.labs.state().and_then(|s| s.page.clone()).unwrap_or_else(|| lab.page(None).into()));
            site.update(cx, |s, cx| s.go(url, cx));
            let follows = [cx.observe(&site, |_, _, cx| cx.notify()), cx.subscribe(&site, move |this: &mut Self, site, e: &SiteEvent, cx| if *e == SiteEvent::Ready {
                let (said, labs) = (site.update(cx, |s, cx| s.run(FIND_LAYOUT, cx)), this.labs.clone());
                cx.spawn(async move |_, _| if let Ok(Value::String(url)) = said.await && url.starts_with("https://") { labs.act(Do::Found(lab, url)) }).detach();
            })];
            self.page = Some(Page { lab, site, _follows: follows });
        }
        let site = self.page.as_ref().map(|p| p.site.clone()).filter(|s| !s.read(cx).failed());
        let Some(site) = site else { return self.failed(lab, why, cx) };
        div().flex().flex_col().flex_1().min_h_0().child(div().placed("poelab").flex_none().child(site::bar_as(&site, Some(format!("poelab · {} Labyrinth", lab.name()).into()), vec![], cx))).child(div().flex_1().min_h_0().child(site::pane(&site, cx)))
    }
    fn layout(&mut self, l: &Layout, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let side = div().flex().flex_col().flex_1().min_w_0().min_h_0();
        let waits = || div().flex_1().m(px(8.)).rounded(px(2.)).bg(PANEL_2).flex().items_center().justify_center().body(SM).text_color(FAINT).child("Loading today's layout");
        let url = match &l.picture { Picture::Loading => { self.page = None; return side.child(waits()) } Picture::Failed(why) => return side.child(self.page(l.lab, why, cx)), Picture::Here(url) => url };
        if self.labs.state().is_some_and(|s| s.whole_page) { return side.child(self.page(l.lab, "poelab's page didn't load", cx)) }
        let old = l.stale(woke_base::time::now_ms()).map(|d| banner(WARN, format!("Today's layout isn't posted yet. This one is from {d}.")));
        let side = side.children(old);
        match art::web(url, w, cx) {
            Some(p) => { self.page = None; let set = tell(&cx.entity(), |s: &mut Self, big, _| s.big = big); side.child(div().flex_1().min_h_0().child(zoomable("layout", p, self.big, set, w, cx))) }
            None if art::web_failed(url, w, cx) => side.child(self.page(l.lab, "the picture didn't come", cx)),
            None => side.child(waits()),
        }
    }
}
impl Render for LabWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.labs.state().map(|s| (*s).clone()).unwrap_or_default();
        // "4h 12m" until the reset counts down.
        self.beat = self.seen.then(|| cx.spawn(async move |this, cx| { cx.background_executor().timer(Duration::from_secs(30)).await; let _ = this.update(cx, |_, cx| cx.notify()); }));
        let right: AnyElement = match &s.layout {
            Some(l) => self.layout(l, w, cx).into_any_element(),
            None => { self.page = None; div().flex().flex_col().flex_1().min_w_0().items_center().justify_center().gap(px(10.)).body(MD).text_color(DIM).child(item_picture(ART, 40.)).child("Pick a lab to see today's layout.").child(tag("plaza", false).child("Aspirants' Plaza").tooltip(tip("Loads when you enter"))).into_any_element() }
        };
        div().flex().flex_1().min_h_0().child(self.list(&s)).child(right)
    }
}
