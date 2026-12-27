//! Tables of the game data beside items and stats: read when first asked for, and
//! kept while the data in use is the one they were read from. Newer data, or the
//! other game's own, drops them. One that didn't read is tried again a little later.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_base::lock;

/// The folder with `data` in it.
static ROOT: Mutex<Option<Arc<Path>>> = Mutex::new(None);
/// How long one that didn't read is left alone: a window that draws asks many times a second.
const AGAIN: Duration = Duration::from_secs(30);

pub(crate) fn root() -> Option<Arc<Path>> { lock(&ROOT).clone() }
/// One of the data in use, as text.
pub(crate) fn file(path: &str) -> Option<String> { std::fs::read_to_string(root()?.join("data").join(path)).ok() }
pub(crate) fn use_root(public: PathBuf) {
    let mut now = lock(&ROOT);
    // The same folder keeps what was read of it.
    if now.as_deref() != Some(&*public) { *now = Some(public.into()) }
}

/// `whole`: all its files were read.
struct Kept<T> { of: Arc<Path>, at: Instant, whole: bool, table: Option<Arc<T>> }
impl<T> Kept<T> { fn stands(&self) -> bool { self.whole || self.at.elapsed() < AGAIN } }
pub(crate) struct Table<T> { kept: Mutex<Option<Kept<T>>>, reading: Mutex<()> }
impl<T> Table<T> {
    pub const fn new() -> Table<T> { Table { kept: Mutex::new(None), reading: Mutex::new(()) } }
    fn of<R>(&self, root: &Arc<Path>, tell: impl FnOnce(&Kept<T>) -> R) -> Option<R> { lock(&self.kept).as_ref().filter(|k| k.of == *root).map(tell) }
    /// Some: nothing to read now.
    fn settled(&self, root: &Arc<Path>) -> Option<Option<Arc<T>>> { self.of(root, |k| k.stands().then(|| k.table.clone()))? }
    /// What was read; never reads.
    pub fn get(&self) -> Option<Arc<T>> { self.of(&root()?, |k| k.table.clone())? }
    /// Nothing to wait for: it was read, or can't be now.
    pub fn is_settled(&self) -> bool { root().is_some_and(|r| self.settled(&r).is_some()) }
    /// Reads it here if it wasn't, `read` given the folder with `data` in it. Two that ask at once read it once.
    pub fn get_or_read(&self, read: impl FnOnce(&Path) -> Option<T>) -> Option<Arc<T>> { self.get_or_read_all(|root| read(root).map(|t| (t, true))) }
    /// The same of several files. With it whether all were read: what is there serves until the rest is.
    pub fn get_or_read_all(&self, read: impl FnOnce(&Path) -> Option<(T, bool)>) -> Option<Arc<T>> {
        let root = root()?;
        if let Some(t) = self.settled(&root) { return t }
        let _one = lock(&self.reading);
        if let Some(t) = self.settled(&root) { return t }
        let (table, whole) = read(&root).map_or((None, false), |(t, whole)| (Some(Arc::new(t)), whole));
        *lock(&self.kept) = Some(Kept { of: root, at: Instant::now(), whole, table: table.clone() });
        table
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_table_goes_with_its_data_and_a_failed_read_is_tried_again() {
        let (a, b): (Arc<Path>, Arc<Path>) = (Path::new("a").into(), Path::new("b").into());
        let t = Table::new();
        let put = |at, whole, n: Option<i32>| *lock(&t.kept) = Some(Kept { of: a.clone(), at, whole, table: n.map(Arc::new) });
        let long_ago = Instant::now().checked_sub(AGAIN * 2).expect("a computer on for a minute");
        put(long_ago, true, Some(1));
        assert_eq!((t.settled(&a), t.settled(&b)), (Some(Some(Arc::new(1))), None));
        put(Instant::now(), false, None);
        assert_eq!(t.settled(&a), Some(None));
        put(long_ago, false, None);
        assert_eq!(t.settled(&a), None);
        // Half of it: shown meanwhile, and read again.
        put(long_ago, false, Some(2));
        assert_eq!((t.settled(&a), t.of(&a, |k| k.table.clone())), (None, Some(Some(Arc::new(2)))));
    }
}
