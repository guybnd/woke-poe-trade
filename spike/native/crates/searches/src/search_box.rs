//! Your saved trade searches in the Ctrl + Space search, among the other
//! things you saved (woke_search_rows::saved).
use crate::feature::{KIND, Searches};
use crate::saved::{Saved, Search};
use woke_base::text::trim;
use woke_feature::Handle;
use woke_search_rows::saved::{Keeps, Saved as Kept};
use woke_search_rows::{Action, Card, Cx, Does, Row, Section};

/// Its folder as today's search names it.
const NO_FOLDER: &str = "Uncategorized";

pub struct InSearch(pub Handle<Searches>);
impl Keeps for InSearch {
    fn kept(&self, cx: &Cx) -> Vec<Kept> { self.0.state().filter(|s| s.poe2 == cx.poe2).map(|s| kept(&s.saved)).unwrap_or_default() }
}
pub fn kept(all: &Saved) -> Vec<Kept> { all.searches.iter().map(one).collect() }
fn one(s: &Search) -> Kept {
    let folder = Some(trim(&s.folder)).filter(|f| !f.is_empty()).unwrap_or(NO_FOLDER);
    let mut rows = vec![Row::new("Trade searches").value(folder)];
    if s.times != 0 { rows.push(Row::new("Opened").value(format!("{} time{}", s.times, if s.times == 1 { "" } else { "s" }))) }
    let mut sections = vec![Section::rows(rows)];
    if !trim(s.notes()).is_empty() { sections.push(Section::text(vec![trim(s.notes()).into()])) }
    Kept {
        card: Card { id: format!("saved:trade:{}", s.id), name: s.shown().into(), sub: format!("Trade search · {folder}"), icon: "fas fa-search-dollar".into(), sections, actions: vec![Action::new("Open in Trade searches", Does::Open { tool: KIND.into(), id: s.id.to_string() })], ..Card::default() },
        folder: folder.into(), tags: s.tag_list().to_vec(),
    }
}
