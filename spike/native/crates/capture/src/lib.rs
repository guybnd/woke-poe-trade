//! A picture of part of the game's window, by the fastest way that works.
//!
//! Only looks at the screen, by Windows' own capture functions; nothing here
//! touches the game's process. `Grab` holds nothing until the first `shot` and
//! gives it all back at `rest` or when dropped: no thread, no timer.
//! See README.md for what each way can and can't do.
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod device;
#[cfg(windows)]
mod gdi;
#[cfg(windows)]
mod window;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
/// 4 bytes a pixel, blue first, no gaps between rows.
pub struct Picture { pub w: i32, pub h: i32, pub data: Vec<u8> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Windows Graphics Capture of the game's window: nothing over it shows.
    Window,
    /// Desktop duplication: the screen, with whatever is over the game.
    Desktop,
    /// Today's app's: a copy of the screen by GDI, the overlay included.
    Gdi,
}

/// All one colour: a way that gave nothing. A real grab of a game never is.
pub fn blank(p: &Picture) -> bool {
    let px = p.data.as_chunks::<4>().0;
    px.first().is_none_or(|f| px.iter().step_by(7).all(|q| q[..3] == f[..3]))
}

#[cfg(windows)]
pub use here::{Grab, may_go_without_border};
#[cfg(windows)]
mod here {
    use super::{Picture, Rect, Way, blank, desktop::Desktop, gdi, window::Window};
    use windows::Win32::Foundation::HWND;

    /// Grabs the window given. Made for one thread at a time.
    pub struct Grab { hwnd: isize, ways: Vec<Way>, desktop: Option<Desktop>, window: Option<Window>, used: Option<Way>, /** Didn't work since the last `rest`. */ bad: Vec<Way> }
    // The parts are free-threaded COM objects.
    unsafe impl Send for Grab {}

    /// Whether Windows lets this program capture a window without a border.
    pub fn may_go_without_border() -> Result<(), String> { super::window::may_go_without() }

    impl Grab {
        /// The best way first. Capturing the window is only used where Windows
        /// can leave its yellow border out.
        pub fn new(hwnd: isize) -> Grab { Grab::by(hwnd, &[Way::Window, Way::Desktop, Way::Gdi]) }
        /// By these ways, the next when one fails or gives a blank picture.
        pub fn by(hwnd: isize, ways: &[Way]) -> Grab { Grab { hwnd, ways: ways.to_vec(), desktop: None, window: None, used: None, bad: vec![] } }
        /// How the last one was made.
        pub fn used(&self) -> Option<Way> { self.used }

        /// `part`, counted from the corner of the window's inside.
        pub fn shot(&mut self, part: Rect) -> Result<Picture, String> {
            if part.w <= 0 || part.h <= 0 { return Err("nothing to grab".into()) }
            let mut why = vec![];
            let mut empty = None;
            for way in self.ways.clone() {
                if self.bad.contains(&way) { continue }
                // A lost device, a changed screen mode, a resized window: from new, once.
                let got = self.one(way, part).or_else(|_| { self.close(way); self.one(way, part) });
                match got {
                    Ok(p) if !blank(&p) => { self.used = Some(way); return Ok(p) }
                    Ok(p) => { why.push(format!("{way:?}: a blank picture")); empty = Some(p) }
                    Err(e) => { why.push(format!("{way:?}: {e}")); self.bad.push(way) }
                }
                self.close(way);
            }
            self.used = None;
            // None works: all get another chance next time.
            if self.bad.len() == self.ways.len() { self.bad.clear() }
            // All blank: the screen may well be.
            empty.ok_or_else(|| why.join("; "))
        }
        fn one(&mut self, way: Way, part: Rect) -> windows::core::Result<Picture> {
            let hwnd = HWND(self.hwnd as *mut _);
            match way {
                Way::Gdi => gdi::shot(hwnd, part),
                Way::Desktop => {
                    if self.desktop.is_none() { self.desktop = Some(Desktop::open(hwnd)?) }
                    self.desktop.as_mut().unwrap().shot(hwnd, part)
                }
                Way::Window => {
                    if self.window.is_none() { self.window = Some(Window::open(hwnd)?) }
                    self.window.as_mut().unwrap().shot(hwnd, part)
                }
            }
        }
        /// Closes everything; the next `shot` sets it up again.
        pub fn rest(&mut self) { (self.window, self.desktop) = (None, None); self.bad.clear() }
        fn close(&mut self, way: Way) { match way { Way::Window => self.window = None, Way::Desktop => self.desktop = None, Way::Gdi => {} } }
    }
}
