//! Your saved searches in the Ctrl + Space search, among the other things you
//! saved (woke_search_rows::saved).
use crate::feature::Regexes;
use crate::list::{Library, Regex};
use crate::{ATLAS, KIND, POB};
use woke_base::text::trim;
use woke_feature::Handle;
use woke_search_rows::saved::{Keeps, Saved};
use woke_search_rows::{Action, Card, Cx, Row, Section};

pub struct InSearch(pub Handle<Regexes>);
impl Keeps for InSearch {
    fn kept(&self, cx: &Cx) -> Vec<Saved> { self.0.state().filter(|s| s.poe2 == cx.poe2).map(|s| kept(&s.library)).unwrap_or_default() }
}
pub fn kept(all: &Library) -> Vec<Saved> { all.all.iter().map(one).collect() }
fn one(r: &Regex) -> Saved {
    let folder = r.folder.as_str();
    // Other tools' lie under a folder of the tool's name: "atlas" needn't list them all.
    let find = [ATLAS, POB].iter().find_map(|root| folder.strip_prefix(root).and_then(|f| if f.is_empty() { Some(f) } else { f.strip_prefix('/') })).unwrap_or(folder);
    let texts = [r.typed.as_str(), trim(&r.notes)];
    let card = Card::new(format!("saved:regex:{}", r.id), "", r.shown(), if folder.is_empty() { "Regex".into() } else { format!("Regex · {folder}") }, "fas fa-search")
        .section(Section::rows(vec![Row::new("Regex library").value(if folder.is_empty() { "Top level" } else { folder })])).sections(texts.iter().filter(|t| !trim(t).is_empty()).map(|t| Section::line(*t)))
        .action(Action::open("Open in Regex library", KIND, r.id.to_string())).action(Action::copy("Copy", &r.typed));
    Saved { card, folder: find.into(), tags: r.tags.clone() }
}
