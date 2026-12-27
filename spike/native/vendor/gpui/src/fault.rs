//! Not in the published crate: a panic costs the part it happened in, not the app.
//!
//! Where it is caught: a view's render, a canvas' callbacks, a listener, an
//! observer or subscriber, a deferred call, a task (the platform's dispatcher)
//! and, for the rest, the whole window update. The panic hook has run by then,
//! so a report is written either way. Out of the middle of a draw nothing is
//! caught: the window's state is half built, so the app ends there.
use crate::{AnyElement, App, Context, IntoElement, ParentElement, Styled, Window, div};
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

/// Draws what stands in for a part that couldn't be drawn.
pub type FaultView = fn(&mut Window, &mut App) -> AnyElement;

thread_local! {
    static VIEW: Cell<Option<FaultView>> = const { Cell::new(None) };
}

/// Sets what is drawn in place of a view whose render panicked.
pub fn set_fault_view(view: FaultView) {
    VIEW.set(Some(view));
}

/// Runs `f`; `None` when it panicked.
pub fn caught<R>(f: impl FnOnce() -> R) -> Option<R> {
    catch_unwind(AssertUnwindSafe(f)).ok()
}

/// Runs `f` and then `after`, also when `f` panicked: the panic goes on from there.
pub(crate) fn and_then_always<A, R>(
    state: &mut A,
    f: impl FnOnce(&mut A) -> R,
    after: impl FnOnce(&mut A),
) -> R {
    let result = catch_unwind(AssertUnwindSafe(|| f(state)));
    after(state);
    match result {
        Ok(result) => result,
        Err(panic) => resume_unwind(panic),
    }
}

/// Ends the app when a panic leaves the middle of a draw.
pub(crate) struct WholeDraw;

impl Drop for WholeDraw {
    fn drop(&mut self) {
        if std::thread::panicking() {
            std::process::abort()
        }
    }
}

/// How deep the window's stacks were.
struct Depths {
    ids: usize,
    texts: usize,
    offsets: usize,
    masks: usize,
    images: usize,
    opacity: f32,
    layers: usize,
    moves: usize,
    heads: usize,
    reach: crate::Edges<crate::Pixels>,
}

impl Window {
    fn depths(&self) -> Depths {
        Depths {
            ids: self.element_id_stack.len(),
            texts: self.text_style_stack.len(),
            offsets: self.element_offset_stack.len(),
            masks: self.content_mask_stack.len(),
            images: self.image_cache_stack.len(),
            opacity: self.element_opacity,
            layers: self.next_frame.scene.open_layers(),
            moves: self.next_frame.scene.groups.depth(),
            heads: self.fold_heads.len(),
            reach: self.reach,
        }
    }

    fn back_to(&mut self, was: Depths) {
        self.element_id_stack.truncate(was.ids);
        self.text_style_stack.truncate(was.texts);
        self.element_offset_stack.truncate(was.offsets);
        self.content_mask_stack.truncate(was.masks);
        self.image_cache_stack.truncate(was.images);
        self.element_opacity = was.opacity;
        self.next_frame.scene.groups.back_to(was.moves);
        self.fold_heads.truncate(was.heads);
        self.reach = was.reach;
        self.thumb = None;
        while self.next_frame.scene.open_layers() > was.layers {
            self.next_frame.scene.pop_layer();
        }
    }

    /// Runs `f`, and puts the window's stacks back when it panicked half way.
    pub(crate) fn caught<R>(
        &mut self,
        cx: &mut App,
        f: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> Option<R> {
        let was = self.depths();
        let result = caught(|| f(self, cx));
        if result.is_none() {
            self.back_to(was);
        }
        result
    }

    fn fault_view(&mut self, cx: &mut App) -> AnyElement {
        let own = VIEW.get().and_then(|view| caught(|| view(self, cx)));
        own.unwrap_or_else(|| {
            let words = "This part couldn't be drawn.";
            div().p_2().child(words).into_any_element()
        })
    }

    /// A view's render, or what stands in for it.
    pub(crate) fn drawn(
        &mut self,
        cx: &mut App,
        render: impl FnOnce(&mut Window, &mut App) -> AnyElement,
    ) -> AnyElement {
        match self.caught(cx, render) {
            Some(element) => element,
            None => self.fault_view(cx),
        }
    }
}

impl<T: 'static> Context<'_, T> {
    /// One part of a render that builds several: only this one is lost when it panics.
    pub fn part<E: IntoElement>(
        &mut self,
        this: &mut T,
        window: &mut Window,
        draw: impl FnOnce(&mut T, &mut Window, &mut Self) -> E,
    ) -> AnyElement {
        let draw = |this: &mut T, window: &mut Window, cx: &mut Self| Some(draw(this, window, cx));
        self.part_if_any(this, window, draw).unwrap()
    }

    /// [`Context::part`] for one that isn't always there.
    pub fn part_if_any<E: IntoElement>(
        &mut self,
        this: &mut T,
        window: &mut Window,
        draw: impl FnOnce(&mut T, &mut Window, &mut Self) -> Option<E>,
    ) -> Option<AnyElement> {
        let was = window.depths();
        match caught(|| draw(this, window, self).map(IntoElement::into_any_element)) {
            Some(element) => element,
            None => {
                window.back_to(was);
                Some(window.fault_view(self))
            }
        }
    }
}
