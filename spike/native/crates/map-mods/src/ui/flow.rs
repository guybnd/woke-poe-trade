//! Words with a badge before them and a tag behind them on the same line, as the page's inline text has
//! them: a second line starts under the badge, and the tag stays with the last word.
use gpui::{AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, HighlightStyle, InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, StyledText, Window};
use std::ops::Range;

/// The room of a badge in the text is made of these: a line never breaks at one.
const GAP: &str = "\u{a0}";
pub struct Flow { words: SharedString, looks: Vec<(Range<usize>, HighlightStyle)>, head: Option<AnyElement>, tail: Option<AnyElement>, all: Option<(StyledText, usize)> }
/// `looks`: how parts of the words are drawn, in their order.
pub fn flow(words: impl Into<SharedString>, looks: Vec<(Range<usize>, HighlightStyle)>) -> Flow { Flow { words: words.into(), looks, head: None, tail: None, all: None } }
impl Flow {
    /// With its own room after it.
    pub fn head(mut self, e: impl IntoElement) -> Flow { self.head = Some(e.into_any_element()); self }
    /// With its own room before it.
    pub fn tail(mut self, e: Option<impl IntoElement>) -> Flow { self.tail = e.map(IntoElement::into_any_element); self }
}
/// How many of them are as wide as `e`.
fn gaps(e: &mut Option<AnyElement>, w: &mut Window, cx: &mut App) -> usize {
    let Some(e) = e else { return 0 };
    let wide = e.layout_as_root(AvailableSpace::min_size(), w, cx).width;
    let style = w.text_style();
    let size = style.font_size.to_pixels(w.rem_size());
    let one = w.text_system().shape_line(GAP.into(), size, &[style.to_run(GAP.len())], None).width;
    if one > Pixels::ZERO { (wide / one).ceil() as usize } else { 0 }
}
impl Element for Flow {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, id: Option<&GlobalElementId>, at: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let (before, after) = (gaps(&mut self.head, w, cx), gaps(&mut self.tail, w, cx));
        let from = before * GAP.len();
        let text = format!("{}{}{}", GAP.repeat(before), self.words, GAP.repeat(after));
        let looks = std::mem::take(&mut self.looks).into_iter().map(|(r, h)| (r.start + from..r.end + from, h));
        let mut all = StyledText::new(text).with_highlights(looks);
        let (layout, ()) = all.request_layout(id, at, w, cx);
        self.all = Some((all, from + self.words.len()));
        (layout, ())
    }
    fn prepaint(&mut self, id: Option<&GlobalElementId>, at: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) {
        let Some((all, end)) = &mut self.all else { return };
        all.prepaint(id, at, b, &mut (), w, cx);
        let line = all.layout().line_height();
        for (e, i) in [(&mut self.head, 0), (&mut self.tail, *end)] {
            if let (Some(e), Some(mut to)) = (e, all.layout().position_for_index(i)) {
                // In the middle of its line.
                to.y += (line - e.layout_as_root(AvailableSpace::min_size(), w, cx).height) / 2.;
                e.prepaint_at(to, w, cx);
            }
        }
    }
    fn paint(&mut self, id: Option<&GlobalElementId>, at: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) {
        if let Some((all, _)) = &mut self.all { all.paint(id, at, b, &mut (), &mut (), w, cx) }
        for e in [&mut self.head, &mut self.tail].into_iter().flatten() { e.paint(w, cx) }
    }
}
