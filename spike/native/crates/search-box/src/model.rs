//! What the list shows and which row is picked, with no window in it: the
//! groups folded, opened or off, one kind at a time, and where the pick goes
//! when the list changes.
use serde_json::Value;
use std::collections::HashSet;
use woke_search::found::{Entry, Section, What};
use woke_search::groups::{self, CLOSEST, Chip, Mode, WEB};
use woke_search::lines::HELP;
use woke_search::text::{MIN_QUERY, Typed, letters_of};

/// A row of the list.
#[derive(Clone, Debug)]
pub enum Line {
    Entry(Entry),
    /// "12 more" under a folded group. `first`: the row that comes in its place.
    More { group: String, hidden: usize, first: String },
    /// The groups switched off, in one line. `first`: a row of the first of them.
    Off { groups: Vec<String>, results: usize, first: Option<String> },
}
impl Line {
    pub fn id(&self) -> &str { match self { Line::Entry(e) => &e.id, Line::More { group, .. } => group, Line::Off { .. } => "\0off" } }
    pub fn entry(&self) -> Option<&Entry> { if let Line::Entry(e) = self { Some(e) } else { None } }
}
/// A heading and its rows. `total`: with those folded away; none where a count says nothing.
#[derive(Clone, Debug)]
pub struct Group { pub label: String, pub note: Option<String>, pub capped: bool, pub total: Option<usize>, pub lines: Vec<Line> }

/// Where the pick goes once the next list is in.
#[derive(Clone, Debug, PartialEq)]
pub enum Want { Id(String), /** poe.ninja's row of a beast. */ Beast(String), /** The first card: what an example was picked for. */ Answer }
impl Want {
    fn is(&self, e: &Entry) -> bool {
        match (self, &e.what) {
            (Want::Id(id), _) => e.id == *id,
            (Want::Beast(name), What::Price(p)) => &*p.kind == "Beast" && *p.name == **name,
            (Want::Answer, What::Card(c)) => ![WEB, "Things to try"].contains(&c.group.as_str()),
            _ => false,
        }
    }
}

pub fn is_help(typed: &str) -> bool { typed.trim() == HELP }
/// Enough letters to search for.
pub fn is_search(typed: &str) -> bool { letters_of(typed) >= MIN_QUERY }

#[derive(Default)]
pub struct Model {
    pub poe2: bool,
    /// The settings' own say on the groups.
    pub picks: Value,
    raw: Vec<Section>,
    /// What `raw` was found for; none before the first.
    typed: Option<String>,
    opened: HashSet<String>,
    pub chip: Option<Chip>,
    pub chips: Vec<(Chip, usize)>,
    pub groups: Vec<Group>,
    pick: Option<Line>,
    /// It was picked for being on top, not by the player.
    on_top: bool,
    /// The picked row is in no list: a unique of the picked base.
    outside: bool,
    pub want: Option<Want>,
}
impl Model {
    pub fn typed(&self) -> Option<&str> { self.typed.as_deref() }
    pub fn picked(&self) -> Option<&Line> { self.pick.as_ref() }
    pub fn entry(&self) -> Option<&Entry> { self.pick.as_ref()?.entry() }
    pub fn lines(&self) -> impl Iterator<Item = &Line> { self.groups.iter().flat_map(|g| &g.lines) }
    pub fn kind(&self) -> Chip { self.chip.unwrap_or(Chip::All) }
    /// Nothing but a guess at the name and pages on the web.
    pub fn no_match(&self) -> bool { self.typed().is_some_and(|t| is_search(t) && !is_help(t)) && woke_search::no_match(&self.raw) }

    /// The box opens: as if nothing was searched for yet.
    pub fn start(&mut self) { *self = Model { poe2: self.poe2, picks: std::mem::take(&mut self.picks), ..Model::default() } }
    /// What was found for `typed`. A list for the same words again keeps the row
    /// you moved to, but not one that was only on top: "50d/c" typed before the
    /// prices are in still ends on its answer.
    pub fn found(&mut self, typed: &str, raw: Vec<Section>) {
        let new = self.typed() != Some(typed);
        if new { self.opened.clear(); self.outside = false }
        (self.typed, self.raw) = (Some(typed.into()), raw);
        self.lay();
        if self.chip.is_some_and(|c| !self.chips.is_empty() && !self.chips.iter().any(|k| k.0 == c)) { self.chip = None; self.lay() }
        self.settle(new);
    }
    /// The groups set another way.
    pub fn set_picks(&mut self, picks: Value) { if self.picks != picks { self.picks = picks; self.lay(); self.settle(false) } }

    fn lay(&mut self) {
        let typed = self.typed.clone().unwrap_or_default();
        // The empty box and "?" are short lists of their own.
        let plain = !is_search(&typed) || is_help(&typed);
        self.chips = if plain { vec![] } else { groups::chips(&self.raw, &self.picks, self.poe2) };
        let whole = |s: &Section, total| Group { label: s.label.clone(), note: s.note.clone(), capped: s.capped, total, lines: s.entries.iter().cloned().map(Line::Entry).collect() };
        // A guess of one row needs no count.
        let counted = |s: &Section| (s.label != CLOSEST).then_some(s.entries.len());
        if plain { self.groups = self.raw.iter().map(|s| whole(s, None)).collect(); return }
        if let Some(c) = self.chip.filter(|c| *c != Chip::All) {
            self.groups = self.raw.iter().filter(|s| Chip::of(&s.label, self.poe2) == c).map(|s| whole(s, counted(s))).collect();
            return
        }
        let (shown, off) = groups::shape(&Typed::new(&typed), &self.raw, &self.picks, &self.opened);
        let mut out: Vec<Group> = shown.into_iter().map(|s| {
            let mut lines: Vec<Line> = s.entries.into_iter().cloned().map(Line::Entry).collect();
            if let Some(first) = s.first_hidden { lines.push(Line::More { group: s.section.label.clone(), hidden: s.hidden, first: first.id.clone() }) }
            Group { lines, ..whole(&Section { entries: vec![], ..s.section.clone() }, counted(s.section)) }
        }).collect();
        if !off.is_empty() {
            let line = Line::Off { groups: off.iter().map(|s| s.label.clone()).collect(), results: off.iter().map(|s| s.entries.len()).sum(), first: off[0].entries.first().map(|e| e.id.clone()) };
            out.push(Group { label: String::new(), note: None, capped: false, total: None, lines: vec![line] });
        }
        self.groups = out;
    }
    fn settle(&mut self, new: bool) {
        let wanted = self.want.take().and_then(|w| self.reveal(&w));
        let keep = |m: &Model| m.pick.as_ref().filter(|_| !new && !m.on_top).and_then(|p| if m.outside { Some(p.clone()) } else { m.lines().find(|l| l.id() == p.id()).cloned() });
        let own = wanted.map(Line::Entry).or_else(|| keep(self));
        self.on_top = own.is_none();
        if own.is_none() { self.outside = false }
        self.pick = own.or_else(|| self.lines().next().cloned());
    }
    /// The row a jump asks for, its group opened when it's folded away or of another kind.
    fn reveal(&mut self, want: &Want) -> Option<Entry> {
        if let Some(e) = self.lines().filter_map(Line::entry).find(|e| want.is(e)) { return Some(e.clone()) }
        let (group, e) = self.raw.iter().find_map(|s| Some((s.label.clone(), s.entries.iter().find(|e| want.is(e))?.clone())))?;
        if self.chip.is_some_and(|c| Chip::of(&group, self.poe2) != c) { self.chip = None }
        self.opened.insert(group);
        self.lay();
        Some(e)
    }

    pub fn pick(&mut self, id: &str) -> bool {
        let Some(l) = self.lines().find(|l| l.id() == id).cloned() else { return false };
        (self.pick, self.on_top, self.outside) = (Some(l), false, false);
        true
    }
    /// Picks it, in the list or not.
    pub fn pick_entry(&mut self, e: &Entry) {
        if !self.pick(&e.id) { (self.pick, self.on_top, self.outside) = (Some(Line::Entry(e.clone())), false, true) }
    }
    /// Jumps to a row of the list there is; false when it has none.
    pub fn jump(&mut self, want: &Want) -> bool {
        let Some(e) = self.reveal(want) else { return false };
        self.pick(&e.id)
    }
    /// One row on, round and round.
    pub fn step(&mut self, down: bool) {
        let ids: Vec<&str> = self.lines().map(Line::id).collect();
        if ids.is_empty() { return }
        let at = self.pick.as_ref().and_then(|p| ids.iter().position(|i| *i == p.id()));
        let to = match (at, down) { (None, true) => 0, (None, false) => ids.len() - 1, (Some(i), true) => (i + 1) % ids.len(), (Some(i), false) => (i + ids.len() - 1) % ids.len() };
        let id = ids[to].to_owned();
        self.pick(&id);
    }
    /// Shows these groups in full, on the first row that was hidden.
    pub fn open(&mut self, groups: impl IntoIterator<Item = String>, first: Option<String>) {
        self.opened.extend(groups);
        self.lay();
        match first { Some(id) => { self.pick(&id); } None => self.settle(false) }
    }
    pub fn set_chip(&mut self, c: Chip) {
        self.chip = (c != Chip::All).then_some(c);
        self.lay();
        self.settle(false);
    }
    pub fn step_chip(&mut self, on: bool) {
        let n = self.chips.len();
        if n < 2 { return }
        let at = self.chips.iter().position(|c| c.0 == self.kind()).unwrap_or(0);
        self.set_chip(self.chips[(at + if on { 1 } else { n - 1 }) % n].0);
    }
    /// The row that takes the picked one's place once it's removed.
    pub fn next_to(&self, id: &str) -> Option<String> {
        let ids: Vec<&str> = self.lines().map(Line::id).collect();
        let at = ids.iter().position(|i| *i == id)?;
        ids.get(at + 1).or_else(|| ids.get(at.checked_sub(1)?)).map(|i| i.to_string())
    }
    pub fn mode(&self, label: &str) -> Mode { groups::mode(label, &self.picks) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use woke_search_rows::Card;
    fn card(group: &str, name: &str) -> Entry { Entry::card(Card::new(name, group, name, "", "")) }
    fn list(group: &str, n: usize) -> Section { Section::new(group, (0..n).map(|i| card(group, &format!("{group} {i}"))).collect()) }
    fn picked(m: &Model) -> &str { m.picked().unwrap().id() }
    #[test]
    fn the_pick_follows_the_list() {
        let mut m = Model::default();
        m.found("boss", vec![list("Bosses", 5), list("Atlas", 1)]);
        assert_eq!((picked(&m), m.groups[0].lines.len(), m.groups[0].total), ("l:Bosses 0", 4, Some(5)));
        // One only on top gives way to what comes in over it; one moved to stays.
        m.found("boss", vec![list("Answer", 1), list("Bosses", 5)]);
        assert_eq!(picked(&m), "l:Answer 0");
        m.step(true);
        m.found("boss", vec![list("Prices", 2), list("Bosses", 5)]);
        assert_eq!(picked(&m), "l:Bosses 0");
        // New words: the top one.
        m.found("bosses", vec![list("Prices", 2), list("Bosses", 5)]);
        assert_eq!(picked(&m), "l:Prices 0");
        m.step(false);
        assert!(matches!(m.picked(), Some(Line::More { hidden: 2, .. })));
        m.step(true);
        assert_eq!(picked(&m), "l:Prices 0");
    }
    #[test]
    fn more_opens_on_the_first_hidden() {
        let mut m = Model { picks: json!({ "Atlas": "off" }), ..Model::default() };
        m.found("boss", vec![list("Bosses", 5), list("Atlas", 2)]);
        let Some(Line::More { group, first, .. }) = m.groups[0].lines.last().cloned() else { panic!() };
        m.open([group], Some(first));
        assert_eq!((picked(&m), m.groups[0].lines.len()), ("l:Bosses 3", 5));
        let Some(Line::Off { groups, results: 2, first }) = m.groups[1].lines.last().cloned() else { panic!() };
        m.open(groups, first);
        assert_eq!((picked(&m), m.groups.len()), ("l:Atlas 0", 2));
        // Still open when the same words are found again, folded for others.
        m.found("boss", vec![list("Bosses", 5), list("Atlas", 2)]);
        assert_eq!((picked(&m), m.groups[0].lines.len()), ("l:Atlas 0", 5));
        m.found("bos", vec![list("Bosses", 5)]);
        assert_eq!(m.groups[0].lines.len(), 4);
    }
    #[test]
    fn a_jump_opens_what_hides_it() {
        let mut m = Model::default();
        m.found("boss", vec![list("Prices", 1), list("Bosses", 5)]);
        m.set_chip(Chip::Prices);
        assert_eq!(m.groups.len(), 1);
        m.want = Some(Want::Id("l:Bosses 4".into()));
        m.found("boss", vec![list("Prices", 1), list("Bosses", 5)]);
        assert_eq!((picked(&m), m.kind()), ("l:Bosses 4", Chip::All));
        m.want = Some(Want::Answer);
        m.found("div", vec![list(WEB, 1), list("Atlas", 5)]);
        assert_eq!(picked(&m), "l:Atlas 0");
        // A kind with nothing for the new words goes back to all.
        m.set_chip(Chip::Facts);
        m.found("dive", vec![list("Prices", 1)]);
        assert_eq!((m.kind(), picked(&m)), (Chip::All, "l:Prices 0"));
    }
    #[test]
    fn a_pick_from_the_side_stays_till_new_words() {
        let mut m = Model::default();
        m.found("belt", vec![list("Bases", 2)]);
        m.pick_entry(&card("Prices", "Headhunter"));
        m.found("belt", vec![list("Bases", 2)]);
        assert_eq!(picked(&m), "l:Headhunter");
        m.step(true);
        assert_eq!(picked(&m), "l:Bases 0");
        m.pick_entry(&card("Prices", "Headhunter"));
        m.found("belts", vec![list("Bases", 2)]);
        assert_eq!(picked(&m), "l:Bases 0");
        assert_eq!((m.next_to("l:Bases 0").as_deref(), m.next_to("l:Bases 1").as_deref()), (Some("l:Bases 1"), Some("l:Bases 0")));
    }
}
