//! Not in the published crate: a text that ends in "…" because it doesn't fit is shown whole under the mouse
//! (title-tip.ts), unless something around it has a tooltip of its own. The app says how the tooltip looks.
use crate::elements::{ActiveTooltip, TipSource, register_tooltip_mouse_handlers, set_tooltip_on_window};
use crate::{AnyView, App, Bounds, ElementId, Hitbox, HitboxBehavior, Pixels, SharedString, TooltipId, Window};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

type Tip = fn(SharedString, &mut Window, &mut App) -> AnyView;
thread_local! {
    static TIP: Cell<Option<Tip>> = const { Cell::new(None) };
    /// How many parts with a tooltip we're in.
    static TOLD: Cell<usize> = const { Cell::new(0) };
    /// How often each cut-off text was in this frame so far: the same name in two rows is two.
    static SEEN: RefCell<HashMap<SharedString, usize>> = RefCell::default();
}
/// What shows a text that was cut off.
pub fn set_cut_off_tip(tip: Tip) { TIP.set(Some(tip)) }
pub(crate) fn begin() { SEEN.with_borrow_mut(HashMap::clear) }

/// While this lives, what is laid out has a tooltip around it (or not: `yes`).
pub(crate) struct Told(bool);
pub(crate) fn told(yes: bool) -> Told { if yes { TOLD.set(TOLD.get() + 1) } Told(yes) }
impl Drop for Told { fn drop(&mut self) { if self.0 { TOLD.set(TOLD.get() - 1) } } }

#[derive(Default)]
struct State { active: Rc<RefCell<Option<ActiveTooltip>>>, of: Rc<Cell<TipSource>>, long: Rc<Cell<bool>> }
/// A text of this frame that was cut off.
pub(crate) struct CutOff { text: SharedString, hitbox: Hitbox, id: Option<TooltipId>, active: Rc<RefCell<Option<ActiveTooltip>>>, of: Rc<Cell<TipSource>>, long: Rc<Cell<bool>> }

/// While it is laid out.
pub(crate) fn place(text: &str, bounds: Bounds<Pixels>, window: &mut Window) -> Option<CutOff> {
    TIP.get()?;
    if TOLD.get() > 0 { return None }
    let text = SharedString::from(text.split_whitespace().collect::<Vec<_>>().join(" "));
    let n = SEEN.with_borrow_mut(|s| { let n = s.entry(text.clone()).or_default(); *n += 1; *n });
    let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
    window.with_global_id(ElementId::NamedInteger(text.clone(), n as u64), |id, window| window.with_element_state(id, |state: Option<State>, window| {
        let state = state.unwrap_or_default();
        state.of.set(TipSource { bounds: bounds.intersect(&hitbox.content_mask.bounds), hitbox: Some(hitbox.id) });
        let cut = CutOff { text, id: set_tooltip_on_window(&state.active, window), hitbox, active: state.active.clone(), of: state.of.clone(), long: state.long.clone() };
        (Some(cut), state)
    }))
}
/// While it is painted.
pub(crate) fn listen(cut: CutOff, window: &mut Window) {
    let Some(tip) = TIP.get() else { return };
    let CutOff { text, hitbox, id, active, of, long } = cut;
    let here = of.clone();
    register_tooltip_mouse_handlers(&active, id, Rc::new(move |w, cx| Some((tip(text.clone(), w, cx), false))), Rc::new(move |w| hitbox.is_hovered(w)), Rc::new(move |w| { let of = here.get(); of.bounds.contains(&w.mouse_position()) && of.hitbox.is_some_and(|h| h.is_hovered(w)) }), long, None, Some(of), window);
}
