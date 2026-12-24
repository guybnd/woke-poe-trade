//! Whether a program is signed by Microsoft, before it is run.
use super::wide;
use std::path::Path;
use windows::Win32::Foundation::HWND;
use windows::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
use windows::Win32::Security::WinTrust::*;
use windows::core::{PCWSTR, PWSTR};

pub fn by_microsoft(file: &Path) -> bool { signer(file).is_some_and(|n| n == "Microsoft Corporation") }

/// The name on a signature Windows trusts. None: unsigned, changed since, or not trusted.
pub fn signer(file: &Path) -> Option<String> {
    let path = wide(file);
    let mut about = WINTRUST_FILE_INFO { cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: PCWSTR(path.as_ptr()), ..Default::default() };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32, dwUIChoice: WTD_UI_NONE, fdwRevocationChecks: WTD_REVOKE_NONE, dwUnionChoice: WTD_CHOICE_FILE, Anonymous: WINTRUST_DATA_0 { pFile: &mut about },
        dwStateAction: WTD_STATEACTION_VERIFY, pwszURLReference: PWSTR::null(), ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    unsafe {
        let good = WinVerifyTrust(HWND(-1isize as _), &mut action, (&raw mut data).cast()) == 0;
        let name = good.then(|| {
            let p = WTHelperProvDataFromStateData(data.hWVTStateData);
            if p.is_null() { return None }
            let s = WTHelperGetProvSignerFromChain(p, 0, false, 0);
            if s.is_null() || (*s).csCertChain == 0 { return None }
            let cert = (*(*s).pasCertChain).pCert;
            let mut buf = [0u16; 256];
            let n = CertGetNameStringW(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut buf)) as usize;
            (n > 1).then(|| String::from_utf16_lossy(&buf[..n - 1]))
        }).flatten();
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(HWND(-1isize as _), &mut action, (&raw mut data).cast());
        name
    }
}
