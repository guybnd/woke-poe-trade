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
        let place = div().id("welcome").absolute().w(w).occlude().map(|d| if flat {
            let d = d.left(r.left().min(end).max(gap));
            if low { d.bottom(screen.height - r.top() + gap) } else { d.top(r.bottom() + gap) }
        } else {
            let d = d.left(if self.on_right(screen) { (r.left() - w - gap).max(gap) } else { (r.right() + gap).min(end) });
            // Beside a dock low on the screen it grows up from the dock's foot, so Got it stays in view.
            if low { d.bottom((screen.height - r.bottom()).max(gap)) } else { d.top(r.top().max(gap)) }
        });
        // The game's window round it, as big as every window is.
        let (z, set) = (self.panel_zoom(screen), self.set());
        let ghost = |id: &'static str, words: &'static str| div().id(id).flex().flex_none().items_center().gap(px(6. * z)).px(px(8. * z)).label(MD * z).text_color(c(0xab774c)).cursor_pointer().hover(|s| s.text_color(c(0xf0dcb2))).child(words);
        // The signs and keys stand in one column, as wide as the widest key.
        let run = |k: &str| TextRun { len: k.len(), font: font(NUM), color: FG.into(), background_color: None, underline: None, strikethrough: None };
        let cap = |k: &str| f32::from(window.text_system().shape_line(k.to_string().into(), XS * z, &[run(k)], None).width) + 12. * z;
        let wide = [&price, &search].into_iter().flatten().map(|k| k.split(" + ").map(|k| cap(k) + 3. * z).sum::<f32>() - 3. * z).fold(14. * z, f32::max);
        let line = |what: AnyElement, words: Div| div().flex().items_center().gap(px(12. * z)).child(div().w(px(wide.ceil() + 1.)).flex_none().flex().child(what)).child(words.flex_1().min_w_0());
        let sign = |c: char| div().w_full().flex().justify_center().child(icon(c, MD * z).text_color(ACCENT)).into_any_element();
        let lines = [
            price.map(|k| line(caps(&k, z).into_any_element(), div().child("Price the item under your cursor"))),
            search.map(|k| line(caps(&k, z).into_any_element(), div().flex().items_center().child("Search any price, tool or setting")
                .child(ghost("welcome-try", "Try it").on_click(cx.listener(|this, _, _, cx| { this.end_card(cx); this.search(TRY, cx) }))))),
            Some(line(sign('\u{f00a}'), div().child("All tools. Pin the ones you use to this rail."))),
            Some(line(sign('\u{f013}'), div().child("Settings: hotkeys, league, and which tools are on"))),
        ];
        let title = "Getting started";
        let run = TextRun { len: title.len(), font: font(LABEL), color: FG.into(), background_color: None, underline: None, strikethrough: None };
        let plaque = window.text_system().shape_line(title.into(), LG * z, &[run], None).width;
        let end = if set == Set::Poe2 { (30., 20.) } else { (21., 16.) };
        let done = div().id("welcome-done").relative().flex().flex_none().items_center().h(px(28. * z)).px(px((end.1 + 4.) * z)).label(MD * z).text_color(if set == Set::Poe2 { c(0xe3cf9e) } else { c(0xf1c48c) }).cursor_pointer().hover(|s| s.text_color(c(0xfff3d6)))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                let lit = b.contains(&w.mouse_position());
                if let Some(img) = set.get(if lit { "button-hover" } else { "button" }) { art::plate(w, &img, b, end.0, end.1 * z) }
            }).absolute().inset_0())
            .child(div().relative().child("Got it")).on_click(cx.listener(|this, _, _, cx| this.end_card(cx)));
        place.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .pt(px(40. * z)).px(px(11. * z)).pb(px(11. * z)).bg(PANEL_SOLID).shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 30., 0., ca(0, 0.6), false)])
            .flex().flex_col().body(MD * z).line_height(relative(1.45)).text_color(FG)
            .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(stone) = set.get("stone") { let s = stone.size(0); art::tile(w, &stone, b, (s.width.0 as f32 * z, s.height.0 as f32 * z), (-37. * z, -23. * z)) }).absolute().inset_0())
            .child(div().relative().flex().flex_col().gap(px(8. * z)).px(px(12. * z)).py(px(10. * z)).children(lines.into_iter().flatten()))
            .child(div().relative().flex().items_center().gap(px(8. * z)).px(px(12. * z)).py(px(5. * z)).border_t_1().border_color(LINE)
                .child(div().id("welcome-help").child(ghost("welcome-help-in", "Help").flex_row_reverse().child(icon('\u{f02d}', MD * z))).on_click(|_, _, cx| cx.open_url(HELP)))
                .child(div().id("welcome-discord").child(ghost("welcome-discord-in", "Discord").flex_row_reverse().child(discord(z))).on_click(|_, _, cx| cx.open_url(DISCORD)))
                .child(div()).child(done))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width() * z) }
                let bar = bounds(b.origin, size(b.size.width, px(40. * z)));
                art::title_bar(w, set, bar);
                art::crest_at(w, set, bounds(point(bar.center().x - plaque / 2., bar.origin.y + px(14. * z)), size(plaque, px(10. * z))), z);
            }).absolute().inset_0())
            .child(div().absolute().top_0().left_0().right_0().h(px(40. * z)).flex().items_center().justify_center().label(LG * z).text_color(c(0xf3e2bd)).child(title))
            .into_any_element()
    }
}

/// Discord's mark: the solid signs' font has none of the brands.
fn discord(z: f32) -> impl IntoElement {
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
    }).w(px(16.25 * z)).h(px(13. * z)).flex_none()
}
