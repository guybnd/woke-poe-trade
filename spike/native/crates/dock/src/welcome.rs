//! First-run help beside the dock: a card on the first opening after setup,
//! then the dock's buttons named for a few more. After tab-bar/WelcomeCard.vue
//! and RailWelcome.vue.
use super::*;

const WIDTH: f32 = 380.;
const HELP: &str = "https://guybnd.github.io/woke-poe-trade/quick-start";
const DISCORD: &str = "https://discord.gg/XrUcvXrt4e";
/// In both games and priced in both, so the first look is an answer.
const TRY: &str = "mageblood";

impl Dock {
    pub(super) fn welcome_layer(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Where the dock is, is known once it was laid out.
        if self.popup.is_some() || self.rail.get().size.width == px(0.) { return None }
        let what = {
            let s = self.settings.borrow();
            // Settings or search has the screen to itself.
            if s.widgets().iter().any(|w| w["wmZorder"] == "exclusive" && w["wmWants"] == "show") { return None }
            s.welcome()?
        };
        match what {
            Welcome::Card => { self.carded = true; Some(self.card(screen, cx)) }
            Welcome::Labels if self.carded || self.tip.is_some() || matches!(self.drag, Some(Drag::Pin { moving: true, .. })) => None,
            Welcome::Labels => { self.labelled = true; Some(self.labels(screen)) }
        }
    }
    fn end_card(&mut self, cx: &mut Context<Self>) { self.change(cx, |s| s.end_welcome()) }

    fn labels(&self, screen: Size<Pixels>) -> AnyElement {
        let (marks, key) = (self.marks.borrow(), self.settings.borrow().search_key());
        let names = [("All tools", None), ("Settings", None), ("Search", key)].into_iter().filter_map(|(name, keys)| Some(Tip { name: name.into(), open: false, keys, at: *marks.get(name)? }));
        div().absolute().inset_0().children(names.enumerate().map(|(i, t)| self.beside(&t, i, screen))).into_any_element()
    }

    fn card(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> AnyElement {
        let (r, gap, w) = (self.rail.get(), px(8.), px(WIDTH).min(screen.width - px(16.)));
        let (flat, price, search) = { let s = self.settings.borrow(); (s.dock_flat(), s.price_key(), s.search_key()) };
        let low = r.top() > screen.height / 2.;
        let end = screen.width - w - gap;
        let place = div().id("welcome").absolute().w(w).occlude().map(|d| if flat {
            let d = d.left(r.left().min(end).max(gap));
            if low { d.bottom(screen.height - r.top() + gap) } else { d.top(r.bottom() + gap) }
        } else {
            let d = d.left(if self.on_right(screen) { (r.left() - w - gap).max(gap) } else { (r.right() + gap).min(end) });
            // Beside a dock low on the screen it grows up from the dock's foot, so Got it stays in view.
            if low { d.bottom((screen.height - r.bottom()).max(gap)) } else { d.top(r.top().max(gap)) }
        });
        let ghost = |id: &'static str, sign: Option<char>, words: &'static str| div().id(id).flex().flex_none().items_center().gap(px(5.)).min_h(px(24.)).px(px(8.)).label(MD).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
            .children(sign.map(|s| icon(s, SM))).child(words);
        // The signs and keys stand in one column, as wide as the widest key.
        let wide = [&price, &search].into_iter().flatten().map(|k| k.split(" + ").map(|k| k.chars().count() as f32 * 6.6 + 15.).sum::<f32>()).fold(24., f32::max);
        let line = |what: AnyElement, words: Div| div().flex().items_center().gap(px(12.)).child(div().w(px(wide)).flex_none().flex().justify_center().child(what)).child(words.flex_1().min_w_0());
        let sign = |c: char| icon(c, MD).text_color(ACCENT).into_any_element();
        let lines = [
            price.map(|k| line(caps(&k, 1.).into_any_element(), div().child("Price the item under your cursor"))),
            search.map(|k| line(caps(&k, 1.).into_any_element(), div().flex().items_center().child("Search any price, tool or setting")
                .child(ghost("welcome-try", None, "Try it").on_click(cx.listener(|this, _, _, cx| { this.end_card(cx); this.search(TRY, cx) }))))),
            Some(line(sign('\u{f00a}'), div().child("All tools. Pin the ones you use to this rail."))),
            Some(line(sign('\u{f013}'), div().child("Settings: hotkeys, league, and which tools are on"))),
        ];
        place.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .bg(PANEL).border_1().border_color(FRAME).rounded(px(3.)).shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 8., 24., 0., ca(0, 0.7), false)])
            .flex().flex_col().body(MD).text_color(FG)
            .child(div().relative().min_h(px(33.)).flex().items_center().justify_center().gap(px(10.)).bg(c(0x1d1812)).label(LG).text_color(GOLD).child(diamond()).child("Getting started").child(diamond())
                .child(div().absolute().left(px(12.)).right(px(12.)).bottom(px(-1.)).h(px(1.)).bg(GOLD_FADE)))
            .child(div().flex().flex_col().gap(px(8.)).px(px(12.)).py(px(10.)).children(lines.into_iter().flatten()))
            .child(div().flex().items_center().gap(px(4.)).px(px(8.)).py(px(6.)).border_t_1().border_color(LINE)
                .child(ghost("welcome-help", Some('\u{f02d}'), "Help").on_click(|_, _, cx| cx.open_url(HELP)))
                .child(ghost("welcome-discord", None, "Discord").on_click(|_, _, cx| cx.open_url(DISCORD)))
                .child(div().flex_1())
                .child(woke_ui::widgets::button("welcome-done").bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).child("Got it").on_click(cx.listener(|this, _, _, cx| this.end_card(cx)))))
            .into_any_element()
    }
}

/// The small mark either side of a window's title.
fn diamond() -> impl IntoElement {
    canvas(|_, _, _| (), |b, _, w, _| {
        let (mid, r) = (b.center(), px(3.5));
        let mut p = PathBuilder::fill();
        p.move_to(point(mid.x, mid.y - r));
        for (x, y) in [(r, px(0.)), (px(0.), r), (-r, px(0.))] { p.line_to(point(mid.x + x, mid.y + y)) }
        p.close();
        if let Ok(p) = p.build() { w.paint_path(p, FRAME_LIT) }
    }).size(px(7.)).flex_none()
}
