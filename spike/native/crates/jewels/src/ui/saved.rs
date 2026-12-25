//! The Saved button of a window that keeps sets under a name: how many there are, and its list,
//! where a click loads one, the bin takes it out, and a box saves what is picked now.
use gpui::{AnyElement, Context, Entity, SharedString, Window, div, point, prelude::*, px};
use woke_ui::look::tall;
use woke_ui::parts::bits::{Spot, ghost, icon_button};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::tip;

const WIDE: f32 = 304.;
const NAME: usize = 80;
pub trait Sets: Sized + 'static {
    fn saved_box(&self) -> &SavedBox;
    fn popups(&self) -> Entity<Popups>;
    /// Their names, and the one that is loaded.
    fn sets(&self) -> (Vec<SharedString>, Option<SharedString>);
    fn load_set(&mut self, name: String, cx: &mut Context<Self>);
    fn drop_set(&mut self, name: String, cx: &mut Context<Self>);
    fn save_set(&mut self, name: String, cx: &mut Context<Self>);
}
pub struct SavedBox { name: Entity<Field>, from: Spot }
impl SavedBox {
    pub fn new<T: Sets>(w: &mut Window, cx: &mut Context<T>) -> SavedBox {
        let name = super::field("Name", w, cx);
        cx.subscribe(&name, |this: &mut T, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit) { save_typed(this, cx) }).detach();
        SavedBox { name, from: Spot::default() }
    }
}

/// `named`: what to call the set that is picked now; None while there is nothing to save.
pub fn saved_button<T: Sets>(this: &T, named: Option<String>, cx: &mut Context<T>) -> AnyElement {
    let n = this.sets().0.len();
    div().placed("saved").relative().flex().flex_none().items_center().gap(px(5.)).h(tall(24.)).px(px(8.)).rounded(px(2.)).bg(ca(0xffffff, 0.06)).text_color(FG).cursor_pointer().reach().hover(|s| s.bg(ACCENT_SOFT).text_color(GOLD_HI)).child(this.saved_box().from.mark())
        .tooltip(tip(if n > 0 { "Your saved setups" } else { "Save this setup" })).child(icon('\u{f02e}', XS)).children(word(|| "Saved")).child("Saved")
        .when(n > 0, |d| d.child(div().placed("saved-count").flex().items_center().justify_center().min_w(tall(16.)).h(tall(16.)).px(px(4.)).rounded_full().border_1().border_color(FRAME_HI).bg(GOLD).num(XS).bold().text_color(PANEL_SOLID).child(n.to_string())))
        .on_click(cx.listener(move |this, _, w, cx| open(this, named.clone(), w, cx))).into_any_element()
}
fn open<T: Sets>(this: &mut T, named: Option<String>, w: &mut Window, cx: &mut Context<T>) {
    let can = named.is_some();
    let start = this.sets().1.filter(|_| can).unwrap_or_else(|| named.unwrap_or_default().into());
    let (name, b, popups) = (this.saved_box().name.clone(), this.saved_box().from.get(), this.popups());
    name.update(cx, |f, cx| { f.set_placeholder(if can { "Name" } else { "Tick something to save it" }); f.set(start, cx) });
    // Under the button, right edges lined up.
    let at = point((b.right() - px(WIDE)).max(px(4.)), b.bottom() + px(4.));
    let (me, inner) = (cx.weak_entity(), popups.clone());
    popups.update(cx, |p, cx| p.toggle("saved-menu", at, cx, move |w, cx| me.update(cx, |this, cx| list(this, can, &inner, w, cx)).unwrap_or_else(|_| div().into_any_element())));
    if can && popups.read(cx).is_open("saved-menu") {
        let to = gpui::Focusable::focus_handle(name.read(cx), cx);
        w.focus(&to, cx);
        name.update(cx, |f, cx| f.select_all_text(cx));
    }
}
fn list<T: Sets>(this: &mut T, can: bool, popups: &Entity<Popups>, w: &mut Window, cx: &mut Context<T>) -> AnyElement {
    let (names, lit) = this.sets();
    let name = this.saved_box().name.clone();
    let named = can && !name.read(cx).text().trim().is_empty();
    let focused = name.read(cx).is_focused(w);
    let any = !names.is_empty();
    let rows = names.into_iter().map(|n| {
        let lit = lit.as_ref() == Some(&n);
        let (load, drop, popups) = (n.clone(), n.clone(), popups.clone());
        div().placed(SharedString::from(format!("saved-{n}"))).flex().flex_none().items_center().gap(px(6.)).px(px(6.)).py(px(3.)).rounded(px(2.)).cursor(woke_ui::cursors::ROW).reach().hover(|s| s.bg(WELL)).when(lit, |d| d.text_color(GOLD_HI))
            .child(icon('\u{f02e}', XS).text_color(DIM)).child(div().relative().flex_1().min_w_0().truncate().children(word(|| n.clone())).child(n.clone()))
            .child(icon_button(SharedString::from(format!("remove-{n}")), '\u{f1f8}', format!("Remove {n}")).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.drop_set(drop.to_string(), cx) })))
            .on_click(cx.listener(move |this, _, _, cx| { popups.update(cx, |p, cx| p.close(cx)); this.load_set(load.to_string(), cx) }))
    }).collect::<Vec<_>>();
    div().placed("saved-list").w(px(WIDE)).flex().flex_col().gap(px(1.)).p(px(4.)).bg(woke_ui::theme::POPUP).border_1().border_color(LINE_STRONG).rounded(px(4.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)]).body(SM).text_color(FG)
        .children(rows).when(any, |d| d.child(div().h(px(1.)).my(px(3.)).bg(LINE)))
        .child(div().flex().items_center().gap(px(6.)).p(px(2.)).child(well(focused).flex_1().min_w_0().h(tall(24.)).px(px(6.)).flex().items_center().body(SM).when(!can, |d| d.opacity(0.6)).child(if can { name.into_any_element() } else { div().text_color(FAINT).child("Tick something to save it").into_any_element() }))
            .child(ghost("save-set").child(icon('\u{f00c}', XS)).child("Save").map(|d| if named { d.on_click(cx.listener(|this, _, _, cx| save_typed(this, cx))) } else { d.opacity(0.5).cursor_default() }))).into_any_element()
}
fn save_typed<T: Sets>(this: &mut T, cx: &mut Context<T>) {
    let name = this.saved_box().name.read(cx).text().trim().chars().take(NAME).collect::<String>();
    if name.is_empty() { return }
    this.popups().update(cx, |p, cx| p.close(cx));
    this.save_set(name, cx)
}
