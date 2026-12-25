//! Locks that go on after a panic. One costs the part it was in: whoever
//! needs the same lock later mustn't fall over it too.
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{LockResult, Mutex, MutexGuard};

pub fn lock<T: ?Sized>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().anyway() }

/// `m.lock().anyway()`, for every kind of lock and for a wait on one.
pub trait Anyway { type Held; fn anyway(self) -> Self::Held; }
impl<G> Anyway for LockResult<G> {
    type Held = G;
    fn anyway(self) -> G { self.unwrap_or_else(|e| e.into_inner()) }
}

/// Does this if what comes after it panics: takes back "under way", which others wait for.
/// Not to be held together with a lock that `f` takes.
pub fn on_panic<F: FnMut()>(f: F) -> impl Drop { OnPanic(f) }
struct OnPanic<F: FnMut()>(F);
impl<F: FnMut()> Drop for OnPanic<F> { fn drop(&mut self) { if std::thread::panicking() { let _ = catch_unwind(AssertUnwindSafe(&mut self.0)); } } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::RwLock;

    #[test]
    fn a_panic_costs_only_its_own_part() {
        let (m, rw) = (Mutex::new(1), RwLock::new(1));
        let broke = catch_unwind(AssertUnwindSafe(|| {
            let (_a, _b) = (m.lock(), rw.write());
            std::panic::resume_unwind(Box::new(()))
        }));
        assert!(broke.is_err() && m.is_poisoned() && rw.is_poisoned());
        *lock(&m) += 1;
        *rw.write().anyway() += 1;
        assert_eq!((*lock(&m), *rw.read().anyway()), (2, 2));
    }
    #[test]
    fn under_way_ends_with_a_panic_and_only_then() {
        let running = Mutex::new(true);
        let stop = || *lock(&running) = false;
        drop(on_panic(stop));
        assert!(*lock(&running));
        assert!(catch_unwind(AssertUnwindSafe(|| { let _ended = on_panic(stop); std::panic::resume_unwind(Box::new(())) })).is_err());
        assert!(!*lock(&running));
        // One in the clean-up itself ends there too.
        let twice = || { let _ended = on_panic(|| std::panic::resume_unwind(Box::new(2))); std::panic::resume_unwind(Box::new(1)) };
        assert_eq!(catch_unwind(twice).unwrap_err().downcast_ref(), Some(&1));
    }
}
