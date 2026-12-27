//! What a tool says once at the foot of its window, with Undo or without.
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub n: u32, pub text: String, pub undo: bool, /** You were playing: it comes up over the game, not in the window. */ pub over_game: bool }

/// The last one, with what its Undo takes back.
pub struct Notes<U> { last: u32, now: Option<(Note, Option<U>)> }
impl<U> Default for Notes<U> { fn default() -> Self { Notes { last: 0, now: None } } }
impl<U> Notes<U> {
    /// For what else is counted with the notes.
    pub fn next(&mut self) -> u32 { self.last += 1; self.last }
    pub fn say(&mut self, text: impl Into<String>, undo: Option<U>) {
        self.now = Some((Note { n: self.next(), text: text.into(), undo: undo.is_some(), over_game: false }, undo));
    }
    pub fn now(&self) -> Option<Note> { self.now.as_ref().map(|x| x.0.clone()) }
    pub fn over_game(&mut self) { if let Some(x) = &mut self.now { x.0.over_game = true } }
    /// That one goes; none when it wasn't up any more.
    pub fn take(&mut self, n: u32) -> Option<Option<U>> { self.now.take_if(|x| x.0.n == n).map(|x| x.1) }
    /// Without the note, but the numbers go on: for the other game.
    pub fn cleared(&self) -> Self { Notes { last: self.last, now: None } }
}
