//! The end of the log, for a window that opens after the lines were written.
//! Ported from main/src/woke/game-log-tail.ts.
use super::range::{find_start, line_time};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

const MAX_BYTES: u64 = 256 * 1024;
/// Past this a gap is days of play: the newest part is kept.
const MAX_SINCE_BYTES: u64 = 8 * 1024 * 1024;

/// JavaScript's split at '\n', trim, and no empty lines.
pub(super) fn lines_of(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes).split('\n').map(woke_core::js::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
}

/// Whole lines between two places in the log, each with the time written on it:
/// from the first written at `since`, and of a great many the newest. Both ends
/// are the start of a line. Empty when it can't be read.
pub fn read_between(path: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> {
    let read = || -> std::io::Result<Vec<u8>> {
        let mut file = File::open(path)?;
        let mut at = from.max(to.saturating_sub(MAX_SINCE_BYTES));
        if let Some(since) = since { at = at.max(find_start(&mut file, since as f64)?) }
        // One further back, to see whether a line starts here.
        let one = u64::from(at > 0);
        file.seek(SeekFrom::Start(at - one))?;
        let mut buf = vec![];
        file.take(to.saturating_sub(at - one)).read_to_end(&mut buf)?;
        let start = if one == 0 { 0 } else { memchr::memchr(b'\n', &buf).map_or(buf.len(), |i| i + 1) };
        Ok(buf.split_off(start))
    };
    lines_of(&read().unwrap_or_default()).into_iter().map(|l| { let at = line_time(l.as_bytes()); (l, at) })
        .skip_while(|l| since.is_some_and(|s| l.1.is_none_or(|at| at < s))).collect()
}

/// `since` (ms): from the first line written then. None: no such file.
pub fn read_tail(path: &str, bytes: Option<f64>, since: Option<f64>) -> Option<Vec<String>> {
    let mut file = File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let mut want = bytes.map_or(MAX_BYTES, |b| b.clamp(1024., MAX_BYTES as f64) as u64).min(size);
    if let Some(since) = since.filter(|s| s.is_finite() && *s > 0.)
        && let Ok(at) = find_start(&mut file, since)
    {
        want = want.max((size - at.min(size)).min(MAX_SINCE_BYTES));
    }
    let mut buf = Vec::with_capacity(want as usize);
    file.seek(SeekFrom::Start(size - want)).ok()?;
    file.take(want).read_to_end(&mut buf).ok()?;
    let mut lines = lines_of(&buf);
    // The first line is usually cut in half.
    if want < size && !lines.is_empty() {
        lines.remove(0);
    }
    Some(lines)
}

#[cfg(test)]
mod tests {
    use super::read_between;
    #[test]
    fn whole_lines_between_two_places() {
        let file = std::env::temp_dir().join(format!("woke-between-{}.txt", std::process::id()));
        let lines = ["2026/11/04 18:00:01 a", "2026/11/04 18:00:02 b", "no time", "2026/11/04 18:00:04 c"];
        std::fs::write(&file, lines.join("\n") + "\nhalf").unwrap();
        let path = file.to_str().unwrap();
        let of = |since, from, to| read_between(path, since, from, to).into_iter().map(|l| l.0).collect::<Vec<_>>();
        let end = lines.join("\n").len() as u64 + 1;
        assert_eq!(of(None, 0, end), lines);
        assert_eq!(of(None, 22, end), lines[1..]);
        assert_eq!(of(None, 0, 44), lines[..2]);
        assert_eq!(of(None, end, end), [""; 0]);
        let second = read_between(path, None, 0, end)[1].1;
        assert_eq!(of(second, 0, end), lines[1..]);
        assert_eq!(read_between("not there", None, 0, 9), []);
        std::fs::remove_file(file).unwrap();
    }
}
