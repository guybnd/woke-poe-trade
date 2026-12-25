#![cfg_attr(windows, windows_subsystem = "windows")]
//! Stands in for today's app on the test build's made-up PC (packaging/move.json): its program
//! and its setup in one, so that this app can take its place where a player's own must not be
//! touched. Only ever the locked test build.
//!
//! As its setup (`/S` or `--install`) it does what electron-builder's does: ends every program below
//! the app's folder, asked of PowerShell with the same words, and writes the same entries by other names.
//! As the app it does what `today-do.txt` says, on the made-up PC: `check`, `ask`, `by-itself`, `restart-now`, `quit`.
//! What it did is in `today-said.txt` there. What today's real app does is tried in Wine
//! (README, "Moving today's players over").
#[cfg(not(windows))]
fn main() { eprintln!("Only on Windows") }
#[cfg(windows)]
fn main() { it::main() }

#[cfg(windows)]
mod it {
    use sha2::Digest;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::Duration;
    use windows::Win32::System::Registry::*;
    use windows::core::HSTRING;
    use woke_install::identity::Identity;
    use woke_install::{Version, fetch, win};

    const WHO: &str = include_str!("../../../packaging/move.json");
    const OWN: &str = "1.330.47";

    fn pc() -> &'static woke_made_up::Pc { woke_made_up::pc().expect("a test build") }
    fn say(line: &str) { let _ = std::fs::File::options().create(true).append(true).open(pc().root.join("today-said.txt")).and_then(|mut f| f.write_all(format!("{line}\n").as_bytes())); }

    pub fn main() {
        if !woke_made_up::TEST { eprintln!("This isn't the locked test build."); std::process::exit(78) }
        std::hint::black_box(woke_made_up::MARK);
        let args: Vec<String> = std::env::args().skip(1).collect();
        let has = |a: &str| args.iter().any(|x| x == a);
        // `begin` takes no word with a slash, which may be a path: as setup it reads no path, and the PC is there.
        if has("/S") { woke_made_up::no_links(); if !pc().root.is_dir() { std::process::exit(78) } } else { woke_made_up::begin() }
        let who = Identity::read(WHO.as_bytes()).expect("the made-up app");
        if has("/S") || has("--install") {
            let done = install(&who, has("--first"));
            say(&format!("setup {done:?}"));
            if let Err(e) = done { eprintln!("{e}"); std::process::exit(1) }
            if has("--install") { let _ = Command::new(pc().program.join(who.starter())).current_dir(&pc().program).spawn(); }
            return
        }
        app(&who)
    }

    // ---------- Its setup ----------

    fn shell(words: &str) -> Option<i32> {
        use std::os::windows::process::CommandExt;
        let exe = PathBuf::from(std::env::var_os("SystemRoot")?).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        // No window, as setup runs it.
        Command::new(exe).env_remove("PSModulePath").args(["-NoProfile", "-NonInteractive", "-C", words]).creation_flags(0x0800_0000).status().ok()?.code()
    }
    fn set(key: &str, name: &str, value: &str) -> Result<(), String> {
        let v: Vec<u16> = value.encode_utf16().chain([0]).collect();
        // SAFETY: the text outlives the call.
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, Some(v.as_ptr().cast()), (v.len() * 2) as u32).ok() }.map_err(|e| e.message())
    }
    /// Word for word what electron-builder 26's setup asks (allowOnlyOneInstallerInstance.nsh): any program
    /// whose path begins with the folder's, also one in `<folder>-left`.
    fn below() -> String { format!("Get-CimInstance -ClassName Win32_Process | ? {{$_.Path -and $_.Path.StartsWith('{}', 'CurrentCultureIgnoreCase')}}", pc().program.display()) }
    /// 0: one is there, by its words. 1: none, or the question itself failed. None: nobody could be asked,
    /// as in Wine, whose PowerShell does nothing and says 0.
    fn find() -> Option<i32> { if shell("exit 3") == Some(3) { shell(&format!("if (({}).Count -gt 0) {{ exit 0 }} else {{ exit 1 }}", below())) } else { None } }
    /// The same, counted, so that a question that failed isn't "none": then it is 99.
    fn count() -> Option<i32> { if shell("exit 3") == Some(3) { shell(&format!("$ErrorActionPreference='Stop'; try {{ exit @({}).Count }} catch {{ exit 99 }}", below())) } else { None } }
    fn install(who: &Identity, first: bool) -> Result<(), String> {
        let over = who.over.as_ref().unwrap();
        let dir = &pc().program;
        let mut found = find();
        say(&format!("setup: programs in its folder {found:?}, counted {:?}, I am {}", count(), std::env::current_exe().map_err(|e| e.to_string())?.display()));
        for force in ["", " -Force"] {
            if found != Some(0) { break }
            shell(&format!("{} | % {{ Stop-Process -Id $_.ProcessId{force} }}", below()));
            std::thread::sleep(Duration::from_millis(1000));
            found = find();
        }
        if found == Some(0) { return Err("a program in its folder doesn't close".into()) }

        let e = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
        let own = std::env::current_exe().map_err(|e| e.to_string())?;
        for d in ["resources", "locales"] { let d = dir.join(d); std::fs::create_dir_all(&d).map_err(|x| e(&d, x))? }
        for name in [who.starter(), format!("Uninstall {}.exe", who.name)] { let to = dir.join(name); std::fs::copy(&own, &to).map_err(|x| e(&to, x))?; }
        for (name, bytes) in [("resources/app.asar", vec![7u8; 900_000]), ("ffmpeg.dll", vec![3; 300_000]), ("vulkan-1.dll", vec![5; 200_000]), ("locales/en-US.pak", vec![9; 50_000]), ("LICENSE.electron.txt", b"made up".to_vec())] {
            let to = name.split('/').fold(dir.clone(), |d, n| d.join(n));
            std::fs::write(&to, bytes).map_err(|x| e(&to, x))?;
        }
        std::fs::create_dir_all(&pc().updater).map_err(|x| e(&pc().updater, x))?;
        let kept = pc().updater.join("installer.exe");
        std::fs::copy(&own, &kept).map_err(|x| e(&kept, x))?;

        let list = format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}", over.entry);
        let (out, exe) = (dir.join(format!("Uninstall {}.exe", who.name)), dir.join(who.starter()));
        for (n, t) in [
            ("DisplayName", format!("{} {OWN}", who.name)), ("DisplayVersion", OWN.to_string()), ("DisplayIcon", format!("{},0", exe.display())), ("Publisher", "made up".into()), ("Comments", "The made-up app of the test".into()),
            ("UninstallString", format!("\"{}\" /currentuser", out.display())), ("QuietUninstallString", format!("\"{}\" /currentuser /S", out.display())),
        ] { set(&list, n, &t)? }
        let places = format!(r"Software\{}", over.entry);
        for (n, t) in [("InstallLocation", dir.display().to_string()), ("KeepShortcuts", "true".into()), ("ShortcutName", who.name.clone())] { set(&places, n, &t)? }
        win::place::shortcuts(who, dir, true)?;
        if first { win::place::start_with_windows(who, dir, true)? }
        Ok(())
    }

    // ---------- The app ----------

    fn line<'a>(text: &'a str, key: &str) -> &'a str { text.lines().find_map(|l| l.strip_prefix(key)).unwrap_or("").trim() }
    /// As today's updater goes about it. Its name when it is there and whole.
    fn check(who: &Identity) -> Result<PathBuf, String> {
        let over = who.over.as_ref().unwrap();
        let web = fetch::web()?;
        let text = fetch::read(&*web, &over.feed, 1 << 20)?;
        let text = String::from_utf8_lossy(&text).into_owned();
        let v = Version::read(line(&text, "version:")).ok_or("no version")?;
        if v <= Version::read(OWN).unwrap() { return Err("nothing newer".into()) }
        let skip = std::fs::read(pc().roaming.join(&over.data).join("apt-data/woke-rollback.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|j| Version::read(j["skip"].as_str()?));
        if skip.is_some_and(|s| v <= s) { return Err(format!("{v} is skipped")) }
        if line(&text, "stagingPercentage:") == "0" { return Err(format!("{v} isn't given out")) }
        let name = line(&text, "path:");
        let bytes = fetch::read(&*web, &format!("{}/{name}", over.feed.trim_end_matches("/latest.yml")), 1 << 30)?;
        if woke_base::text::base64(&sha2::Sha512::digest(&bytes)) != line(&text, "sha512:") { return Err("damaged".into()) }
        let dir = pc().updater.join("pending");
        let to = dir.join(name);
        std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&to, bytes)).map_err(|e| e.to_string())?;
        Ok(to)
    }
    fn app(who: &Identity) {
        let file = pc().root.join("today-do.txt");
        say(&format!("up {}", std::process::id()));
        let mut setup = None;
        loop {
            std::thread::sleep(Duration::from_millis(200));
            let Ok(what) = std::fs::read_to_string(&file) else { continue };
            if std::fs::remove_file(&file).is_err() { continue }
            let go = |s: &Option<PathBuf>, args: &[&str]| { let r = s.as_ref().map(|s| Command::new(s).args(args).spawn().map(|_| ())); say(&format!("gone: {r:?}")); std::process::exit(0) };
            match what.trim() {
                "check" => { let got = check(who); say(&format!("checked: {got:?}")); setup = got.ok() }
                // It runs in that folder itself, so one is there.
                "ask" => say(&format!("asked: {:?}, counted {:?}", find(), count())),
                "by-itself" => go(&setup, &["--updated", "/S", "--force-run"]),
                "restart-now" => go(&setup, &["--updated", "--force-run"]),
                "quit" => { say("quit"); return }
                _ => {}
            }
        }
    }
}
