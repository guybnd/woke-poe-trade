//! A saved list in nested folders, the same for Atlas strategies, the Regex
//! library, Trade searches and PoB builds: folding, picking several, drag and
//! drop, Alt and arrows, renaming in place, A to Z. After shared/use-saved-tree.ts.
//!
//! Nothing is drawn or saved here. A tool shows its list as a `List`; whatever
//! is done to it comes back as `Change`s, which the tool applies in the order
//! they come and then saves. `Tree` holds only what isn't saved: the picks, the
//! field that's open and the drag.
pub mod paths;
pub mod saved;
use paths::{Arrow, Drop, No, clean};

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: i64,
    /// As saved; an untidy path is the same folder as the tidy one.
    pub folder: String,
    /// As the list shows it.
    pub name: String,
}
/// What's saved of the folders.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Folders {
    /// Those that stay with nothing in them.
    pub kept: Vec<String>,
    /// None until you moved one.
    pub order: Option<Vec<String>>,
    pub closed: Vec<String>,
}
/// Why a folder can't be renamed or moved here; None when it can.
pub type Locked<'a> = &'a dyn Fn(&str) -> Option<String>;

/// A tool's list as it is now.
#[derive(Clone)]
pub struct List<'a> {
    /// All of it, in your own order.
    pub items: Vec<Item>,
    pub folders: Folders,
    /// What a filter or a view leaves. None: neither is on.
    pub only: Option<Vec<i64>>,
    /// All of it as another sort has it. None: your own order.
    pub sorted: Option<Vec<i64>>,
    /// That sort is by name, so the folders go A to Z too.
    pub folders_by_name: bool,
    /// The one that's open, or was clicked last.
    pub selected: Option<i64>,
    pub locked: Option<Locked<'a>>,
    /// The kept folders are the order too (Trade searches).
    pub kept_is_order: bool,
    /// It moves a folder with all that's in it by itself (files on the disk): no `Refile` for each.
    pub moves_folders: bool,
}
impl List<'_> {
    pub fn new(items: Vec<Item>, folders: Folders) -> Self {
        List { items, folders, only: None, sorted: None, folders_by_name: false, selected: None, locked: None, kept_is_order: false, moves_folders: false }
    }
    /// Every folder, A to Z.
    pub fn all_folders(&self) -> Vec<String> { paths::all(self.folders.kept.iter().map(String::as_str).chain(self.items.iter().map(|i| i.folder.as_str()))) }
    /// All in a folder and in those inside it.
    pub fn inside(&self, path: &str) -> Vec<i64> { self.items.iter().filter(|i| paths::below(&i.folder, path).is_some()).map(|i| i.id).collect() }
    fn get(&self, id: i64) -> Option<&Item> { self.items.iter().find(|i| i.id == id) }
    fn order(&self) -> &[String] { self.folders.order.as_deref().unwrap_or(&[]) }
    fn full_order(&self) -> Vec<String> { paths::full_order(&self.items, &self.folders.kept, self.order()) }
}

/// A row, by what it's for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum At { Item(i64), Folder(String), /** A folder being made in this one. */ New(String) }
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub at: At,
    pub depth: usize,
    /// A folder's: how much is in it, with those inside it.
    pub total: usize,
    pub open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// This folder, and all in it, is about to be at `to`: what else knows it by its path follows. Comes first.
    Moved { from: String, to: String },
    /// Your own order of all of them.
    Order(Vec<i64>),
    Refile(i64, String),
    Rename(i64, String),
    /// All three, as they are now.
    Folders(Folders),
    /// Back to your own order: something was moved in another sort.
    OwnOrder,
    Select(Option<i64>),
    /// A plain click.
    Open(i64),
    Remove(Vec<i64>),
    Copy(Vec<i64>),
    /// Something short to say.
    Note(String),
    /// The keyboard goes to this row.
    Focus(At),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Rename, Move }
/// The field in place of a row.
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub at: At,
    pub kind: Kind,
    /// What it opens with.
    pub start: String,
    /// Several, moved at once.
    pub ids: Vec<i64>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Click { pub ctrl: bool, pub shift: bool, /** The second of a double click. */ pub again: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum Drag { Items(Vec<i64>), Folder(String) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark { Before, After, Into }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { Arrow(Arrow), Rename, Delete, Backspace, Copy }

#[derive(Default)]
pub struct Tree {
    /// With Ctrl or Shift. One alone doesn't count, see `is_picked`.
    pub picked: Vec<i64>,
    pub editing: Option<Edit>,
    pub drag: Option<Drag>,
    drop: Option<Drop>,
}

/// The list while something is done to it, and what was.
struct Work<'a> { list: List<'a>, was: Folders, moved: bool, out: Vec<Change> }
impl<'a> Work<'a> {
    fn on(list: &List<'a>) -> Self { Work { list: list.clone(), was: list.folders.clone(), moved: false, out: vec![] } }
    fn done(mut self) -> Vec<Change> {
        if self.moved { self.out.push(Change::Order(self.list.items.iter().map(|i| i.id).collect())) }
        if self.list.folders != self.was { self.out.push(Change::Folders(self.list.folders)) }
        self.out
    }
    fn note(&mut self, text: impl Into<String>) { self.out.push(Change::Note(text.into())) }
    fn locked(&mut self, path: &str) -> bool {
        let why = self.list.locked.and_then(|l| l(path));
        let locked = why.is_some();
        if let Some(why) = why { self.note(why) }
        locked
    }
    fn own_order(&mut self) {
        if self.list.sorted.take().is_some() { self.out.push(Change::OwnOrder) }
        self.list.folders_by_name = false;
    }
    fn keep(&mut self, folders: Vec<String>) {
        if self.list.kept_is_order { return self.place(folders) }
        self.list.folders.kept = folders
    }
    fn place(&mut self, order: Vec<String>) {
        if self.list.kept_is_order {
            self.list.folders.kept = paths::unique(order);
            self.list.folders.order = Some(self.list.folders.kept.clone());
        } else { self.list.folders.order = Some(order) }
    }
    fn open(&mut self, path: &str) {
        let way = paths::way(path);
        self.list.folders.closed.retain(|p| !way.contains(p))
    }
    fn refile(&mut self, id: i64, folder: &str) {
        if let Some(i) = self.list.items.iter_mut().find(|i| i.id == id && clean(&i.folder) != folder) {
            i.folder = folder.into();
            self.out.push(Change::Refile(id, folder.into()));
        }
    }
    fn move_folder(&mut self, from: &str, to: &str) {
        if to.is_empty() || paths::is_under(to, from) { return }
        self.out.push(Change::Moved { from: from.into(), to: to.into() });
        let there = |f: &String| paths::moved(f, from, to);
        if !self.list.moves_folders {
            let all: Vec<_> = self.list.items.iter().map(|i| (i.id, there(&i.folder))).collect();
            for (id, folder) in all { self.refile(id, &folder) }
        }
        self.keep(self.list.folders.kept.iter().map(there).collect());
        self.list.folders.closed = self.list.folders.closed.iter().map(there).collect();
        if let Some(order) = &self.list.folders.order { self.place(paths::unique(order.iter().map(there))) }
        self.open(to);
    }
    fn move_items(&mut self, ids: &[i64], to: &Drop) -> bool {
        let Some(folder) = paths::move_items(&mut self.list.items, ids, to) else { return false };
        self.moved = true;
        let all: Vec<i64> = self.list.items.iter().map(|i| i.id).filter(|i| ids.contains(i)).collect();
        for id in all { self.refile(id, &folder) }
        self.open(&folder);
        true
    }
    fn drop_folder(&mut self, from: &str, to: &Drop) {
        let (path, before) = match paths::drop_folder(from, to, &self.list.items, &self.list.all_folders()) {
            Ok(p) => p,
            Err(No::Gone) => return,
            Err(No::Because(why)) => return self.note(why),
        };
        // A locked one can change its place, never its path, and nothing goes into one.
        if path != from {
            if self.locked(from) || self.locked(&path) { return }
            // Kept from now on, so that taking the last thing out of it doesn't remove it.
            if !self.list.folders.kept.iter().any(|f| f == from) {
                let mut kept = self.list.folders.kept.clone();
                kept.push(from.into());
                self.keep(kept);
            }
            self.move_folder(from, &path);
        }
        self.place(paths::place(&self.list.full_order(), &path, before.as_deref()));
    }
}

impl Tree {
    pub fn rows(&self, list: &List) -> Vec<Row> { self.rows_as(list, true) }
    fn rows_as(&self, list: &List, sorted: bool) -> Vec<Row> {
        let shown = |i: &&Item| list.only.as_ref().is_none_or(|o| o.contains(&i.id));
        let filtering = list.only.is_some();
        let kept = if filtering { &[] } else { &list.folders.kept[..] };
        let order = if sorted && list.folders_by_name { &[] } else { list.order() };
        let root = match list.sorted.as_ref().filter(|_| sorted) {
            Some(s) => paths::tree(s.iter().filter_map(|id| list.get(*id)).filter(shown), kept, order),
            None => paths::tree(list.items.iter().filter(shown), kept, order),
        };
        let new_in = match &self.editing { Some(Edit { at: At::New(p), .. }) => Some(p.as_str()), _ => None };
        paths::rows(&root, &list.folders.closed, filtering, new_in)
    }
    fn shown(&self, list: &List) -> Vec<i64> { self.rows(list).into_iter().filter_map(|r| match r.at { At::Item(id) => Some(id), _ => None }).collect() }

    // ---- several at once ----
    pub fn is_picked(&self, id: i64) -> bool { self.picked.len() > 1 && self.picked.contains(&id) }
    /// What a row's menu, a drag or Delete is for: all that's picked when it's one of them.
    pub fn group(&self, list: &List, id: i64) -> Vec<i64> {
        if !self.is_picked(id) { return vec![id] }
        let shown = self.shown(list);
        list.items.iter().map(|i| i.id).filter(|i| self.picked.contains(i) && shown.contains(i)).collect()
    }
    /// The words in the filter changed.
    pub fn filtered(&mut self) { self.picked.clear() }
    /// These are gone from the list.
    pub fn forget(&mut self, ids: &[i64]) { self.picked.retain(|i| !ids.contains(i)) }
    /// Like files: a click opens one, Ctrl picks one more, Shift all from the open one to here.
    pub fn click(&mut self, list: &List, id: i64, click: Click) -> Vec<Change> {
        let shown = self.shown(list);
        let place = |id: i64| shown.iter().position(|i| *i == id);
        let mut anchor = list.selected;
        if click.ctrl {
            if self.picked.is_empty() { self.picked.extend(anchor.filter(|a| shown.contains(a))) }
            if self.picked.contains(&id) { self.picked.retain(|i| *i != id) } else { self.picked.push(id); anchor = Some(id) }
        } else if let Some((a, b)) = anchor.filter(|_| click.shift).and_then(place).zip(place(id)) {
            self.picked = shown[a.min(b)..=a.max(b)].to_vec();
        } else {
            self.picked.clear();
            anchor = Some(id);
        }
        let mut out = vec![];
        if anchor != list.selected { out.push(Change::Select(anchor)) }
        if !click.ctrl && !click.shift && !click.again { out.push(Change::Open(id)) }
        out
    }

    // ---- folders ----
    pub fn toggle(&self, list: &List, path: &str) -> Vec<Change> {
        let mut w = Work::on(list);
        let closed = &mut w.list.folders.closed;
        if closed.iter().any(|p| p == path) { closed.retain(|p| p != path) } else { closed.push(path.into()) }
        w.done()
    }
    /// It and those it's in.
    pub fn open(&self, list: &List, path: &str) -> Vec<Change> { let mut w = Work::on(list); w.open(path); w.done() }
    pub fn open_all(&self, list: &List) -> Vec<Change> { let mut w = Work::on(list); w.list.folders.closed.clear(); w.done() }
    pub fn close_all(&self, list: &List) -> Vec<Change> { let mut w = Work::on(list); w.list.folders.closed = list.all_folders(); w.done() }
    /// Once: what's in a folder, and the folders right inside it.
    pub fn sort(&self, list: &List, folder: &str) -> Vec<Change> {
        let mut w = Work::on(list);
        w.own_order();
        let mut order = w.list.full_order();
        paths::sort(&mut w.list.items, &mut order, folder);
        w.moved = true;
        w.place(order);
        w.done()
    }

    // ---- drag and drop ----
    /// Whether it may start.
    pub fn drag(&mut self, list: &List, at: &At) -> bool {
        if self.editing.is_some() { return false }
        self.drag = match at { At::Item(id) => Some(Drag::Items(self.group(list, *id))), At::Folder(p) => Some(Drag::Folder(p.clone())), At::New(_) => None };
        self.drag.is_some()
    }
    /// The mouse is over this row, `y` of its height down (0 to 1); None below the rows.
    pub fn over(&mut self, at: Option<(&At, f32)>) {
        self.drop = match (&self.drag, at) {
            (None, _) => None,
            (_, None | Some((At::New(_), _))) => Some(Drop::Top),
            (Some(Drag::Folder(d)), Some((At::Folder(p), y))) => (!paths::is_under(p, d)).then(|| if y < 0.3 { Drop::BeforeFolder(p.clone()) } else { Drop::Into(p.clone()) }),
            // Never before it: that would be above all the folders next to it, not where the line is.
            (_, Some((At::Folder(p), _))) => Some(Drop::Into(p.clone())),
            // Folders come after a folder's items, never among them.
            (Some(Drag::Folder(_)), _) => None,
            (_, Some((At::Item(id), y))) => Some(if y < 0.5 { Drop::Before(*id) } else { Drop::After(*id) }),
        }
    }
    /// The mouse left the list.
    pub fn leave(&mut self) { self.drop = None }
    pub fn drag_end(&mut self) { (self.drag, self.drop) = (None, None) }
    /// The folded folder under the mouse: `open` it when it stays there half a second.
    pub fn waits_on(&self, list: &List) -> Option<&str> {
        match &self.drop { Some(Drop::Into(p)) if list.folders.closed.contains(p) => Some(p), _ => None }
    }
    /// Let go where `over` said last.
    pub fn drop(&mut self, list: &List) -> Vec<Change> {
        let (drag, to) = (self.drag.take(), self.drop.take());
        let (Some(drag), Some(to)) = (drag, to) else { return vec![] };
        let mut w = Work::on(list);
        match drag {
            Drag::Items(ids) => { w.own_order(); w.move_items(&ids, &to); }
            Drag::Folder(p) => {
                if list.folders_by_name { w.own_order() }
                w.drop_folder(&p, &to)
            }
        }
        w.done()
    }
    /// The line or box a row has during a drag. None for all of them: it's the top (`to_top`), or nowhere.
    pub fn mark(&self, at: &At) -> Option<Mark> {
        match (self.drop.as_ref()?, at) {
            (Drop::Before(d), At::Item(id)) if d == id => Some(Mark::Before),
            (Drop::After(d), At::Item(id)) if d == id => Some(Mark::After),
            (Drop::BeforeFolder(d), At::Folder(p)) if d == p => Some(Mark::Before),
            (Drop::Into(d), At::Folder(p)) if d == p => Some(Mark::Into),
            _ => None,
        }
    }
    pub fn to_top(&self) -> bool { self.drop == Some(Drop::Top) }

    // ---- keys ----
    /// A key on a row. None: it's not one of the list's.
    /// Arrows are those with Alt held, `Copy` is Ctrl + C.
    pub fn key(&mut self, list: &List, at: &At, key: Key) -> Option<Vec<Change>> {
        let mut w = Work::on(list);
        match (at, key) {
            (At::Item(id), Key::Arrow(arrow)) => {
                // By your own order, which it then goes back to.
                if let Some(to) = paths::step(&self.rows_as(list, false), &list.items, *id, arrow) {
                    w.own_order();
                    if w.move_items(&[*id], &to) { w.out.push(Change::Focus(at.clone())) }
                }
            }
            (At::Folder(_), Key::Arrow(Arrow::Left)) => return None,
            (At::Folder(p), Key::Arrow(arrow)) => {
                if list.folders_by_name { w.own_order() }
                if let Some(order) = paths::nudge(&w.list.full_order(), p, arrow == Arrow::Up) { w.place(order); w.out.push(Change::Focus(at.clone())) }
            }
            (At::Item(_) | At::Folder(_), Key::Rename) => return Some(self.edit(list, at.clone(), Kind::Rename)),
            (At::Item(id), Key::Delete | Key::Backspace) => return Some(vec![Change::Remove(self.group(list, *id))]),
            (At::Item(id), Key::Copy) => return Some(vec![Change::Copy(self.group(list, *id))]),
            _ => return None,
        }
        Some(w.done())
    }

    // ---- the field ----
    pub fn edit(&mut self, list: &List, at: At, kind: Kind) -> Vec<Change> {
        let start = match &at {
            At::Item(id) => match list.get(*id) { None => return vec![], Some(i) if kind == Kind::Rename => i.name.clone(), Some(i) => i.folder.clone() },
            At::Folder(p) => {
                let mut w = Work::on(list);
                if w.locked(p) { return w.done() }
                if kind == Kind::Rename { paths::leaf(p).into() } else { paths::parent(p).into() }
            }
            At::New(p) => return self.new_folder(list, p),
        };
        self.editing = Some(Edit { at, kind, start, ids: vec![] });
        vec![]
    }
    /// Move to a folder, for all that's picked with this one.
    pub fn edit_group(&mut self, list: &List, id: i64) -> Vec<Change> {
        let ids = self.group(list, id);
        let out = self.edit(list, At::Item(id), Kind::Move);
        if let Some(e) = self.editing.as_mut().filter(|_| ids.len() > 1) { e.ids = ids }
        out
    }
    pub fn new_folder(&mut self, list: &List, parent: &str) -> Vec<Change> {
        self.editing = Some(Edit { at: At::New(parent.into()), kind: Kind::Rename, start: String::new(), ids: vec![] });
        self.open(list, parent)
    }
    pub fn cancel_edit(&mut self) { self.editing = None }
    /// Enter, or a click elsewhere, with what the field says.
    pub fn finish_edit(&mut self, list: &List, said: &str) -> Vec<Change> {
        let Some(e) = self.editing.take() else { return vec![] };
        let (said, mut w) = (woke_base::text::trim(said), Work::on(list));
        match (&e.at, e.kind) {
            // An unchanged name stays as it was: the field may open with something else than the name.
            (At::Item(id), Kind::Rename) => if !said.is_empty() && said != e.start && list.get(*id).is_some() { w.out.push(Change::Rename(*id, said.into())) },
            (At::Item(id), Kind::Move) => {
                let ids = if e.ids.is_empty() { vec![*id] } else { e.ids };
                if ids.len() == 1 && list.get(ids[0]).is_none() { return vec![] }
                let folder = clean(said);
                for i in &list.items { if ids.contains(&i.id) { w.refile(i.id, &folder) } }
                w.open(&folder);
            }
            (At::New(_), _) if said.is_empty() => {}
            (At::New(parent), _) => {
                let path = paths::join(parent, said);
                let mut kept = w.list.folders.kept.clone();
                kept.push(path.clone());
                w.keep(paths::unique(kept));
                w.open(&path);
            }
            (At::Folder(from), kind) => {
                let to = match kind {
                    Kind::Rename if said.is_empty() => from.clone(),
                    Kind::Rename => {
                        // One name, not a path: "a / b" is "a - b".
                        let mut name = String::new();
                        for c in said.chars() { if !matches!(c, '/' | '\\') { name.push(c) } else if !name.ends_with('\u{0}') { name.push('\u{0}') } }
                        paths::join(paths::parent(from), &name.replace('\u{0}', "-"))
                    }
                    Kind::Move => paths::join(said, paths::leaf(from)),
                };
                if to != *from && w.locked(&to) { return w.done() }
                w.move_folder(from, &to);
            }
        }
        w.done()
    }
}

/// Takes these out of a tool's own list; what `put_back` needs for Undo.
pub fn take_out<T>(list: &mut Vec<T>, id: impl Fn(&T) -> i64, ids: &[i64]) -> Vec<(usize, T)> {
    let mut out = vec![];
    for (at, one) in std::mem::take(list).into_iter().enumerate() { if ids.contains(&id(&one)) { out.push((at, one)) } else { list.push(one) } }
    out
}
/// Just those, each where it was, in what the list has become since. One whose id was
/// given to another meanwhile is told to take the next free one.
pub fn put_back<T>(list: &mut Vec<T>, id: impl Fn(&T) -> i64, taken: Vec<(usize, T)>, mut renumber: impl FnMut(&mut T, i64)) {
    for (at, mut one) in taken {
        if list.iter().any(|o| id(o) == id(&one)) { let free = next_id(list.iter().map(&id)); renumber(&mut one, free) }
        list.insert(at.min(list.len()), one);
    }
}
pub fn next_id(ids: impl Iterator<Item = i64>) -> i64 { ids.max().unwrap_or(0).max(0) + 1 }
/// A filter's words, anywhere in any of these.
pub fn matches<'a>(fields: impl IntoIterator<Item = &'a str>, query: &str) -> bool {
    let q = woke_base::text::trim(query).to_lowercase();
    q.is_empty() || fields.into_iter().any(|f| f.to_lowercase().contains(&q))
}
