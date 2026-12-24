//! Lines written between two times, for rebuilding a past run. Ported from
//! main/src/woke/game-log-range.ts: the start is found by halving the file,
//! which grows past 250 MB, and only the lines a run needs come back.
use crate::time::local_ms;
use memchr::{memchr, memchr2, memmem};
use regex::Regex;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::LazyLock;

/// With `sessions`, a plain line at least this often, so a long map with no
/// zone change doesn't look like time away.
const HEARTBEAT_MS: i64 = 5 * 60_000;
const MAX_LINES: usize = 50_000;
const PROBE: u64 = 8 * 1024;
const OPENING: &str = "***** LOG FILE OPENING *****";

// JavaScript's \S.
static WANTED: LazyLock<Regex> = LazyLock::new(|| {
    let word = r"[[^\s\x{feff}]\x{85}]+";
    Regex::new(&format!(
        r#"Generating level [0-9]+ area "|\] : You have entered |\] \[SCENE\] Set Source \[|\] : {word} \([^)]+\) is now level [0-9]+|\] : {word} has been slain\."#
    ))
    .unwrap()
});
static AFK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\] : AFK mode is now O(?:N|FF)").unwrap());

/// "2026/11/04 18:00:01 ..." on the PC's clock, as the game writes it.
pub fn line_time(line: &[u8]) -> Option<i64> {
    let b = line.get(..20)?;
    let n = |at: usize, len: usize| b[at..at + len].iter().try_fold(0i64, |n, c| c.is_ascii_digit().then(|| n * 10 + i64::from(c - b'0')));
    if (b[4], b[7], b[10], b[13], b[16], b[19]) != (b'/', b'/', b' ', b':', b':', b' ') {
        return None;
    }
    Some(local_ms(n(0, 4)?, n(5, 2)?, n(8, 2)?, n(11, 2)?, n(14, 2)?, n(17, 2)?))
}

/// The time of the first whole line starting after `pos`.
fn time_after(file: &mut File, pos: u64, size: u64, buf: &mut Vec<u8>) -> std::io::Result<Option<i64>> {
    buf.clear();
    file.seek(SeekFrom::Start(pos))?;
    file.by_ref().take(PROBE.min(size.saturating_sub(pos))).read_to_end(buf)?;
    // The first piece is the end of a line cut in half, unless at the start.
    Ok(buf.split(|&b| b == b'\n').skip(usize::from(pos > 0)).find_map(line_time))
}

/// A place in the file at or before the first line written at `from`.
pub fn find_start(file: &mut File, from: f64) -> std::io::Result<u64> {
    let size = file.metadata()?.len();
    let (mut lo, mut hi) = (0, size);
    let mut buf = Vec::with_capacity(PROBE as usize);
    while hi - lo > PROBE {
        let mid = (lo + hi) / 2;
        match time_after(file, mid, size, &mut buf)? {
            Some(t) if (t as f64) < from => lo = mid,
            _ => hi = mid,
        }
    }
    Ok(lo)
}

/// Lines as Node's readline cuts them: also at a lone \r and at Unicode's own
/// line ends, which a chat message could hold.
fn pieces(mut line: &[u8], mut each: impl FnMut(&[u8]) -> bool) -> bool {
    loop {
        let mut from = 0;
        let cut = loop {
            match memchr2(b'\r', 0xe2, &line[from..]) {
                None => break None,
                Some(i) if line[from + i] == b'\r' => break Some((from + i, 1)),
                Some(i) if matches!(line.get(from + i + 1..from + i + 3), Some([0x80, 0xa8 | 0xa9])) => break Some((from + i, 3)),
                Some(i) => from += i + 1,
            }
        };
        // "\r\n" ends one line, not two.
        let Some((at, len)) = cut.filter(|&(at, len)| !(len == 1 && at + 1 == line.len())) else {
            return each(line);
        };
        if !each(&line[..at]) {
            return false;
        }
        line = &line[at + len..];
    }
}

/// None: the file can't be opened.
pub fn read_range(path: &str, from: f64, to: f64, sessions: bool) -> Option<Vec<String>> {
    if !from.is_finite() || !to.is_finite() || to < from {
        return Some(vec![]);
    }
    let mut file = File::open(path).ok()?;
    let start = find_start(&mut file, from).ok()?;
    file.seek(SeekFrom::Start(start)).ok()?;

    let mut lines: Vec<String> = vec![];
    let mut before: Option<String> = None;
    let mut pushed_at = i64::MIN / 2;
    let opening = memmem::Finder::new(OPENING);
    let mut one = |raw: &[u8]| -> bool {
        let Some(t) = line_time(raw).filter(|&t| t as f64 >= from) else { return true };
        if t as f64 > to {
            return false;
        }
        let raw = String::from_utf8_lossy(raw);
        let text = || raw.trim_end_matches(woke_core::js::is_space).to_string();
        let count = lines.len();
        if WANTED.is_match(&raw) {
            lines.push(text());
        } else if sessions {
            let opens = opening.find(raw.as_bytes()).is_some();
            if opens || AFK.is_match(&raw) {
                // The line before a game start is when the game was last running.
                if let Some(b) = before.take().filter(|b| opens && !b.is_empty() && lines.last() != Some(b)) {
                    lines.push(b);
                }
                lines.push(text());
            } else if t - pushed_at >= HEARTBEAT_MS {
                lines.push(text());
            }
        }
        if lines.len() != count {
            pushed_at = t;
        }
        if sessions {
            before = Some(text());
        }
        lines.len() < MAX_LINES
    };

    let mut buf = vec![0u8; 256 * 1024];
    let mut held = 0;
    loop {
        if held == buf.len() {
            buf.resize(held * 2, 0);
        }
        let n = file.read(&mut buf[held..]).ok()?;
        let end = held + n;
        let mut at = 0;
        while let Some(i) = memchr(b'\n', &buf[at..end]) {
            if !pieces(&buf[at..at + i], &mut one) {
                return Some(lines);
            }
            at += i + 1;
        }
        if n == 0 {
            // The last line may still be on its way; today's app counts it too.
            pieces(&buf[at..end], &mut one);
            return Some(lines);
        }
        buf.copy_within(at..end, 0);
        held = end - at;
    }
}
