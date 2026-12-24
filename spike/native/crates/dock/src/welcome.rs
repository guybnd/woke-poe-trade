//! First-run help beside the dock: a card on the first opening after setup,
//! then the dock's buttons named for a few more. After tab-bar/WelcomeCard.vue
//! and RailWelcome.vue.
use super::*;
use woke_ui::look;

const WIDTH: f32 = 380.;
const HELP: &str = "https://guybnd.github.io/woke-poe-trade/quick-start";
const DISCORD: &str = "https://discord.gg/XrUcvXrt4e";
/// In both games and priced in both, so the first look is an answer.
const TRY: &str = "mageblood";

impl Dock {
    pub(super) fn welcome_layer(&mut self, screen: Size<Pixels>, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Where the dock is, is known once it was laid out.
        if self.popup.is_some() || self.rail.get().size.width == px(0.) { return None }
        let what = {
            let s = self.settings.borrow();
            // Settings or search has the screen to itself.
            if s.widgets().iter().any(|w| w["wmZorder"] == "exclusive" && w["wmWants"] == "show") { return None }
            s.welcome()?
        };
        match what {
            Welcome::Card => { self.carded = true; Some(self.card(screen, window, cx)) }
            Welcome::Labels if self.carded || self.tip.is_some() || matches!(self.drag, Some(Drag::Pin { moving: true, .. })) => None,
            Welcome::Labels => { self.labelled = true; Some(self.labels(screen)) }
        }
    }
    fn end_card(&mut self, cx: &mut Context<Self>) { self.change(cx, |s| s.end_welcome()) }

    fn labels(&self, screen: Size<Pixels>) -> AnyElement {
        let (marks, key) = (self.marks.borrow(), self.settings.borrow().search_key());
        // Taken off the dock, a button has no name to show; its last place is still known.
        let on = |name: &str| {
            let kind = match name { "Settings" => "settings", "Search" => OLD_SEARCH, _ => return true };
            let r = self.settings.borrow().rail();
            r.fixed.iter().chain(&r.pins).chain(&r.open).any(|t| t.kind == kind)
        };
        let names = [("All tools", None), ("Settings", None), ("Search", key)].into_iter().filter(|(name, _)| on(name)).filter_map(|(name, keys)| Some(Tip { name: name.into(), open: false, keys, at: *marks.get(name)? }));
        div().absolute().inset_0().children(names.enumerate().map(|(i, t)| self.beside(&t, i, screen))).into_any_element()
    }

    fn card(&self, screen: Size<Pixels>, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let (r, gap, w) = (self.rail.get(), px(8.), px(WIDTH).min(screen.width - px(16.)));
        let (flat, price, search) = { let s = self.settings.borrow(); (s.dock_flat(), s.price_key(), s.search_key()) };
        let low = r.top() > screen.height / 2.;
        let end = screen.width - w - gap;
        let place = div().absolute().map(|d| if flat {
            let d = d.left(r.left().min(end).max(gap));
            if low { d.bottom(screen.height - r.top() + gap) } else { d.top(r.bottom() + gap) }
        } else {
            let d = d.left(if self.on_right(screen) { (r.left() - w - gap).max(gap) } else { (r.right() + gap).min(end) });
            // Beside a dock low on the screen it grows up from the dock's foot, so Got it stays in view.
            if low { d.bottom((screen.height - r.bottom()).max(gap)) } else { d.top(r.top().max(gap)) }
        });
        // The game's window round it: Settings' sizes are for windows, not for the dock.
        let (z, set) = (look::now().panel_zoom(screen.height.into()), self.set());
        let ghost = |id: &'static str, words: &'static str| div().placed(id).flex().flex_none().items_center().gap(px(6.)).px(px(8.)).label(MD).text_color(c(0xab774c)).cursor_pointer().hover(|s| s.text_color(c(0xf0dcb2))).child(words);
        // The signs and keys stand in one column, as wide as the widest key.
        let run = |k: &str| TextRun { len: k.len(), font: font(NUM), color: FG.into(), background_color: None, underline: None, strikethrough: None };
        let cap = |k: &str| f32::from(window.text_system().shape_line(k.to_string().into(), XS, &[run(k)], None).width) * gpui::text_scale() + 12.;
        let wide = [&price, &search].into_iter().flatten().map(|k| k.split(" + ").map(|k| cap(k) + 3.).sum::<f32>() - 3.).fold(14., f32::max);
        let line = |what: AnyElement, words: Div| div().flex().items_center().gap(px(12.)).child(div().w(px(wide.ceil() + 1.)).flex_none().flex().child(what)).child(words.flex_1().min_w_0());
        let sign = |c: char| div().w_full().flex().justify_center().child(icon(c, MD).text_color(ACCENT)).into_any_element();
        let lines = [
            price.map(|k| line(caps(&k, 1.).into_any_element(), div().child("Price the item under your cursor"))),
            search.map(|k| line(caps(&k, 1.).into_any_element(), div().flex().items_center().child("Search any price, tool or setting")
                .child(ghost("welcome-try", "Try it").on_click(cx.listener(|this, _, _, cx| { this.end_card(cx); this.search(TRY, cx) }))))),
            Some(line(sign('\u{f00a}'), div().child("All tools. Pin the ones you use to this rail."))),
            Some(line(sign('\u{f013}'), div().child("Settings: hotkeys, league, and which tools are on"))),
        ];
        let done = plate(set, "welcome-done", "Got it").on_click(cx.listener(|this, _, _, cx| this.end_card(cx)));
        // In a window this narrow the title stands at the left, between the carved ends, and has no plaque.
        let small = self.folded;
        let fold = |this: &mut Self, cx: &mut Context<Self>| { this.folded = !this.folded; cx.notify() };
        let title = div().id("welcome-title").absolute().top_0().left_0().right_0().h(px(40.)).pl(px(52.)).pr(px(62.)).flex().items_center().gap(px(6.)).label(LG).text_color(c(0xf3e2bd)).child(div().flex_1().child("Getting started"))
            .children((!small).then(|| div().id("welcome-keys").size(look::tall(24.)).child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("info") { art::whole(w, &img, b) }).size_full()).tooltip(tip("Double-click the title: minimize"))))
            .child(div().placed("welcome-fold").size(px(22.)).flex().items_center().justify_center().text_color(c(0xb39a73)).cursor_pointer().hover(|s| s.text_color(c(0xf0dcb2))).child(icon('\u{f068}', px(9.))).on_click(cx.listener(move |this, e: &ClickEvent, _, cx| { cx.stop_propagation(); if e.click_count() == 1 { fold(this, cx) } })))
            .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| if e.click_count() == 2 { fold(this, cx) }));
        let card = div().id("welcome").relative().w((w - px(12.)) / z).occlude().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .pt(px(40.)).px(px(11.)).pb(px(11.)).bg(PANEL_SOLID).shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 30., 0., ca(0, 0.6), false)])
            .flex().flex_col().body(MD).line_height(relative(1.45)).text_color(FG)
            .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(stone) = set.get("stone") { let s = stone.size(0); art::tile(w, &stone, b, (s.width.0 as f32, s.height.0 as f32), (-37., -23.)) }).absolute().inset_0())
            .children((!small).then(|| div().relative().flex().flex_col().gap(px(8.)).px(px(12.)).py(px(10.)).children(lines.into_iter().flatten())))
            .children((!small).then(|| div().relative().flex().items_center().gap(px(8.)).px(px(12.)).py(px(5.)).border_t_1().border_color(LINE)
                .child(div().id("welcome-help").child(ghost("welcome-help-in", "Help").flex_row_reverse().child(icon('\u{f02d}', MD))).on_click(|_, _, cx| woke_ui::open_link(HELP, cx)))
                .child(div().id("welcome-discord").child(ghost("welcome-discord-in", "Discord").flex_row_reverse().child(discord())).on_click(|_, _, cx| woke_ui::open_link(DISCORD, cx)))
                .child(div()).child(done)))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }
                art::title_bar(w, set, bounds(b.origin, size(b.size.width, px(40.))));
            }).absolute().inset_0())
            .child(title);
        place.child(div().relative().p(px(6.)).child(sheet(set, 6., 1.)).child(div().relative().child(look::frame(z, card)))).into_any_element()
    }
}

/// Discord's mark: the solid signs' font has none of the brands.
fn discord() -> impl IntoElement {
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
        let ink = if b.dilate(px(4.)).contains(&w.mouse_position()) { c(0xf0dcb2) } else { c(0xab774c) };
        if let Ok(p) = p.build() { w.paint_path(p, ink) }
    }).w(px(16.25)).h(px(13.)).flex_none()
}
