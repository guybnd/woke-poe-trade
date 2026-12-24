//! Every Client.txt on this PC: the running game's, the installer's note in the
//! registry, Steam's libraries and the usual folders on each drive. Ported from
//! main/src/woke/game-log-finder.ts and GameLogWatcher.ts, asking Windows
//! itself where today's app starts PowerShell and reg.exe.
use crate::game::{Game, game_of_path, is_other_games_path};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::{Duration, Instant, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Running,
    Standalone,
    Steam,
    Folder,
}

#[derive(Clone, Debug)]
pub struct Found {
    pub path: String,
    pub source: Source,
    /// Last write, ms since 1970: the newest one is the copy in use.
    pub modified: f64,
    pub size: u64,
}

impl Found {
    pub fn json(&self) -> Value {
        let source = match self.source {
            Source::Running => "running",
            Source::Standalone => "standalone",
            Source::Steam => "steam",
            Source::Folder => "folder",
        };
        let modified = if self.modified.fract() == 0. { json!(self.modified as i64) } else { json!(self.modified) };
        json!({ "path": self.path, "source": source, "modified": modified, "size": self.size })
    }
}

/// Node's `path.win32.normalize`, for whole paths.
pub fn normalize(p: &str) -> String {
    let p = p.replace('/', "\\");
    let b = p.as_bytes();
    // A drive, or a network share.
    let (root, rest) = if b.len() > 1 && b[1] == b':' && b[0].is_ascii_alphabetic() {
        let slash = b.get(2) == Some(&b'\\');
        (if slash { format!("{}\\", &p[..2]) } else { p[..2].to_string() }, &p[2..])
    } else if let Some(share) = p.strip_prefix("\\\\").filter(|s| !s.is_empty() && !s.starts_with('\\')) {
        let mut parts = share.splitn(2, '\\');
        let host = parts.next().unwrap_or("");
        let after = parts.next().unwrap_or("").trim_start_matches('\\');
        match after.split_once('\\') {
            _ if after.is_empty() => ("\\".to_string(), &p[..]),
            Some((name, _)) => (format!("\\\\{host}\\{name}\\"), &after[name.len()..]),
            None => (format!("\\\\{host}\\{after}\\"), ""),
        }
    } else if p.starts_with('\\') {
        ("\\".to_string(), &p[..])
    } else {
        (String::new(), &p[..])
    };
    let absolute = root.ends_with('\\');
    let mut parts: Vec<&str> = vec![];
    for part in rest.split('\\') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|l| *l != "..") => {
                parts.pop();
            }
            ".." if absolute => {}
            _ => parts.push(part),
        }
    }
    let mut out = parts.join("\\");
    if !out.is_empty() && rest.ends_with('\\') {
        out.push('\\');
    }
    if out.is_empty() && !absolute {
        out.push('.');
    }
    root + &out
}

fn client_txt(folder: &str) -> String {
    let path = format!("{folder}\\logs\\Client.txt");
    if cfg!(windows) { normalize(&path) } else { path.replace('\\', "/") }
}

/// From one of the game's exe paths.
fn log_of_exe(exe: &str) -> Option<String> {
    Some(client_txt(exe.rsplit_once(['\\', '/'])?.0))
}

/// Paths of the running PathOfExile* programs, by name as PowerShell lists them.
#[cfg(windows)]
fn running_exes() -> Vec<String> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    use windows_sys::Win32::System::Threading::*;
    let mut found: Vec<(String, u32, String)> = vec![];
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if all == INVALID_HANDLE_VALUE {
            return vec![];
        }
        let mut one: PROCESSENTRY32W = std::mem::zeroed();
        one.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(all, &mut one);
        while more != 0 {
            let len = one.szExeFile.iter().position(|&c| c == 0).unwrap_or(one.szExeFile.len());
            let name = String::from_utf16_lossy(&one.szExeFile[..len]).to_lowercase();
            if name.starts_with("pathofexile") {
                let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, one.th32ProcessID);
                if !p.is_null() {
                    let mut buf = [0u16; 4096];
                    let mut n = buf.len() as u32;
                    if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut n) != 0 {
                        found.push((name, one.th32ProcessID, String::from_utf16_lossy(&buf[..n as usize])));
                    }
                    CloseHandle(p);
                }
            }
            more = Process32NextW(all, &mut one);
        }
        CloseHandle(all);
    }
    found.sort();
    found.into_iter().map(|(_, _, path)| path).collect()
}

#[cfg(not(windows))]
fn running_exes() -> Vec<String> {
    vec![]
}

/// The game can be installed anywhere, so ask the running one where it is.
pub fn running_game_log(game: Game) -> Option<String> {
    if woke_made_up::TEST { return None }
    // Both games' exes are PathOfExile*: this game's first, else one in a
    // folder of the player's own naming.
    // A test has its log named in its settings: never a real game's.
    if woke_home::is_test() { return None }
    let exes: Vec<String> = running_exes().into_iter().filter(|p| !is_other_games_path(p, game)).collect();
    log_of_exe(exes.iter().find(|p| game_of_path(p) == Some(game)).or(exes.first())?)
}

/// A text under HKEY_CURRENT_USER.
#[cfg(windows)]
fn registry(key: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::*;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let mut buf = [0u16; 4096];
    let mut bytes = size_of_val(&buf) as u32;
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(value).as_ptr(), flags, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut bytes) };
    let text = String::from_utf16_lossy(&buf[..(bytes as usize / 2).min(buf.len())]);
    let text = text.trim_end_matches('\0').trim();
    (r == 0 && !text.is_empty()).then(|| text.to_string())
}

#[cfg(windows)]
fn steam_libraries() -> Vec<String> {
    let mut libs: Vec<String> = vec![];
    let mut add = |p: String| if !libs.contains(&p) { libs.push(p) };
    let steam = registry("Software\\Valve\\Steam", "SteamPath");
    for root in steam.into_iter().chain(["C:\\Program Files (x86)\\Steam".to_string()]) {
        let root = normalize(&root);
        if let Ok(vdf) = std::fs::read(format!("{root}\\steamapps\\libraryfolders.vdf")) {
            add(root);
            for p in library_paths(&String::from_utf8_lossy(&vdf)) {
                add(p);
            }
        } else {
            add(root);
        }
    }
    libs
}

/// The libraries named in Steam's libraryfolders.vdf: `"path"  "D:\\Games"`.
#[cfg_attr(not(windows), allow(dead_code))]
fn library_paths(vdf: &str) -> Vec<String> {
    vdf.split("\"path\"").skip(1).filter_map(|rest| {
        let value = rest.trim_start().strip_prefix('"').filter(|_| rest.starts_with(char::is_whitespace))?;
        let value = &value[..value.find('"')?];
        (!value.is_empty()).then(|| normalize(&value.replace("\\\\", "\\")))
    }).collect()
}

/// Under each drive.
#[cfg(windows)]
fn drive_folders(folder: &str) -> [String; 10] {
    [
        format!("Program Files (x86)\\Grinding Gear Games\\{folder}"),
        format!("Program Files\\Grinding Gear Games\\{folder}"),
        format!("Grinding Gear Games\\{folder}"),
        format!("Games\\{folder}"),
        format!("Games\\Grinding Gear Games\\{folder}"),
        folder.to_string(),
        format!("SteamLibrary\\steamapps\\common\\{folder}"),
        format!("Steam\\steamapps\\common\\{folder}"),
        format!("Games\\SteamLibrary\\steamapps\\common\\{folder}"),
        format!("Program Files (x86)\\Steam\\steamapps\\common\\{folder}"),
    ]
}

/// Where the installers put the game.
fn possible_paths(game: Game) -> Vec<String> {
    let folder = game.folder();
    if cfg!(windows) {
        return vec![
            client_txt(&format!("C:\\Program Files (x86)\\Grinding Gear Games\\{folder}")),
            client_txt(&format!("C:\\Program Files (x86)\\Steam\\steamapps\\common\\{folder}")),
        ];
    }
    let home = std::env::var("HOME").unwrap_or_default();
    vec![
        format!("{home}/.wine/drive_c/Program Files (x86)/Grinding Gear Games/{folder}/logs/Client.txt"),
        format!("{home}/.local/share/Steam/steamapps/common/{folder}/logs/Client.txt"),
    ]
}

/// Every place a log is looked for, there or not.
pub fn looks_at(game: Game) -> Vec<String> { candidates(false, game, game).into_iter().map(|c| c.0).collect() }

fn candidates(quick: bool, game: Game, active: Game) -> Vec<(String, Source)> {
    if let Some(pc) = woke_made_up::pc() { return vec![(client_txt(&pc.programs.join(game.folder()).to_string_lossy()), Source::Folder)] }
    if let Some(home) = woke_home::at("") { return vec![(home.join(game.folder()).join("logs").join("Client.txt").to_string_lossy().into_owned(), Source::Folder)] }
    let mut out = vec![];
    // The running game is only asked for this start's game.
    if !quick && game == active {
        out.extend(running_game_log(game).map(|p| (p, Source::Running)));
    }
    #[cfg(windows)]
    {
        let folder = game.folder();
        out.extend(registry(&format!("Software\\GrindingGearGames\\{folder}"), "InstallLocation").map(|p| (client_txt(&p), Source::Standalone)));
        for lib in steam_libraries() {
            out.push((client_txt(&format!("{lib}\\steamapps\\common\\{folder}")), Source::Steam));
        }
        if !quick {
            for drive in 'C'..='Z' {
                for f in drive_folders(folder) {
                    let source = if f.to_lowercase().contains("steam") { Source::Steam } else { Source::Folder };
                    out.push((client_txt(&format!("{drive}:\\{f}")), source));
                }
            }
            return out;
        }
    }
    out.extend(possible_paths(game).into_iter().map(|p| (p, Source::Folder)));
    out
}

/// Size and time of each that is a file. A drive that doesn't answer within
/// three seconds is left out; each has its own thread, so it holds up no other.
fn look(paths: Vec<String>) -> Vec<Option<(f64, u64)>> {
    let mut out = vec![None; paths.len()];
    let mut drives: HashMap<String, Vec<(usize, String)>> = HashMap::new();
    for (i, p) in paths.into_iter().enumerate() {
        let drive = if cfg!(windows) { p.chars().take(if p.starts_with('\\') { 24 } else { 1 }).collect::<String>().to_lowercase() } else { String::new() };
        drives.entry(drive).or_default().push((i, p));
    }
    let (tell, told) = mpsc::channel();
    for (_, paths) in drives {
        let tell = tell.clone();
        std::thread::spawn(move || {
            for (i, p) in paths {
                let Some(m) = std::fs::metadata(p).ok().filter(|m| m.is_file()) else { continue };
                let at = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).unwrap_or_default();
                let ms = at.as_secs() as f64 * 1000. + f64::from(at.subsec_nanos()) / 1e6;
                if tell.send((i, (ms, m.len()))).is_err() {
                    return;
                }
            }
        });
    }
    drop(tell);
    let end = Instant::now() + Duration::from_secs(3);
    while let Ok((i, m)) = told.recv_timeout(end.saturating_duration_since(Instant::now())) {
        out[i] = Some(m);
    }
    out
}

/// quick: only where the PC says the game is, with no look at what is running
/// and no sweep of every drive. The running game's comes first, then the newest.
pub fn find_logs(quick: bool, game: Game, active: Game) -> Vec<Found> {
    let list = candidates(quick, game, active);
    let stats = look(list.iter().map(|c| c.0.clone()).collect());
    let mut seen: Vec<(String, Found)> = vec![];
    for ((path, source), stat) in list.into_iter().zip(stats) {
        let Some((modified, size)) = stat else { continue };
        let key = path.to_lowercase();
        let found = Found { path, source, modified, size };
        // The most telling label stays: running, then standalone or steam, then folder.
        match seen.iter_mut().find(|(k, _)| *k == key) {
            Some((_, prev)) if prev.source == Source::Folder => *prev = found,
            Some(_) => {}
            None => seen.push((key, found)),
        }
    }
    let mut out: Vec<Found> = seen.into_iter().map(|(_, f)| f).collect();
    out.sort_by(|a, b| (b.source == Source::Running).cmp(&(a.source == Source::Running)).then(b.modified.total_cmp(&a.modified)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What Node's path.win32.normalize says of each.
    #[test]
    fn paths_as_node_writes_them() {
        for (p, want) in [
            ("c:/program files (x86)/steam", "c:\\program files (x86)\\steam"),
            ("D:\\Games\\\\Steam\\.\\x\\..\\y\\", "D:\\Games\\Steam\\y\\"),
            ("\\\\nas\\games\\PoE", "\\\\nas\\games\\PoE"),
            ("//nas/games", "\\\\nas\\games\\"),
            ("C:\\..\\a", "C:\\a"),
            ("a/../..", ".."),
            ("C:", "C:."),
            ("C:\\", "C:\\"),
            ("", "."),
        ] {
            assert_eq!(normalize(p), want, "{p}");
        }
    }

    #[test]
    fn steam_names_its_libraries() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}\n";
        assert_eq!(library_paths(vdf), ["C:\\Program Files (x86)\\Steam", "D:\\SteamLibrary"]);
    }
}
