//! What your loot filter does with the checked item (FilterVerdictChip.vue):
//! "Filter: ✓" in the title row. The app works it out after the check is drawn
//! and hands it over; nothing here looks anything up.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use gpui::{Context, EventEmitter, SharedString, Window, anchored, deferred, div, point, prelude::*, px};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark { Shown, Hidden, /// Hidden, though it's worth something.
    Dear, /// Worth something and shown small, with no sound.
    Small }
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict { pub mark: Mark, pub title: SharedString, /// It has a rule to go to.
    pub rule: bool }
/// "Go to rule" was picked.
pub struct GoToRule;

#[derive(Default)]
pub struct FilterChip { verdict: Option<Verdict>, /// Just its mark, where the line is full.
    pub(crate) short: bool, /// The window it is in, whose menus the app feels the mouse on.
    pub(crate) within: super::frame::Reach, open: bool, /// Open as the mouse went down: the menu shuts before its chip hears the click.
    was: bool }
impl EventEmitter<GoToRule> for FilterChip {}
impl FilterChip {
    pub fn set(&mut self, v: Option<Verdict>, cx: &mut Context<Self>) { if self.verdict != v { self.verdict = v; self.open = false; cx.notify() } }
}
impl Render for FilterChip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(v) = self.verdict.clone() else { return div().into_any_element() };
        let opens = cx.listener(|this: &mut Self, _: &gpui::ClickEvent, _, cx| { this.open = !std::mem::take(&mut this.was); cx.stop_propagation(); cx.notify() });
        let pill = div().flex().flex_none().items_center().gap(px(4.)).h(look::tall(18.)).px(px(6.)).rounded_full().whitespace_nowrap().num(XS);
        let chip = if v.mark == Mark::Small {
            pill.placed("filter-chip").border_1().border_color(LINE_STRONG).text_color(WARN).bg(ca(0xe3b341, 0.12)).child(icon('\u{f422}', px(9.))).when(!self.short, |d| d.child("Small label in your filter")).tooltip(tip(v.title.clone()))
                .when(v.rule, |d| d.child(div().placed("fix").flex().items_center().gap(px(3.)).px(px(6.)).rounded_full().bg(CHIP_ON).text_color(FG).cursor_pointer().hover(|s| s.bg(ACCENT).text_color(c(0))).child("Fix").child(icon('\u{f0d7}', px(9.))).tooltip(tip("Go to its rule")).on_click(opens)))
        } else {
            let shown = v.mark == Mark::Shown;
            pill.placed("filter-chip").text_color(if v.mark == Mark::Dear { DOWN } else { DIM }).when(v.mark == Mark::Dear, |d| d.bg(ca(0xe0675a, 0.12))).when(!self.short, |d| d.child("Filter:")).child(div().font_weight(gpui::FontWeight::BOLD).text_color(if shown { UP } else { DOWN }).child(if shown { "✓" } else { "✗" })).tooltip(tip(v.title.clone()))
                .when(v.rule, |d| d.cursor_pointer().hover(|s| s.text_color(FG).bg(CHIP_ON)).on_click(opens))
        };
        let chip = chip.capture_any_mouse_down(cx.listener(|this, _, _, _| this.was = this.open));
        // Its menu hangs from the chip's own corner.
        let menu = self.open.then(|| div().absolute().left_0().bottom_0().child(deferred(anchored().offset(point(px(0.), px(2.))).snap_to_window_with_margin(px(8.)).child(super::frame::reaches(&self.within,
            woke_ui::parts::moves::menu("menu comes", woke_ui::widgets::on_sheet(div().placed("filter-menu").occlude().min_w(px(150.)).p(px(4.)).body(MD).text_color(FG)
                .child(div().placed("go").flex().items_center().gap(px(9.)).h(look::row_height()).px(px(8.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).child(icon('\u{f061}', XS).text_color(GOLD)).child("Go to rule")
                    .on_click(cx.listener(|this, _, _, cx| { this.open = false; cx.stop_propagation(); cx.notify(); cx.emit(GoToRule) })))).shuts_beside(cx, |this, _| std::mem::take(&mut this.open)))))).with_priority(10)));
        div().relative().flex_none().child(chip).children(menu).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Entity, Modifiers, TestAppContext};

    struct Screen { chip: Entity<FilterChip>, leaves: usize }
    impl Render for Screen {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().relative().child(woke_ui::beside::starts())
                .child(div().id("ground").absolute().size_full().on_mouse_down(gpui::MouseButton::Left, cx.listener(|s, _, _, cx| if !woke_ui::beside::shut_one(cx) { s.leaves += 1 })))
                .child(self.chip.clone())
        }
    }
    #[gpui::test]
    fn its_menu_shuts_alone(cx: &mut TestAppContext) {
        let (screen, cx) = cx.add_window_view(|_, cx| Screen { chip: cx.new(|_| FilterChip { verdict: Some(Verdict { mark: Mark::Shown, title: "Shown".into(), rule: true }), short: false, within: Default::default(), open: true, was: false }), leaves: 0 });
        cx.run_until_parked();
        let at = point(px(900.), px(600.));
        for leaves in [0, 1] {
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.simulate_click(at, Modifiers::none());
            cx.run_until_parked();
            assert_eq!(screen.read_with(cx, |s, cx| (s.chip.read(cx).open, s.leaves)), (false, leaves));
        }
    }
}
