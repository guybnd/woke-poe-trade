//! The steps of a craft and where you are in them: undo, redo and the edits that
//! count as one step while they come in a row (dragging the item level, a roll).
use crate::item::CraftItem;
use crate::sim::Step;
use std::sync::Arc;

#[derive(Default)]
pub struct Steps {
    list: Vec<Step>,
    at: usize,
    /// The step just made: the card marks what changed.
    fresh: bool,
}
impl Steps {
    pub fn list(&self) -> &[Step] { &self.list }
    pub fn at(&self) -> usize { self.at }
    pub fn now(&self) -> Option<&Step> { self.list.get(self.at) }
    pub fn item(&self) -> Option<&Arc<CraftItem>> { self.now().map(|s| &s.item) }
    /// The item before the step just made.
    pub fn before(&self) -> Option<&Arc<CraftItem>> { if self.fresh && self.at > 0 { self.list.get(self.at - 1).map(|s| &s.item) } else { None } }
    /// A new first step.
    pub fn start(&mut self, step: Step) { *self = Steps { list: vec![step], at: 0, fresh: false } }
    pub fn clear(&mut self) { *self = Steps::default() }
    /// A press or an edit: what was undone before it is gone.
    pub fn add(&mut self, step: Step) {
        self.list.truncate(self.at + 1);
        self.list.push(step);
        self.at = self.list.len() - 1;
        self.fresh = true;
    }
    /// To a step; false when there is none.
    pub fn to(&mut self, at: usize) -> bool {
        if at >= self.list.len() { return false }
        self.at = at;
        self.fresh = false;
        true
    }
    pub fn by(&mut self, by: i32) -> bool { usize::try_from(self.at as i64 + by as i64).is_ok_and(|at| self.to(at)) }
    /// The item before the last step, when that step is the same kind of edit and nothing came
    /// after it: the next one replaces it, and one Undo takes both back.
    pub fn run_from(&self, same: impl Fn(&Step) -> bool) -> Option<Arc<CraftItem>> {
        (self.at > 0 && self.at + 1 == self.list.len() && same(&self.list[self.at])).then(|| self.list[self.at - 1].item.clone())
    }
    pub fn replace_last(&mut self, step: Step) { self.list.truncate(self.at); self.list.push(step) }
    pub fn drop_last(&mut self) { if self.by(-1) { self.list.truncate(self.at + 1) } }
}
