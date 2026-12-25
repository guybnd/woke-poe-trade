//! A window out of sight for a while (a price check that isn't pinned, the overlay shut) is as it was left:
//! scrolled where it was, with what was typed, and the same page of another site.
use gpui::{AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Pixels, Render, ScrollDelta, ScrollEvent, TestAppContext, Window, canvas, div, point, prelude::*, px, size};
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use woke_pages::sites::Ask;
use woke_ui::text_input::Field;
use woke_window::site::{self, Front, Site, pane};
use woke_window::{Body, Say, Spec, Tall, Windows};

const KIND: &str = "woke-made-up";
struct Tool { site: Entity<Site>, filter: Entity<Field>, focus: FocusHandle, top: Rc<Cell<Pixels>>, tab: bool }
impl EventEmitter<Say> for Tool {}
impl Focusable for Tool { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl Render for Tool {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let top = self.top.clone();
        // Nobody keeps this list's offset, as in many a tool.
        let list = div().id("list").flex_none().h(px(100.)).overflow_y_scroll().child(div().flex_none().h(px(900.)).child(canvas(move |b, _, _| top.set(b.origin.y), |_, _, _, _| ()).size_full()));
        div().flex().flex_col().flex_1().min_h_0().children((!self.tab).then_some(list)).child(div().flex_none().h(px(24.)).child(self.filter.clone())).child(div().relative().flex_1().min_h_0().child(pane(&self.site, cx)))
    }
}
impl Body for Tool {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Made up", width: 400., tall: Tall::Px(400.), ..Spec::default() } }
}
/// The overlay in small: `up` as with no price check over it.
struct Root { all: Entity<Windows>, up: bool, keeps: bool }
impl Render for Root {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        site::begin();
        let up = self.up;
        self.all.update(cx, |a, cx| a.see(up, cx));
        let frame = self.all.read(cx).frame(1).cloned();
        w.keep_scrolled(frame.iter().filter(|_| self.keeps).map(|f| f.entity_id()).collect());
        let me = cx.entity();
        div().size_full().children(frame.filter(|_| up)).child(canvas(|_, _, _| (), move |_, _, w, cx| w.defer(cx, move |_, cx| {
            let at = me.read_with(cx, |r, cx| site::placed(r.all.read(cx), |_| Front { at: vec![], named: vec![] }, 1., cx));
            site::place(&at, cx)
        })).size_0())
    }
}

#[gpui::test]
fn it_comes_back_as_it_was(cx: &mut TestAppContext) {
    for (poe2, keeps) in [(false, true), (true, true), (false, false)] {
        let asked: Rc<RefCell<Vec<Ask>>> = Rc::default();
        let to = asked.clone();
        cx.update(|cx| site::connect(move |_, ask, _| { to.borrow_mut().push(ask); true }, cx));
        let (top, made): (Rc<Cell<Pixels>>, Rc<RefCell<Option<Entity<Tool>>>>) = (Rc::default(), Rc::default());
        let (its, keep) = (top.clone(), made.clone());
        let (root, cx) = cx.add_window_view(|w, cx| {
            let all = cx.new(|cx| {
                let mut all = Windows::new(poe2);
                all.add::<Tool>(move |_, w, cx| {
                    *keep.borrow_mut() = Some(cx.entity());
                    Tool { site: Site::new(KIND, cx), filter: cx.new(|cx| Field::new("Filter", w, cx)), focus: cx.focus_handle(), top: its.clone(), tab: false }
                });
                all.see(true, cx);
                all.open(&json!({ "wmId": 1, "wmType": KIND, "wmWants": "show", "anchor": { "pos": "tl", "x": 10., "y": 10. } }), None, Duration::ZERO, w, cx);
                all
            });
            Root { all, up: true, keeps }
        });
        cx.simulate_resize(size(px(1000.), px(800.)));
        cx.run_until_parked();
        let tool = made.borrow_mut().take().unwrap();
        cx.update(|_, cx| tool.update(cx, |t, cx| { t.site.update(cx, |s, cx| s.go("https://www.poewiki.net/", cx)); t.filter.update(cx, |f, cx| f.set("belt", cx)) }));
        cx.run_until_parked();
        let first = top.get();
        // It is drawn at the overlay's zoom: the wheel turns a little below the window's title.
        let at = cx.update(|_, cx| root.read(cx).all.read(cx).frame(1).unwrap().read(cx).place(cx).0.origin) + point(px(60.), px(60.));
        cx.simulate_mouse_move(at, None, Default::default());
        cx.simulate_event(ScrollEvent { position: at, delta: ScrollDelta::Pixels(point(px(0.), px(-240.))), ..Default::default() });
        cx.run_until_parked();
        cx.update(|w, _| w.refresh());
        cx.run_until_parked();
        let scrolled = top.get();
        assert!(scrolled < first - px(100.), "the wheel moves the list: {first} to {scrolled}");
        asked.borrow_mut().clear();

        cx.update(|_, cx| root.update(cx, |r, cx| { r.up = false; cx.notify() }));
        cx.run_until_parked();
        // It isn't drawn again and again meanwhile, but the overlay is.
        for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked(); }
        assert_eq!(*asked.borrow(), [Ask::Place(None)], "the page is only out of sight");
        cx.update(|_, cx| root.update(cx, |r, cx| { r.up = true; cx.notify() }));
        cx.run_until_parked();
        // Without it the list is at its top again: that is what this holds back.
        assert_eq!(top.get(), if keeps { scrolled } else { first }, "poe2 {poe2}");
        assert_eq!(cx.update(|_, cx| tool.read(cx).filter.read(cx).text().to_string()), "belt");
        assert!(matches!(asked.borrow()[1..], [Ask::Place(Some(_))]), "the page is put back, not loaded: {:?}", asked.borrow());

        // The window stays, its list goes and comes back, as with another tab: that one starts at its top.
        for tab in [true, false] { cx.update(|_, cx| tool.update(cx, |t, cx| { t.tab = tab; cx.notify() })); cx.run_until_parked(); }
        assert_eq!(top.get(), first, "poe2 {poe2}");
    }
}
