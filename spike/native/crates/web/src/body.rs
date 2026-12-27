//! What a request of the page is answered with, as the stream the browser reads.
//! Windows' own memory stream makes a copy; this one has the bytes themselves,
//! and knows how much of them the browser still holds.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use windows::Win32::Foundation::{E_NOTIMPL, S_FALSE, S_OK, STG_E_ACCESSDENIED, STG_E_INVALIDFUNCTION, STG_E_REVERTED};
use windows::Win32::System::Com::*;
use windows::core::{HRESULT, Ref, Result, implement};

struct Body { bytes: Mutex<Option<Vec<u8>>>, size: u64, /** Read to its end once. */ read: AtomicBool }
static ALL: Mutex<Vec<Weak<Body>>> = Mutex::new(vec![]);
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

#[implement(IStream)]
struct Stream { body: Arc<Body>, at: AtomicU64 }

pub fn stream(bytes: Vec<u8>) -> IStream {
    let body = Arc::new(Body { size: bytes.len() as u64, bytes: Mutex::new(Some(bytes)), read: AtomicBool::new(false) });
    let mut all = lock(&ALL);
    all.retain(|b| b.strong_count() > 0);
    all.push(Arc::downgrade(&body));
    Stream { body, at: AtomicU64::new(0) }.into()
}
/// How many answers the browser still holds, and their bytes.
pub fn held() -> (usize, u64) {
    let all: Vec<_> = lock(&ALL).iter().filter_map(Weak::upgrade).collect();
    all.iter().filter_map(|b| lock(&b.bytes).as_ref().map(|v| v.capacity() as u64)).fold((0, 0), |(n, sum), size| (n + 1, sum + size))
}
/// The bytes of those it has read to the end go, whether or not it lets go of
/// the stream: it asks again for what it wants again. The same two numbers.
pub fn let_go() -> (usize, u64) {
    let all: Vec<_> = lock(&ALL).iter().filter_map(Weak::upgrade).collect();
    all.iter().filter(|b| b.read.load(Ordering::Relaxed)).filter_map(|b| lock(&b.bytes).take()).fold((0, 0), |(n, sum), v| (n + 1, sum + v.capacity() as u64))
}

impl Stream_Impl {
    /// The next bytes, at most so many, given to `to`; its answer is how many it took.
    fn next(&self, most: u64, to: impl FnOnce(&[u8]) -> Result<u64>) -> Result<u64> {
        let bytes = lock(&self.body.bytes);
        let Some(all) = bytes.as_deref() else { return Err(STG_E_REVERTED.into()) };
        let at = self.at.load(Ordering::Relaxed).min(self.body.size);
        let end = at.saturating_add(most).min(self.body.size);
        let took = to(&all[at as usize..end as usize])?;
        // Where it stands behind the end, it stays.
        if took > 0 { self.at.store(at + took, Ordering::Relaxed) }
        if at + took == self.body.size { self.body.read.store(true, Ordering::Relaxed) }
        Ok(took)
    }
}
impl ISequentialStream_Impl for Stream_Impl {
    fn Read(&self, into: *mut core::ffi::c_void, most: u32, got: *mut u32) -> HRESULT {
        // SAFETY: the reader gives room for `most` bytes.
        let took = self.next(most as u64, |b| { unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), into.cast(), b.len()) }; Ok(b.len() as u64) });
        if !got.is_null() { unsafe { *got = *took.as_ref().unwrap_or(&0) as u32 } }
        match took { Ok(n) if n < most as u64 => S_FALSE, Ok(_) => S_OK, Err(e) => e.code() }
    }
    fn Write(&self, _: *const core::ffi::c_void, _: u32, _: *mut u32) -> HRESULT { STG_E_ACCESSDENIED }
}
impl IStream_Impl for Stream_Impl {
    fn Seek(&self, by: i64, from: STREAM_SEEK, now: *mut u64) -> Result<()> {
        let from = match from { STREAM_SEEK_SET => 0, STREAM_SEEK_CUR => self.at.load(Ordering::Relaxed), STREAM_SEEK_END => self.body.size, _ => return Err(STG_E_INVALIDFUNCTION.into()) };
        let at = from.checked_add_signed(by).ok_or(STG_E_INVALIDFUNCTION)?;
        self.at.store(at, Ordering::Relaxed);
        if !now.is_null() { unsafe { *now = at } }
        Ok(())
    }
    fn CopyTo(&self, to: Ref<IStream>, most: u64, read: *mut u64, written: *mut u64) -> Result<()> {
        let to = to.ok()?;
        let mut all = 0;
        while all < most {
            let took = self.next((most - all).min(1 << 20), |b| {
                let mut n = 0;
                if !b.is_empty() { unsafe { to.Write(b.as_ptr().cast(), b.len() as u32, Some(&mut n)) }.ok()? }
                Ok(n as u64)
            })?;
            if took == 0 { break }
            all += took;
        }
        for p in [read, written] { if !p.is_null() { unsafe { *p = all } } }
        Ok(())
    }
    fn Stat(&self, into: *mut STATSTG, _: &STATFLAG) -> Result<()> {
        if into.is_null() { return Err(windows::Win32::Foundation::STG_E_INVALIDPOINTER.into()) }
        // SAFETY: the caller's own struct, which may hold anything so far. Read only, and no name.
        unsafe { into.write(STATSTG { r#type: STGTY_STREAM.0 as u32, cbSize: self.body.size, ..Default::default() }) }
        Ok(())
    }
    fn Clone(&self) -> Result<IStream> { Ok(Stream { body: self.body.clone(), at: AtomicU64::new(self.at.load(Ordering::Relaxed)) }.into()) }
    fn SetSize(&self, _: u64) -> Result<()> { Err(STG_E_ACCESSDENIED.into()) }
    fn Commit(&self, _: &STGC) -> Result<()> { Ok(()) }
    fn Revert(&self) -> Result<()> { Ok(()) }
    fn LockRegion(&self, _: u64, _: u64, _: &LOCKTYPE) -> Result<()> { Err(E_NOTIMPL.into()) }
    fn UnlockRegion(&self, _: u64, _: u64, _: u32) -> Result<()> { Err(E_NOTIMPL.into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Shell::SHCreateMemStream;

    fn read(s: &IStream, most: usize) -> (HRESULT, Vec<u8>) {
        let (mut into, mut got) = (vec![0; most], 0);
        let r = unsafe { s.Read(into.as_mut_ptr().cast(), most as u32, Some(&mut got)) };
        into.truncate(got as usize);
        (r, into)
    }
    fn seek(s: &IStream, by: i64, from: STREAM_SEEK) -> Option<u64> {
        let mut now = 0;
        unsafe { s.Seek(by, from, Some(&mut now)) }.ok().map(|()| now)
    }
    /// One test: the count is of the whole program.
    #[test]
    fn as_windows_own_but_with_no_copy() {
        let bytes: Vec<u8> = (0..3_000_000u32).map(|n| (n * 7 >> 3) as u8).collect();
        let theirs = unsafe { SHCreateMemStream(Some(&bytes)) }.unwrap();
        let (ours, empty) = (stream(bytes.clone()), stream(vec![]));
        assert_eq!(held(), (2, 3_000_000));
        assert_eq!(read(&empty, 10).1, []);
        for (own, s) in [(false, &theirs), (true, &ours)] {
            assert_eq!(read(s, 5).1, bytes[..5]);
            // Wine's own can't; there only ours is asked.
            let twin = unsafe { s.Clone() };
            assert!(twin.is_ok() || !own);
            assert_eq!(seek(s, 10, STREAM_SEEK_CUR), Some(15));
            assert_eq!(read(s, 1 << 20).1, bytes[15..15 + (1 << 20)]);
            if let Ok(twin) = twin { assert_eq!(read(&twin, 3).1, bytes[5..8], "a twin reads from its own place") }
            assert_eq!(seek(s, -4, STREAM_SEEK_END), Some(2_999_996));
            assert_eq!(read(s, 100).1, bytes[2_999_996..]);
            assert_eq!(read(s, 100).1, []);
            assert_eq!(seek(s, -1, STREAM_SEEK_SET), None);
            assert_eq!(seek(s, 0, STREAM_SEEK_SET), Some(0));
            let mut stat = STATSTG::default();
            unsafe { s.Stat(&mut stat, STATFLAG_NONAME) }.unwrap();
            assert_eq!(stat.cbSize, 3_000_000);
            let (to, mut n) = (unsafe { SHCreateMemStream(None) }.unwrap(), 0);
            let copied = unsafe { s.CopyTo(&to, u64::MAX, None, Some(&mut n)) };
            assert!(copied.is_ok() || !own);
            if copied.is_err() { continue }
            seek(&to, 0, STREAM_SEEK_SET);
            assert!(n == 3_000_000 && read(&to, 4_000_000).1 == bytes);
        }
        // Read elsewhere than where it was made: the browser may.
        seek(&ours, 0, STREAM_SEEK_SET);
        unsafe { CoIncrementMTAUsage() }.unwrap();
        let away = windows::core::AgileReference::new(&ours).unwrap();
        std::thread::spawn(move || assert_eq!(read(&away.resolve().unwrap(), 4).1.len(), 4)).join().unwrap();

        let half = stream(vec![1; 100]);
        let _ = read(&half, 50);
        assert_eq!(let_go(), (2, 3_000_000), "one that is still being read stays");
        assert!(read(&ours, 1).0.is_err());
        assert_eq!(read(&half, 100).1, [1; 50]);
        assert_eq!(held(), (1, 100));
        drop(half);
        assert_eq!(held(), (0, 0));
    }
}
