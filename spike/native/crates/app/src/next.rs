//! A newer version that waits, for a copy that is swapped as a whole folder:
//! `native-build`, with `native-build-next` and `woke-native.cmd` beside it. That
//! puts the one in the place of the other while no app runs, and starts it.
//! An installed copy has the updater for this (updates.rs).
use std::path::{Path, PathBuf};
use std::process::Command;

/// What swaps and starts it, when one waits whole: `READY` is written last.
fn swapper(exe: &Path) -> Option<PathBuf> {
    // native-build/spike/native/target/release/woke-app.exe
    let build = exe.ancestors().nth(5).filter(|d| d.file_name().is_some_and(|n| n == "native-build"))?;
    let beside = build.parent()?;
    Some(beside.join("woke-native.cmd")).filter(|f| f.is_file() && beside.join("native-build-next/READY").is_file())
}
fn waiting() -> Option<PathBuf> { swapper(&std::env::current_exe().ok()?) }
/// Looked up each time the icon's menu opens, so waiting for one costs nothing.
pub fn waits() -> bool { waiting().is_some() }

/// In place of the plain start after the app's end. Another program waits for that: a folder can't
/// be moved while a program in it runs, and the app is more than one process. False: none waits.
pub fn start() -> bool {
    let Some(file) = waiting() else { return false };
    let Some(windows) = std::env::var_os("SystemRoot").map(PathBuf::from) else { return false };
    let mut c = Command::new(windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    c.args(["-NoProfile", "-NonInteractive", "-Command", "Get-Process woke-app -ErrorAction SilentlyContinue | Wait-Process -Timeout 30 -ErrorAction SilentlyContinue; & $env:NEXT_START"]);
    c.env("NEXT_START", &file);
    // Not the app's own folder either: one that is somebody's current folder can't be moved.
    if let Some(beside) = file.parent() { c.current_dir(beside); }
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // no console window
    c.spawn().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_one_beside_its_own_folder() {
        let dir = std::env::temp_dir().join(format!("woke-next-{}", std::process::id()));
        let (exe, next) = (dir.join("native-build/spike/native/target/release/woke-app.exe"), dir.join("native-build-next"));
        std::fs::create_dir_all(&next).unwrap();
        std::fs::write(dir.join("woke-native.cmd"), "").unwrap();
        assert_eq!(swapper(&exe), None);
        std::fs::write(next.join("READY"), "").unwrap();
        assert_eq!(swapper(&exe), Some(dir.join("woke-native.cmd")));
        assert_eq!(swapper(&dir.join("wt/spike/native/target/release/woke-app.exe")), None);
        std::fs::remove_file(dir.join("woke-native.cmd")).unwrap();
        assert_eq!(swapper(&exe), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
