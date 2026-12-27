//! Today's page in a browser tab, for both games: a small server that isn't
//! there until the player opens the tab, and is gone again a minute after the
//! last one closed. With `--listen` it stays, and other devices may reach it.
//!
//! Who is let in: guard.rs. README.md has the whole of it.
pub mod guard;
mod http;
pub mod listen;
pub mod settings;
mod socket;

use guard::{Keys, Seen, Verdict};
pub use http::{Answer, Ask};
pub use listen::Listen;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Words to one tab. From any thread; never waits for it.
pub type Say = Arc<dyn Fn(String) + Send + Sync>;

/// What the app does for the tabs. Made for the first request that was let in,
/// dropped once no tab is left.
pub trait App: Send + Sync {
    /// A file, `/config` or a request passed on. It may take its time.
    fn ask(&self, ask: Ask) -> Answer;
    /// A tab connected. Dropped when it goes. `afar`: on another device.
    fn line(&self, say: Say, afar: bool) -> Box<dyn Line>;
}
pub trait Line: Send {
    fn hear(&mut self, words: &str);
}
pub type Make = Arc<dyn Fn() -> Arc<dyn App> + Send + Sync>;

/// Requests and tabs at once. A page loads over about six.
const MOST: usize = 64;
/// Those that didn't show the key yet: all together, and from one address, so
/// that no single device can keep the others out.
const NEW_MOST: usize = 128;
const NEW_MOST_EACH: usize = 32;
/// Tried before any free one: the browser keeps the page's looks by address.
pub const PORT: u16 = 8585;

pub struct Options {
    /// None: this computer only, and gone when no tab is left.
    pub listen: Option<Listen>,
    /// With `--listen`: where the key of the devices that were let in is kept,
    /// so they stay in when the app starts again.
    pub key_file: PathBuf,
    pub make: Make,
    /// With no tab open for this long, everything goes.
    pub idle: Duration,
}

struct Busy { /** Requests and tabs that were let in. */ open: usize, /** Who hasn't shown the key yet. */ new: Vec<IpAddr>, last: Instant, app: Option<Arc<dyn App>>, over: bool }
pub(crate) struct Shared {
    busy: Mutex<Busy>,
    changed: Condvar,
    pub(crate) keys: Keys,
    make: Make,
    /// The sockets of the tabs, to end them.
    lines: Mutex<Vec<(usize, TcpStream)>>,
    count: AtomicUsize,
    stop: AtomicBool,
    listen: Option<Listen>,
}
pub(crate) use woke_base::lock;

pub struct Server { shared: Arc<Shared>, at: SocketAddr, /** Another program had the usual port. */ pub moved: bool, threads: Vec<JoinHandle<()>> }

impl Server {
    pub fn start(o: Options) -> io::Result<Server> { Server::start_within(o, guard::CODE_USED) }
    /// For a test that can't wait as long: `used` is how long this computer's own link still lets in once it was used.
    #[doc(hidden)]
    pub fn start_within(o: Options, used: Duration) -> io::Result<Server> {
        let (listener, moved) = match &o.listen {
            Some(l) => (TcpListener::bind((l.ip, l.port))?, false),
            None => {
                // A browser may try the newer kind of address first: with
                // another program there, the port counts as taken.
                let free = |port| !matches!(TcpListener::bind((std::net::Ipv6Addr::LOCALHOST, port)), Err(e) if e.kind() == io::ErrorKind::AddrInUse);
                let here = |port| if port == 0 || free(port) { TcpListener::bind((Ipv4Addr::LOCALHOST, port)) } else { Err(io::ErrorKind::AddrInUse.into()) };
                match here(PORT) { Ok(l) => (l, false), Err(_) => (here(0)?, true) }
            }
        };
        let at = listener.local_addr()?;
        let keys = Keys::new(o.listen.is_some().then_some(o.key_file.as_path()), used)?;
        let shared = Arc::new(Shared {
            busy: Mutex::new(Busy { open: 0, new: vec![], last: Instant::now(), app: None, over: false }), changed: Condvar::new(), keys, make: o.make,
            lines: Mutex::default(), count: AtomicUsize::new(0), stop: AtomicBool::new(false), listen: o.listen,
        });
        let (a, b) = (shared.clone(), shared.clone());
        let named = |name: &str| std::thread::Builder::new().name(name.into()).stack_size(256 << 10);
        let threads = vec![
            named("browser tab").spawn(move || accept(&a, listener))?,
            named("browser tab ends").spawn(move || rest(&b, at, o.idle))?,
        ];
        Ok(Server { shared, at, moved, threads })
    }
    pub fn port(&self) -> u16 { self.at.port() }
    /// It ended by itself: nobody was there.
    pub fn is_over(&self) -> bool { lock(&self.shared.busy).over }
    /// The address that lets this computer's browser in, for the next minutes.
    /// None: it's over.
    pub fn link(&self) -> Option<String> {
        let mut busy = lock(&self.shared.busy);
        if busy.over { return None }
        // The browser may take a while to start.
        busy.last = Instant::now();
        let ip = self.at.ip();
        let here = if ip.is_unspecified() || ip.is_loopback() { IpAddr::V4(Ipv4Addr::LOCALHOST) } else { ip };
        let host = if here.is_loopback() { guard::NAME.to_string() } else { listen::host(here) };
        Some(self.shared.keys.link(&format!("{host}:{}", self.at.port()), true))
    }
    /// The same for another device. None: they can't reach this at all.
    pub fn link_from_afar(&self) -> Option<String> {
        let l = self.shared.listen.as_ref()?;
        let ip = Some(self.at.ip()).filter(|ip| !ip.is_unspecified()).or_else(|| listen::own_address(self.at.ip()))?;
        if ip.is_loopback() { return None }
        let host = l.name.clone().unwrap_or_else(|| listen::host(ip));
        Some(self.shared.keys.link(&format!("{host}:{}", self.at.port()), false))
    }
    /// What the tabs were served with changed: each connects anew.
    pub fn renew(&self) {
        lock(&self.shared.busy).app = None;
        self.shared.end_lines();
    }
    pub fn stop(mut self) { self.end() }
    fn end(&mut self) {
        self.shared.over(&mut lock(&self.shared.busy));
        self.shared.changed.notify_all();
        self.shared.end_lines();
        for t in self.threads.drain(..) { let _ = t.join(); }
    }
}
impl Drop for Server { fn drop(&mut self) { self.end() } }

/// A connection that has to show the key first.
struct New { shared: Arc<Shared>, from: IpAddr }
impl New {
    /// It did: from here on it keeps what a tab is served with.
    fn let_in(self) -> Option<Open> {
        let mut busy = lock(&self.shared.busy);
        if busy.over || busy.open >= MOST { return None }
        busy.open += 1;
        busy.last = Instant::now();
        self.shared.changed.notify_all();
        Some(Open(self.shared.clone()))
    }
}
impl Drop for New {
    fn drop(&mut self) {
        let mut busy = lock(&self.shared.busy);
        if let Some(i) = busy.new.iter().position(|a| *a == self.from) { busy.new.swap_remove(i); }
    }
}
/// One request or tab that was let in, counted while it lasts.
pub(crate) struct Open(Arc<Shared>);
impl Open {
    pub(crate) fn app(&self) -> Arc<dyn App> {
        let mut busy = lock(&self.0.busy);
        if let Some(a) = &busy.app { return a.clone() }
        // Held on purpose: two at once would make two.
        let made = (self.0.make)();
        // Over while this one was read: it isn't kept.
        if !busy.over { busy.app = Some(made.clone()) }
        made
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        let mut busy = lock(&self.0.busy);
        busy.open -= 1;
        busy.last = Instant::now();
        self.0.changed.notify_all();
    }
}
impl Shared {
    fn over(&self, busy: &mut Busy) {
        (busy.over, busy.app) = (true, None);
        self.stop.store(true, SeqCst);
    }
    fn new(self: &Arc<Self>, from: IpAddr) -> Option<New> {
        let mut busy = lock(&self.busy);
        if busy.over || busy.new.len() >= NEW_MOST || busy.new.iter().filter(|a| **a == from).count() >= NEW_MOST_EACH { return None }
        busy.new.push(from);
        Some(New { shared: self.clone(), from })
    }
    pub(crate) fn line_opened(&self, stream: &TcpStream) -> io::Result<usize> {
        let id = self.count.fetch_add(1, SeqCst);
        lock(&self.lines).push((id, stream.try_clone()?));
        Ok(id)
    }
    pub(crate) fn line_gone(&self, id: usize) { lock(&self.lines).retain(|l| l.0 != id) }
    fn end_lines(&self) { for (_, s) in &*lock(&self.lines) { let _ = s.shutdown(std::net::Shutdown::Both); } }
    pub(crate) fn seen(&self, at: SocketAddr) -> Seen<'_> { Seen { at, name: self.listen.as_ref().and_then(|l| l.name.as_deref()) } }
}

fn accept(shared: &Arc<Shared>, listener: TcpListener) {
    for stream in listener.incoming() {
        if shared.stop.load(SeqCst) { return }
        let Ok(stream) = stream else {
            // Out of handles, most likely: not as fast as it can.
            std::thread::sleep(Duration::from_millis(50));
            continue
        };
        let Some(new) = stream.peer_addr().ok().and_then(|a| shared.new(a.ip().to_canonical())) else { continue };
        let shared = shared.clone();
        let _ = std::thread::Builder::new().name("browser tab asks".into()).stack_size(1 << 20).spawn(move || serve(&shared, stream, new));
    }
}
/// Asleep while a tab is there, and with `--listen` also while none is.
fn rest(shared: &Arc<Shared>, at: SocketAddr, idle: Duration) {
    let mut busy = lock(&shared.busy);
    while !busy.over {
        let nothing = busy.app.is_none() && shared.listen.is_some();
        if busy.open > 0 || nothing { busy = shared.changed.wait(busy).unwrap_or_else(|e| e.into_inner()); continue }
        let left = idle.saturating_sub(busy.last.elapsed());
        if !left.is_zero() { busy = shared.changed.wait_timeout(busy, left).unwrap_or_else(|e| e.into_inner()).0; continue }
        if shared.listen.is_some() { busy.app = None } else { shared.over(&mut busy) }
    }
    drop(busy);
    // The one that waits for a caller gets one, and sees that it's over.
    let here = match at.ip() { ip if !ip.is_unspecified() => ip, IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(), IpAddr::V6(_) => std::net::Ipv6Addr::LOCALHOST.into() };
    let _ = TcpStream::connect_timeout(&SocketAddr::new(here, at.port()), Duration::from_secs(2));
}

fn serve(shared: &Arc<Shared>, stream: TcpStream, new: New) {
    let Ok(at) = stream.local_addr() else { return };
    // To its own address on the network this computer also comes from there.
    let afar = !new.from.is_loopback() && new.from != at.ip().to_canonical();
    let Some(mut call) = http::read_head(&stream) else { return };
    let answer = match guard::check(&call.head, &shared.seen(at), &shared.keys) {
        Verdict::No => Answer::empty(403),
        Verdict::Ask => Answer::page(403, "Open this from the app", "Right-click the Woke PoE Trade icon by the clock and pick Open in Browser."),
        Verdict::LetIn(cookie) => {
            let mut a = Answer::page(200, "Opening", "Woke PoE Trade opens in a moment.");
            a.headers.push(format!("set-cookie: {cookie}"));
            // Sent by our own page, so the browser takes the cookie along.
            a.headers.push("refresh: 0;url=/".into());
            a
        }
        Verdict::Line => {
            if let Some(open) = new.let_in() { socket::run(shared, stream, call, &open, afar) }
            return
        }
        Verdict::Yes => {
            let Some(open) = new.let_in() else { return http::write(&stream, &Answer::empty(503)) };
            let answer = match http::read_body(&stream, &mut call) { Ok(()) => open.app().ask(call.into_ask()), Err(status) => Answer::empty(status) };
            return http::write(&stream, &answer)
        }
    };
    http::write(&stream, &answer);
}
