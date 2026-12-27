//! The items and mods of the game played now, for every window.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use woke_core::GameData;

#[derive(Clone, Default)]
pub struct Shelf(Rc<RefCell<Option<Arc<GameData>>>>);
impl Shelf {
    /// None until it's read.
    pub fn now(&self) -> Option<Arc<GameData>> { self.0.borrow().clone() }
    pub fn put(&self, data: Option<Arc<GameData>>) { *self.0.borrow_mut() = data }
}
