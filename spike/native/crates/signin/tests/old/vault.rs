// crates/web/src/vault.rs as it was in c74ca0c4d, which wrote the logins people have. Not to be changed.
// Keeps one secret in a file only this Windows user can read back: Windows
// encrypts it with their own key (DPAPI), as the browser does its cookies.
use std::path::Path;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};
use windows::core::PCWSTR;

/// Mixed in, so another program's call can't open it by accident.
const OURS: &[u8] = b"woke pathofexile.com login";

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr().cast_mut() }
}
fn turn(bytes: &[u8], lock: bool) -> windows::core::Result<Vec<u8>> {
    let (from, ours, mut to) = (blob(bytes), blob(OURS), CRYPT_INTEGER_BLOB::default());
    unsafe {
        if lock {
            CryptProtectData(&from, PCWSTR::null(), Some(&ours), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to)?;
        } else {
            CryptUnprotectData(&from, None, Some(&ours), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut to)?;
        }
        let made = std::slice::from_raw_parts_mut(to.pbData, to.cbData as usize);
        let out = made.to_vec();
        made.fill(0);
        LocalFree(Some(HLOCAL(to.pbData.cast())));
        Ok(out)
    }
}

pub fn save(file: &Path, secret: &str) -> std::io::Result<()> {
    let locked = turn(secret.as_bytes(), true).map_err(std::io::Error::other)?;
    if let Some(dir) = file.parent() { std::fs::create_dir_all(dir)? }
    let half = file.with_extension("new");
    std::fs::write(&half, locked)?;
    std::fs::rename(half, file)
}
/// None: nothing kept, or another user's.
pub fn load(file: &Path) -> Option<String> {
    String::from_utf8(turn(&std::fs::read(file).ok()?, false).ok()?).ok()
}
pub fn forget(file: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(file) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e), _ => Ok(()) }
}
