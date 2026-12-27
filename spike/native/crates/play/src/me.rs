//! Which character is yours. The log never names the one you log in on, and
//! party members' deaths and level-ups are in it too. So after the game starts,
//! or you log in, the first death or level-up decides. Ported from
//! session-story/my-char.ts.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Me {
    /// The last one known (a saved map's, say). It keeps no one out until confirmed.
    pub name: Option<String>,
    pub confirmed: bool,
}
impl Me {
    pub fn start(&mut self) { self.confirmed = false }
    /// A death or level-up of `name`: whether it's yours.
    pub fn seen(&mut self, name: &str) -> bool {
        if self.confirmed && self.name.as_deref() != Some(name) { return false }
        if self.name.as_deref() != Some(name) { self.name = Some(name.into()) }
        self.confirmed = true;
        true
    }
}
