//! Counts, lights and pins stand out over their icon's edge and reach the next
//! one, so all of them are drawn after all the icons.
use gpui::{AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Window};
use std::cell::RefCell;
use std::rc::Rc;

/// What the icons of one row leave to be drawn over them.
#[derive(Clone, Default)]
pub(super) struct Marks(Rc<RefCell<Vec<AnyElement>>>);
impl Marks {
    /// Laid out where it stands, drawn where `drawn` stands.
    pub(super) fn later(&self, child: impl IntoElement) -> Later { Later { child: Some(child.into_any_element()), to: self.clone() } }
    /// Goes after the icons, in the same row.
    pub(super) fn drawn(self) -> Drawn { Drawn(self) }
}

pub(super) struct Later { child: Option<AnyElement>, to: Marks }
impl Element for Later {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (self.child.as_mut().expect("laid out once").request_layout(w, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) { if let Some(c) = &mut self.child { c.prepaint(w, cx); } }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), _: &mut Window, _: &mut App) { self.to.0.borrow_mut().extend(self.child.take()) }
}

pub(super) struct Drawn(Marks);
impl Element for Drawn {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    /// Takes no room, and no gap beside it either.
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (w.request_layout(gpui::Style { position: gpui::Position::Absolute, ..Default::default() }, None, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut Window, _: &mut App) {}
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) { for mut m in self.0.0.take() { m.paint(w, cx) } }
}
