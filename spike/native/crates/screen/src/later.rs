//! One thing to do after a while, on a thread that's there only while it's due.
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Default)]
struct State { due: Option<Instant>, waiting: bool, gone: bool, thread: Option<JoinHandle<()>> }
pub struct Later { state: Arc<(Mutex<State>, Condvar)>, run: Arc<dyn Fn() + Send + Sync> }

impl Later {
    pub fn new(run: impl Fn() + Send + Sync + 'static) -> Later { Later { state: Arc::default(), run: Arc::new(run) } }
    /// Instead of the last time set.
    pub fn after(&self, wait: Duration) {
        let mut s = self.state.0.lock().unwrap();
        if s.gone { return }
        s.due = Some(Instant::now() + wait);
        self.state.1.notify_all();
        if s.waiting { return }
        s.waiting = true;
        if let Some(t) = s.thread.take() { let _ = t.join(); }
        let (state, run) = (self.state.clone(), self.run.clone());
        s.thread = Some(woke_base::spawn("scan later", move || {
            let mut s = state.0.lock().unwrap();
            while let Some(due) = s.due.filter(|_| !s.gone) {
                let now = Instant::now();
                if now < due { s = state.1.wait_timeout(s, due - now).unwrap().0; continue }
                s.due = None;
                drop(s);
                run();
                s = state.0.lock().unwrap();
            }
            s.waiting = false;
        }));
    }
    pub fn never(&self) {
        self.state.0.lock().unwrap().due = None;
        self.state.1.notify_all();
    }
}
impl Drop for Later {
    fn drop(&mut self) {
        let thread = { let mut s = self.state.0.lock().unwrap(); s.gone = true; s.thread.take() };
        self.state.1.notify_all();
        if let Some(t) = thread { let _ = t.join(); }
    }
}
