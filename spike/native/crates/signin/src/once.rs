//! One result that several threads wait for.
use std::sync::{Condvar, Mutex, MutexGuard};

/// A panic elsewhere mustn't leave the player unable to sign out.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

pub struct Once<T>(Mutex<Option<T>>, Condvar);
impl<T: Clone> Once<T> {
    pub fn new() -> Self { Once(Mutex::new(None), Condvar::new()) }
    /// The first one counts.
    pub fn set(&self, v: T) {
        lock(&self.0).get_or_insert(v);
        self.1.notify_all();
    }
    pub fn wait(&self) -> T {
        let done = self.1.wait_while(lock(&self.0), |v| v.is_none()).unwrap_or_else(|e| e.into_inner());
        done.clone().expect("a result")
    }
}

/// Runs its work when dropped, also by a panic.
pub struct Finally<F: FnMut()>(pub F);
impl<F: FnMut()> Drop for Finally<F> { fn drop(&mut self) { (self.0)() } }
