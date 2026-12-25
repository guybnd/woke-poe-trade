//! One thing to do after a while, on a thread that's there only while it's due.
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use woke_base::sync::{Anyway, on_panic};

#[derive(Default)]
struct State { due: Option<Instant>, waiting: bool, gone: bool, thread: Option<JoinHandle<()>> }
pub struct Later { state: Arc<(Mutex<State>, Condvar)>, run: Arc<dyn Fn() + Send + Sync> }

impl Later {
    pub fn new(run: impl Fn() + Send + Sync + 'static) -> Later { Later { state: Arc::default(), run: Arc::new(run) } }
    /// Instead of the last time set.
    pub fn after(&self, wait: Duration) {
        let mut s = self.state.0.lock().anyway();
        if s.gone { return }
        s.due = Some(Instant::now() + wait);
        self.state.1.notify_all();
        if s.waiting { return }
        s.waiting = true;
        if let Some(t) = s.thread.take() { let _ = t.join(); }
        let (state, run) = (self.state.clone(), self.run.clone());
        s.thread = Some(woke_base::spawn("scan later", move || {
            let _ended = on_panic(|| state.0.lock().anyway().waiting = false);
            let mut s = state.0.lock().anyway();
            while let Some(due) = s.due.filter(|_| !s.gone) {
                let now = Instant::now();
                if now < due { s = state.1.wait_timeout(s, due - now).anyway().0; continue }
                s.due = None;
                drop(s);
                run();
                s = state.0.lock().anyway();
            }
            s.waiting = false;
        }));
    }
    pub fn never(&self) {
        self.state.0.lock().anyway().due = None;
        self.state.1.notify_all();
    }
}
impl Drop for Later {
    fn drop(&mut self) {
        let thread = { let mut s = self.state.0.lock().anyway(); s.gone = true; s.thread.take() };
        self.state.1.notify_all();
        if let Some(t) = thread { let _ = t.join(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn it_runs_again_after_a_panic() {
        let runs = Arc::new(AtomicUsize::new(0));
        let n = runs.clone();
        let later = Later::new(move || if n.fetch_add(1, Ordering::SeqCst) == 0 { std::panic::resume_unwind(Box::new(())) });
        for want in 1..3 {
            later.after(Duration::ZERO);
            let from = Instant::now();
            while runs.load(Ordering::SeqCst) < want || later.state.0.lock().anyway().waiting {
                assert!(from.elapsed() < Duration::from_secs(10), "run {want}");
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    }
}
