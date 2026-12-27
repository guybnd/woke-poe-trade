//! The update feed on this PC alone: a folder with a release in each version's own.
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
pub struct Server { /** The one that moves in from the made-up "today's app", and to how many of 100 it is given. */ pub moves: Mutex<(String, u32)>, pub newest: Mutex<String>, pub off: AtomicBool, pub slow: AtomicBool, pub sent: AtomicU64 }
pub fn serve(from: PathBuf) -> Arc<Server> {
    let s = Arc::new(Server::default());
    let l = TcpListener::bind("127.0.0.1:8765").expect("port 8765 is in use");
    let it = s.clone();
    std::thread::spawn(move || for c in l.incoming().flatten() { let (it, from) = (it.clone(), from.clone()); std::thread::spawn(move || one(&it, &from, c)); });
    s
}
fn one(s: &Server, from: &Path, mut c: TcpStream) -> Option<()> {
    let (mut line, mut range) = (String::new(), None);
    let mut r = BufReader::new(c.try_clone().ok()?);
    r.read_line(&mut line).ok()?;
    let path = line.split(' ').nth(1)?.trim_start_matches('/').replace("latest/", &format!("{}/", s.newest.lock().unwrap()));
    loop {
        line.clear();
        r.read_line(&mut line).ok()?;
        if line.trim().is_empty() { break }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("range: bytes=") { let (a, b) = v.trim().split_once('-')?; range = Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()? + 1)) }
    }
    if s.off.load(Relaxed) { return None }
    let (moves, share) = s.moves.lock().unwrap().clone();
    // `move/`: the list that today's app reads, and what it names lies beside it.
    let path = match path.strip_prefix("move/") {
        Some("latest.yml") => {
            let text = std::fs::read_to_string(from.join("../move").join(&moves).join("latest.yml")).ok()?.replace("stagingPercentage: 0", &format!("stagingPercentage: {share}"));
            return write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).ok()
        }
        Some(f) if !f.contains('/') => format!("../move/{moves}/{f}"),
        Some(f) => format!("../move/{f}"),
        None => path,
    };
    let Ok(mut f) = std::fs::File::open(from.join(&path)) else { return write!(c, "HTTP/1.1 404 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok() };
    let all = f.metadata().ok()?.len();
    let (a, b) = range.unwrap_or((0, all));
    f.seek(SeekFrom::Start(a)).ok()?;
    let head = if range.is_some() { format!("206 Part\r\nContent-Range: bytes {a}-{}/{all}", b - 1) } else { "200 OK".into() };
    write!(c, "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b - a).ok()?;
    let (mut left, mut buf) = (b - a, vec![0; 16 << 10]);
    while left > 0 {
        if path.ends_with(".pack") && s.slow.load(Relaxed) { std::thread::sleep(Duration::from_millis(150)) }
        let n = f.read(&mut buf[..(left as usize).min(16 << 10)]).ok()?;
        c.write_all(&buf[..n]).ok()?;
        s.sent.fetch_add(n as u64, Relaxed);
        left -= n as u64;
    }
    Some(())
}
