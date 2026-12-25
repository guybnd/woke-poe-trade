//! What a big screen left behind, given back once nothing is open. Every list a frame is
//! built in keeps the size of the biggest frame so far; the next one makes them again as it
//! goes. Only between draws: what is on the screen now stays as it is.
use crate::{App, Window, key_dispatch::DispatchTree, taffy::TaffyLayoutEngine, window::Frame};

/// All windows' spare room, and that of the memory elements are built in.
pub fn let_go(cx: &mut App) {
    for window in cx.windows() {
        let _ = window.update(cx, |_, window, _| window.let_go_spare());
    }
    if let Ok(mut arena) = cx.element_arena.try_borrow_mut() {
        arena.trim();
    }
    cx.event_arena.trim();
}

impl Window {
    fn let_go_spare(&mut self) {
        // The other frame is empty between draws, but for its room.
        let (keymap, actions) = self.rendered_frame.dispatch_tree.made_of();
        self.next_frame = Frame::new(DispatchTree::new(keymap, actions));
        // Only a cache: the next frame lays everything out once.
        self.layout_engine = Some(TaffyLayoutEngine::new());
        self.rendered_frame.scene.shrink();
        self.rendered_frame.dispatch_tree.shrink();
        self.rendered_frame.mouse_listeners.shrink_to_fit();
        self.rendered_frame.hitboxes.shrink_to_fit();
    }

    /// How much room the lists of both frames have, in things.
    #[cfg(any(test, feature = "test-support"))]
    pub fn spare_room(&self) -> usize {
        self.rendered_frame.scene.room() + self.next_frame.scene.room()
    }
}
