//! A long list is freed on a thread of its own, whoever lets go of it last:
//! mostly the window as it draws, which would stand still meanwhile.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::mem::{self, ManuallyDrop};
use std::ops::{Deref, DerefMut};

/// From so many on it's worth a thread.
const LONG: usize = 256;

/// As how many of a list it counts.
pub trait Weigh: Send + 'static { fn weigh(&self) -> usize { 1 } }
#[derive(Clone, Debug, PartialEq)]
pub struct Away<T: Weigh>(ManuallyDrop<Vec<T>>);
impl<T: Weigh> Default for Away<T> { fn default() -> Self { vec![].into() } }
impl<T: Weigh> From<Vec<T>> for Away<T> { fn from(l: Vec<T>) -> Self { Away(ManuallyDrop::new(l)) } }
impl<T: Weigh> FromIterator<T> for Away<T> { fn from_iter<I: IntoIterator<Item = T>>(i: I) -> Self { Vec::from_iter(i).into() } }
impl<T: Weigh> Deref for Away<T> { type Target = Vec<T>; fn deref(&self) -> &Vec<T> { &self.0 } }
impl<T: Weigh> DerefMut for Away<T> { fn deref_mut(&mut self) -> &mut Vec<T> { &mut self.0 } }
impl<'a, T: Weigh> IntoIterator for &'a Away<T> { type Item = &'a T; type IntoIter = std::slice::Iter<'a, T>; fn into_iter(self) -> Self::IntoIter { self.iter() } }
impl<T: Weigh + Serialize> Serialize for Away<T> { fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { self.0.serialize(s) } }
impl<'de, T: Weigh + Deserialize<'de>> Deserialize<'de> for Away<T> { fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> { Vec::deserialize(d).map(Into::into) } }
impl<T: Weigh> Drop for Away<T> {
    fn drop(&mut self) {
        let list = mem::take(&mut *self.0);
        if list.iter().map(Weigh::weigh).sum::<usize>() < LONG { return }
        // With no thread to be had it's freed here.
        let _ = std::thread::Builder::new().name("woke-let-go".into()).stack_size(256 << 10).spawn(move || drop(list));
    }
}

#[test]
fn freed_elsewhere() {
    use std::sync::{Arc, Mutex};
    use woke_base::sync::Anyway;
    struct Told(Arc<Mutex<Vec<std::thread::ThreadId>>>);
    impl Weigh for Told {}
    impl Drop for Told { fn drop(&mut self) { self.0.lock().anyway().push(std::thread::current().id()) } }
    for (n, here) in [(LONG - 1, true), (LONG, false)] {
        let who = Arc::new(Mutex::new(vec![]));
        drop((0..n).map(|_| Told(who.clone())).collect::<Away<_>>());
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while who.lock().anyway().len() < n { assert!(std::time::Instant::now() < end); std::thread::yield_now() }
        assert!(who.lock().anyway().iter().all(|t| (*t == std::thread::current().id()) == here));
    }
}
