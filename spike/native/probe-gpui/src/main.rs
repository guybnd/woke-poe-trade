// Can a gpui window be a see-through, click-through, always-on-top overlay?
// Runs over a small stand-in window from a second process; PoE is not needed.
// Uses WindowFromPoint (the system's own hit test), so the mouse never moves.
use gpui::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM, COLORREF};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, GetDC, GetPixel, ReleaseDC};
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

const X: i32 = 40;
const Y: i32 = 40;

unsafe extern "system" fn wndproc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, wp, lp) }
}

fn stand_in() {
    unsafe {
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc), lpszClassName: w!("WokeStandIn"),
            hbrBackground: CreateSolidBrush(COLORREF(0x0000_FF00)), ..Default::default()
        };
        RegisterClassW(&wc);
        let h = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("WokeStandIn"), w!("Woke stand-in"),
            WS_POPUP, X, Y, 360, 240, None, None, None, None).unwrap();
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        SetTimer(Some(h), 1, 20000, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER { return }
            DispatchMessageW(&m);
        }
    }
}

struct Panel { colour: u32 }
impl Render for Panel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
            .child(div().absolute().left(px(20.)).top(px(20.)).w(px(140.)).h(px(100.)).bg(rgb(self.colour)).child("Woke"))
            .child(div().absolute().left(px(20.)).top(px(140.)).w(px(140.)).h(px(40.)).bg(rgba(0x00000080)))
    }
}

fn pixel(x: i32, y: i32) -> String {
    unsafe {
        let dc = GetDC(None);
        let c = GetPixel(dc, x, y).0;
        ReleaseDC(None, dc);
        format!("#{:02x}{:02x}{:02x}", c & 255, (c >> 8) & 255, (c >> 16) & 255)
    }
}
fn class_at(x: i32, y: i32) -> String {
    unsafe {
        let h = WindowFromPoint(POINT { x, y });
        let mut b = [0u16; 64];
        let n = GetClassNameW(h, &mut b);
        String::from_utf16_lossy(&b[..n as usize])
    }
}
fn mem() -> String {
    unsafe {
        let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
        let cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as *mut _, cb).unwrap();
        format!("working set {} MB, private {} MB", c.WorkingSetSize >> 20, c.PrivateUsage >> 20)
    }
}
fn click_through(h: HWND, on: bool) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let t = WS_EX_TRANSPARENT.0 as isize;
        let l = WS_EX_LAYERED.0 as isize;
        let next = if on { ex | t | l } else { (ex | l) & !t };
        SetWindowLongPtrW(h, GWL_EXSTYLE, next);
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
    }
}

fn main() {
    if std::env::args().any(|a| a == "stand-in") { return stand_in() }
    let t0 = Instant::now();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap()).arg("stand-in").spawn().unwrap();
    std::thread::sleep(Duration::from_millis(700));
    let t1 = Instant::now();
    gpui_platform::application().run(move |cx: &mut App| {
        println!("app start {} ms", t1.elapsed().as_millis());
        let fg = unsafe { GetForegroundWindow() }.0 as isize;
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(X as f32), px(Y as f32)), size: size(px(360.), px(240.)) })),
            titlebar: None, focus: false, show: true, kind: WindowKind::PopUp, is_movable: false,
            window_background: WindowBackgroundAppearance::Transparent, ..Default::default()
        }, |_, cx| cx.new(|_| Panel { colour: 0xff0000 }));
        cx.spawn(async move |cx| {
            let win = opening.await.unwrap();
            println!("window open {} ms", t1.elapsed().as_millis());
            let h = win.update(cx, |_, w, _| match HasWindowHandle::window_handle(w).unwrap().as_raw() {
                RawWindowHandle::Win32(h) => h.hwnd.get(), _ => 0 }).unwrap();
            let hw = || HWND(h as *mut _);
            let ex = cx.background_executor().clone();
            let nap = |ms| ex.timer(Duration::from_millis(ms));
            nap(900).await;
            let mut r = windows::Win32::Foundation::RECT::default();
            unsafe { GetWindowRect(hw(), &mut r).unwrap(); println!("ex style {:#x}, rect {r:?}, dpi {}", GetWindowLongPtrW(hw(), GWL_EXSTYLE), windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(SM_CXSCREEN)); }
            let k = (r.right - r.left) as f32 / 360.0;
            let p = |x: f32, y: f32| (r.left + (x * k) as i32, r.top + (y * k) as i32);
            let (panel, shade, empty) = (p(140., 100.), p(140., 170.), p(180., 30.));
            let show = |label: &str| {
                println!("{label}: panel {} / half-black {} / empty {}", pixel(panel.0, panel.1), pixel(shade.0, shade.1), pixel(empty.0, empty.1));
                println!("   hit test: panel -> {}, empty -> {}", class_at(panel.0, panel.1), class_at(empty.0, empty.1));
            };
            show("as gpui opens it (want red, dark green, green)");
            click_through(hw(), true);
            nap(200).await;
            show("click-through on");
            win.update(cx, |p, _, cx| { p.colour = 0x0000ff; cx.notify() }).unwrap();
            nap(300).await;
            show("click-through on, redrawn blue");
            click_through(hw(), false);
            nap(200).await;
            show("click-through off");
            println!("foreground window unchanged: {}", unsafe { GetForegroundWindow() }.0 as isize == fg);
            println!("{}", mem());
            println!("total {} ms", t0.elapsed().as_millis());
            let _ = child.kill();
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
