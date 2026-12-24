//! The end of the log, for a window that opens after the lines were written.
//! Ported from main/src/woke/game-log-tail.ts.
use super::range::find_start;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

const MAX_BYTES: u64 = 256 * 1024;
/// Past this a gap is days of play: the newest part is kept.
const MAX_SINCE_BYTES: u64 = 8 * 1024 * 1024;

/// JavaScript's split at '\n', trim, and no empty lines.
pub(super) fn lines_of(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes).split('\n').map(woke_core::js::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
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
