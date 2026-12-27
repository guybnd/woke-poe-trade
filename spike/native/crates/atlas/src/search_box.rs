//! Your strategies in the Ctrl + Space search, among the other things you saved
//! (woke_search_rows::saved).
use crate::KIND;
use crate::feature::Atlas;
use crate::strategies::{Library, Strategy};
use woke_base::text::trim;
use woke_feature::Handle;
use woke_search_rows::saved::{Keeps, Saved};
use woke_search_rows::{Action, Card, Cx, Row, Section};

pub struct InSearch(pub Handle<Atlas>);
impl Keeps for InSearch {
    fn kept(&self, cx: &Cx) -> Vec<Saved> { self.0.state().filter(|s| s.poe2 == cx.poe2).map(|s| kept(&s.library)).unwrap_or_default() }
}
pub fn kept(all: &Library) -> Vec<Saved> { all.all.iter().map(one).collect() }
fn one(s: &Strategy) -> Saved {
    let folder = s.folder.as_str();
    let mut rows = vec![Row::new("Atlas strategies").value(if folder.is_empty() { "Top level" } else { folder })];
    rows.extend([("League", s.league.clone()), ("Tags", s.tags.join(", "))].into_iter().filter(|r| !r.1.is_empty()).map(|(k, v)| Row::new(k).value(v)));
    let card = Card::new(format!("saved:atlas:{}", s.id), "", if s.name.is_empty() { "Unnamed strategy" } else { &s.name }, if folder.is_empty() { "Atlas strategy".into() } else { format!("Atlas strategy · {folder}") }, "fas fa-globe")
        .section(Section::rows(rows)).sections((!trim(&s.notes).is_empty()).then(|| Section::line(trim(&s.notes)))).action(Action::open("Open in Atlas strategies", KIND, s.id.to_string()));
    Saved { card, folder: folder.into(), tags: s.tags.clone() }
}
