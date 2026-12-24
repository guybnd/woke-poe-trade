//! Folders as paths ("Juicing/Breach"), the nested tree they make, and where things
//! land in it. After shared/saved-tree.ts.
use crate::{At, Item, Row};
use std::collections::HashSet;
use woke_base::{names::{by_name, by_name_and_number}, text::trim};

/// "a//b/" and "a\b" are "a/b": no empty parts, no slashes at the ends.
pub fn clean(folder: &str) -> String { folder.split(['/', '\\']).map(trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/") }
pub fn parent(path: &str) -> &str { path.rsplit_once('/').map_or("", |p| p.0) }
pub fn leaf(path: &str) -> &str { path.rsplit_once('/').map_or(path, |p| p.1) }
/// The folder itself, or one inside it.
pub fn is_under(path: &str, folder: &str) -> bool { path.strip_prefix(folder).is_some_and(|r| r.is_empty() || r.starts_with('/')) }
pub fn join(parent: &str, name: &str) -> String { clean(&format!("{parent}/{name}")) }

/// Where a thing's folder below `path` is ("" in `path` itself), when it's in there.
/// The top holds nothing this way.
pub fn below(folder: &str, path: &str) -> Option<String> {
    let (at, root) = (clean(folder), clean(path));
    (!root.is_empty() && is_under(&at, &root)).then(|| at.get(root.len() + 1..).unwrap_or("").into())
}
/// A folder's path once `from`, and all in it, is at `to`.
pub fn moved(folder: &str, from: &str, to: &str) -> String {
    let f = clean(folder);
    if f == from { to.into() } else if is_under(&f, from) { clean(&format!("{to}/{}", &f[from.len() + 1..])) } else { f }
}
/// The folder and those it's in, from the top: "a", "a/b", "a/b/c".
pub fn way(path: &str) -> Vec<String> {
    let path = clean(path);
    path.match_indices('/').map(|(i, _)| path[..i].to_string()).chain((!path.is_empty()).then(|| path.clone())).collect()
}
/// Each once, the first staying where it is.
pub fn unique(list: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    list.into_iter().filter(|p| seen.insert(p.clone())).collect()
}
/// All of them with the folders they're in, A to Z.
pub fn all<'a>(folders: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut out = unique(folders.into_iter().flat_map(way));
    out.sort_by(|a, b| by_name(a, b));
    out
}

#[derive(Default)]
pub(crate) struct Node { path: String, items: Vec<i64>, total: usize, children: Vec<Node> }
impl Node {
    fn at(&mut self, path: &str) -> &mut Node {
        let mut node = self;
        for path in way(path) {
            let i = node.children.iter().position(|c| c.path == path).unwrap_or_else(|| { node.children.push(Node { path, ..Node::default() }); node.children.len() - 1 });
            node = &mut node.children[i];
        }
        node
    }
    fn finish(&mut self, order: &[String]) {
        let rank = |n: &Node| order.iter().position(|p| *p == n.path).unwrap_or(usize::MAX);
        self.children.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| by_name(leaf(&a.path), leaf(&b.path))));
        self.total = self.items.len();
        for c in &mut self.children { c.finish(order); self.total += c.total }
    }
    fn paths(&self, out: &mut Vec<String>) { for c in &self.children { out.push(c.path.clone()); c.paths(out) } }
}
/// `kept`: folders there without anything in them. Those `order` doesn't name come after the rest, A to Z.
pub(crate) fn tree<'a>(items: impl IntoIterator<Item = &'a Item>, kept: &[String], order: &[String]) -> Node {
    let mut root = Node::default();
    for f in kept { root.at(f); }
    for i in items { root.at(&i.folder).items.push(i.id) }
    root.finish(order);
    root
}
/// Every folder, as the list shows them.
pub(crate) fn full_order(items: &[Item], kept: &[String], order: &[String]) -> Vec<String> {
    let mut out = vec![];
    tree(items, kept, order).paths(&mut out);
    out
}

/// A filter opens every folder, and leaves out those with nothing in them.
/// `new_in`: where a folder is being made, a row after all that's in there.
pub(crate) fn rows(root: &Node, closed: &[String], filtering: bool, new_in: Option<&str>) -> Vec<Row> {
    fn walk(n: &Node, depth: usize, closed: &[String], filtering: bool, out: &mut Vec<Row>) {
        // Before the folders, or they'd look like the last folder's.
        out.extend(n.items.iter().map(|id| Row { at: At::Item(*id), depth, total: 0, open: false }));
        for c in n.children.iter().filter(|c| !filtering || c.total > 0) {
            let open = filtering || !closed.contains(&c.path);
            out.push(Row { at: At::Folder(c.path.clone()), depth, total: c.total, open });
            if open { walk(c, depth + 1, closed, filtering, out) }
        }
    }
    let mut out = vec![];
    walk(root, 0, closed, filtering, &mut out);
    if let Some(parent) = new_in {
        let depth = if parent.is_empty() { 0 } else { parent.split('/').count() };
        let head = out.iter().position(|r| matches!(&r.at, At::Folder(p) if p == parent)).filter(|_| depth > 0);
        let at = head.map_or(out.len(), |h| h + 1 + out[h + 1..].iter().take_while(|r| r.depth >= depth).count());
        out.insert(at, Row { at: At::New(parent.into()), depth, total: 0, open: false });
    }
    out
}

/// Where something lands.
#[derive(Clone, Debug, PartialEq)]
pub enum Drop {
    Before(i64),
    After(i64),
    /// Before a folder: into the one it's in.
    BeforeFolder(String),
    /// Into it, last.
    Into(String),
    /// Into it, first.
    StartOf(String),
    /// The top, after what's there.
    Top,
}

/// Moves these there, in the order they have; the folder they're then in. None when there's nothing to move or the place is gone.
pub(crate) fn move_items(list: &mut Vec<Item>, ids: &[i64], to: &Drop) -> Option<String> {
    let first = list.iter().position(|i| ids.contains(&i.id))?;
    let folder = match to {
        Drop::Before(id) | Drop::After(id) => clean(&list.iter().find(|i| i.id == *id)?.folder),
        Drop::BeforeFolder(p) => parent(p).into(),
        Drop::Into(p) | Drop::StartOf(p) => p.clone(),
        Drop::Top => String::new(),
    };
    let (moving, mut rest): (Vec<Item>, Vec<Item>) = std::mem::take(list).into_iter().partition(|i| ids.contains(&i.id));
    let inside = |i: &Item| clean(&i.folder) == folder;
    let at = match to {
        // On one of those that move: they close up around it. All before the first of them stay.
        Drop::Before(id) | Drop::After(id) if ids.contains(id) => first,
        Drop::Before(id) => rest.iter().position(|i| i.id == *id).unwrap_or(rest.len()),
        Drop::After(id) => rest.iter().position(|i| i.id == *id).map_or(rest.len(), |i| i + 1),
        Drop::StartOf(_) => rest.iter().position(inside).unwrap_or(rest.len()),
        _ => rest.iter().rposition(inside).map_or(rest.len(), |i| i + 1),
    };
    rest.splice(at..at, moving);
    *list = rest;
    Some(folder)
}

pub(crate) enum No { Gone, Because(String) }
/// A folder's path after it's dropped there, and the folder it then stands before; None last.
pub(crate) fn drop_folder(from: &str, to: &Drop, items: &[Item], there: &[String]) -> Result<(String, Option<String>), No> {
    let (parent, before) = match to {
        Drop::BeforeFolder(p) => (parent(p).to_string(), Some(p.clone())),
        Drop::Into(p) | Drop::StartOf(p) => (p.clone(), None),
        Drop::Before(id) | Drop::After(id) => (clean(&items.iter().find(|i| i.id == *id).ok_or(No::Gone)?.folder), None),
        Drop::Top => (String::new(), None),
    };
    if !parent.is_empty() && is_under(&parent, from) { return Err(No::Because("A folder can't go inside itself".into())) }
    let path = join(&parent, leaf(from));
    if path != from && there.contains(&path) { return Err(No::Because(format!("There's already a folder \"{}\" there", leaf(from)))) }
    Ok((path, before.filter(|b| b != from)))
}

/// The order with a folder, and all in it, just before another, or last among those next to it.
pub(crate) fn place(order: &[String], path: &str, before: Option<&str>) -> Vec<String> {
    let (inside, mut rest): (Vec<String>, Vec<String>) = order.iter().filter(|p| *p != path).cloned().partition(|p| is_under(p, path));
    let block = std::iter::once(path.to_string()).chain(inside);
    let at = before.and_then(|b| rest.iter().position(|p| p == b)).unwrap_or_else(|| {
        let up = parent(path);
        // After the last one next to it and all in that; with none, right after the folder they're in.
        let last = rest.iter().rfind(|p| parent(p) == up);
        last.and_then(|l| rest.iter().rposition(|p| is_under(p, l)))
            .or_else(|| rest.iter().position(|p| !up.is_empty() && p == up))
            .map_or(rest.len(), |i| i + 1)
    });
    rest.splice(at..at, block);
    rest
}
/// One place up or down among those next to it. None at either end.
pub(crate) fn nudge(order: &[String], path: &str, up: bool) -> Option<Vec<String>> {
    let near: Vec<&String> = order.iter().filter(|p| parent(p) == parent(path)).collect();
    let i = near.iter().position(|p| *p == path)?;
    if up { Some(place(order, path, Some(near.get(i.checked_sub(1)?)?))) }
    else { near.get(i + 1)?; Some(place(order, path, near.get(i + 2).map(|p| p.as_str()))) }
}
/// One folder A to Z: what's in it, and the folders right inside it.
pub(crate) fn sort(items: &mut [Item], order: &mut Vec<String>, folder: &str) {
    let slots: Vec<usize> = (0..items.len()).filter(|i| clean(&items[*i].folder) == folder).collect();
    let mut sorted: Vec<Item> = slots.iter().map(|i| items[*i].clone()).collect();
    sorted.sort_by(|a, b| by_name_and_number(&a.name, &b.name));
    for (slot, i) in slots.into_iter().zip(sorted) { items[slot] = i }
    let mut kids: Vec<String> = order.iter().filter(|p| parent(p) == folder).cloned().collect();
    kids.sort_by(|a, b| by_name_and_number(leaf(a), leaf(b)));
    for k in kids { *order = place(order, &k, None) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow { Up, Down, Left }
/// Where Alt and an arrow take an item: past the next one in its folder, or over the folder's edge; Left leaves the folder.
pub(crate) fn step(rows: &[Row], items: &[Item], id: i64, arrow: Arrow) -> Option<Drop> {
    let folder_of = |id: i64| items.iter().find(|i| i.id == id).map(|i| clean(&i.folder));
    let rows: Vec<&At> = rows.iter().map(|r| &r.at).filter(|a| !matches!(a, At::New(_))).collect();
    let i = rows.iter().position(|a| **a == At::Item(id))?;
    let folder = folder_of(id)?;
    match arrow {
        Arrow::Left => (!folder.is_empty()).then_some(Drop::BeforeFolder(folder)),
        Arrow::Up => match rows[i.checked_sub(1)?] {
            At::Item(prev) => Some(Drop::Before(*prev)),
            At::Folder(p) if *p == folder => Some(Drop::BeforeFolder(folder)),
            _ => None,
        },
        Arrow::Down => match rows.get(i + 1)? {
            At::Item(next) if folder_of(*next)? == folder => Some(Drop::After(*next)),
            At::Folder(p) if parent(p) == folder => Some(Drop::StartOf(p.clone())),
            _ => None,
        },
    }
}
