//! Filters let go while a save of yours was still on its way: the game was
//! changed, or closed, before the build that would be written had landed.
use crate::in_game::GameRun;
use crate::model::Filter;
use gpui::{App, Entity};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use woke_loot::tuning::Game;

const LOOK: Duration = Duration::from_millis(100);
/// A build and its write take a second or two. One that never ends isn't kept for ever.
const AT_MOST: u32 = 600;

#[derive(Default, Clone)]
pub struct Leaving(Rc<RefCell<Vec<Entity<Filter>>>>);
impl Leaving {
    /// Lets the filter go once nothing of it is left to write: at once, most times.
    pub fn let_go(&self, f: Entity<Filter>, cx: &mut App) {
        // The game in front may be the other one by now: nothing is typed into it.
        f.update(cx, |f, cx| { f.no_reload(); f.game_runs(GameRun::No, cx) });
        if !f.read(cx).owes() { return }
        self.0.borrow_mut().push(f.clone());
        let all = self.0.clone();
        cx.spawn(async move |cx| {
            for _ in 0..AT_MOST {
                cx.background_executor().timer(LOOK).await;
                // Opened again meanwhile: it isn't leaving any more.
                if !all.borrow().contains(&f) || !cx.update(|cx| f.read(cx).owes()) { break }
            }
            all.borrow_mut().retain(|o| *o != f);
        }).detach();
    }
    /// The one still being saved for this game, to go on with: another one would read the settings from before.
    pub fn take(&self, game: Game, cx: &App) -> Option<Entity<Filter>> {
        let mut all = self.0.borrow_mut();
        let i = all.iter().position(|f| f.read(cx).game == game)?;
        Some(all.remove(i))
    }
    pub fn has(&self, game: Game, cx: &App) -> bool { self.0.borrow().iter().any(|f| f.read(cx).game == game) }
}
