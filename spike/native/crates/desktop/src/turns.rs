//! What one thread knows, for a thread Windows calls back in the middle of its own calls:
//! asked for the title of a window of ours, it waits for that window's thread, and hands
//! this one the mouse's moves meanwhile. A second look at the state right then would end
//! the app. So an event that comes while the state is held waits its turn: it's done as
//! soon as the state is free, in the order they came.
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::panic::Location;

pub struct Turns<S, E> { state: RefCell<S>, /** Who has it, or had it last. */ by: Cell<&'static Location<'static>>, late: RefCell<VecDeque<E>>, /** The late ones are being done. */ catching_up: Cell<bool> }

impl<S, E> Turns<S, E> {
    #[track_caller]
    pub fn new(state: S) -> Self { Turns { state: RefCell::new(state), by: Cell::new(Location::caller()), late: RefCell::default(), catching_up: Cell::new(false) } }

    /// A look at the state, or a change to it. What came meanwhile is done before this returns.
    #[track_caller]
    pub fn with<R>(&self, f: impl FnOnce(&mut S) -> R, event: impl Fn(E)) -> R {
        let r = {
            let mut s = self.state.borrow_mut();
            self.by.set(Location::caller());
            f(&mut s)
        };
        if !self.late.borrow().is_empty() && !self.catching_up.replace(true) {
            loop {
                let next = self.late.borrow_mut().pop_front();
                let Some(e) = next else { break };
                event(e);
            }
            self.catching_up.set(false);
        }
        r
    }

    /// Windows called with this: done now, or in its turn. Some: it waits, and the place in the
    /// code that has the state.
    pub fn came(&self, e: E, event: impl Fn(E)) -> Option<&'static Location<'static>> {
        if self.state.try_borrow_mut().is_ok() && self.late.borrow().is_empty() { event(e); return None }
        self.late.borrow_mut().push_back(e);
        Some(self.by.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    thread_local!(static T: Turns<Vec<u32>, u32> = Turns::new(vec![]));
    fn with<R>(f: impl FnOnce(&mut Vec<u32>) -> R) -> R { T.with(|t| t.with(f, event)) }
    /// As the app's: an event looks at the state more than once.
    fn event(n: u32) { with(|s| s.push(n)); with(|s| s.push(n + 100)) }
    fn came(n: u32) -> bool { T.with(|t| t.came(n, event)).is_some() }

    /// The crash of 25 December: a window's title asked for with the state held, and the mouse
    /// moved while the window's thread was yet to answer.
    #[test]
    fn a_move_of_the_mouse_during_a_question_to_another_thread() {
        let (ask, asked) = mpsc::channel::<mpsc::Sender<&str>>();
        let window = std::thread::spawn(move || { for answer in asked { answer.send("Woke").unwrap() } });
        let title = || {
            let (tell, told) = mpsc::channel();
            ask.send(tell).unwrap();
            assert!(came(1), "it waits");
            assert!(came(2));
            told.recv().unwrap()
        };
        assert!(with(|s| { let known = title() == "Woke"; s.push(0); known }));
        assert_eq!(with(|s| s.clone()), [0, 1, 101, 2, 102], "both done, in turn, once the state was free");
        assert!(!came(3), "nothing waits now");
        assert_eq!(with(|s| s.len()), 7);
        drop(ask);
        window.join().unwrap();
    }

    #[test]
    fn it_says_who_had_the_state() {
        let t = Turns::<u32, u32>::new(0);
        let line = line!() + 1;
        let by = t.with(|_| t.came(1, |_| unreachable!()), |_| {});
        assert_eq!(by.map(|b| b.line()), Some(line));
    }

    /// One that comes while the late ones are done goes behind those still waiting.
    #[test]
    fn late_ones_keep_their_order() {
        let (t, done) = (Turns::<(), u32>::new(()), RefCell::new(vec![]));
        fn event(t: &Turns<(), u32>, done: &RefCell<Vec<u32>>, n: u32) {
            if n == 1 { t.came(3, |n| event(t, done, n)); }
            t.with(|_| (), |n| event(t, done, n));
            done.borrow_mut().push(n);
        }
        t.with(|_| { t.came(1, |_| ()); t.came(2, |_| ()); }, |n| event(&t, &done, n));
        assert_eq!(*done.borrow(), [1, 2, 3]);
    }
}
