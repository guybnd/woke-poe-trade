//! Work on a thread of its own: await it, block on it, or drop it to cancel.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

/// Says whether the caller still wants the answer. Checked before each request.
#[derive(Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub const CANCELLED: &str = "Cancelled";

struct Slot<T> {
    value: Option<Result<T, String>>,
    waker: Option<Waker>,
}

struct Shared<T> {
    slot: Mutex<Slot<T>>,
    done: Condvar,
}

/// A started job. Dropping it cancels: a request still waiting its turn isn't sent.
pub struct Job<T> {
    shared: Arc<Shared<T>>,
    cancel: Cancel,
}

/// A panic elsewhere mustn't take the app's network side down with it.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Hands the answer over when dropped, so a job that panicked still ends.
struct Finish<T>(Arc<Shared<T>>, Option<Result<T, String>>);

impl<T> Drop for Finish<T> {
    fn drop(&mut self) {
        let mut slot = lock(&self.0.slot);
        slot.value = Some(self.1.take().unwrap_or_else(|| Err("The request failed".into())));
        let waker = slot.waker.take();
        drop(slot);
        self.0.done.notify_all();
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T: Send + 'static> Job<T> {
    pub fn spawn(work: impl FnOnce(&Cancel) -> Result<T, String> + Send + 'static) -> Self {
        let shared = Arc::new(Shared { slot: Mutex::new(Slot { value: None, waker: None }), done: Condvar::new() });
        let cancel = Cancel::default();
        let (theirs, token) = (Finish(shared.clone(), None), cancel.clone());
        // A thread that can't start drops `theirs`, which ends the job with an error.
        let _ = std::thread::Builder::new().name("woke-net".into()).spawn(move || {
            let mut finish = theirs;
            finish.1 = Some(work(&token));
        });
        Job { shared, cancel }
    }

    /// Starts the job and calls `then` on its thread with the answer. The token
    /// cancels it: nothing is called afterwards.
    pub fn start(work: impl FnOnce(&Cancel) -> Result<T, String> + Send + 'static, then: impl FnOnce(Result<T, String>) + Send + 'static) -> Cancel {
        let cancel = Cancel::default();
        let token = cancel.clone();
        let _ = std::thread::Builder::new().name("woke-net".into()).spawn(move || {
            let answer = work(&token);
            if !token.is_cancelled() {
                then(answer);
            }
        });
        cancel
    }

    /// Blocks until the answer is in. Not for the window's own thread.
    pub fn wait(self) -> Result<T, String> {
        let mut slot = lock(&self.shared.slot);
        loop {
            if let Some(v) = slot.value.take() {
                return v;
            }
            slot = self.shared.done.wait(slot).unwrap_or_else(|e| e.into_inner());
        }
    }

    /// As `wait`, giving up (and cancelling) after `limit`.
    pub fn wait_for(self, limit: Duration) -> Result<T, String> {
        let slot = lock(&self.shared.slot);
        let (mut slot, _) = self.shared.done.wait_timeout_while(slot, limit, |s| s.value.is_none()).unwrap_or_else(|e| e.into_inner());
        slot.value.take().unwrap_or_else(|| Err("Timed out".into()))
    }

    pub fn cancel(&self) {
        self.cancel.cancel();
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

impl<T> Future for Job<T> {
    type Output = Result<T, String>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut slot = lock(&self.shared.slot);
        match slot.value.take() {
            Some(v) => Poll::Ready(v),
            None => {
                slot.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}
