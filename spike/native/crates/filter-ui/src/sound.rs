//! Plays a filter's sounds as loud as the game would (sounds.ts,
//! main/src/woke/sound-volume.ts). The game's own settings are only read.
use crate::parts::label::{NAMED, PACK, sound_name};
use woke_loot::doc::Doc;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Where sounds come from: the app's own, your filter folder, and the game's settings file (`home`, or looked for).
#[derive(Clone)]
pub struct Places { pub public: PathBuf, pub folder: PathBuf, pub home: Option<PathBuf>, pub poe2: bool }

pub fn is_file(id: &str) -> bool { [".mp3", ".wav", ".ogg"].iter().any(|e| id.to_lowercase().ends_with(e)) }
pub fn is_pack(id: &str) -> bool { PACK.iter().any(|p| p.0.eq_ignore_ascii_case(id)) }
fn game_file(id: &str) -> Option<String> {
    if let Some(n) = NAMED.iter().find(|n| n.eq_ignore_ascii_case(id)) { return Some((*n).into()) }
    id.parse::<u8>().ok().filter(|n| (1..=16).contains(n) && !id.starts_with(['0', '+'])).map(|n| n.to_string())
}
pub fn can_play(id: &str) -> bool { is_file(id) || game_file(id).is_some() }
/// Your own sounds, in the filter folder and one folder down ("sounds/ping.mp3").
pub fn own(folder: &Path) -> Vec<String> { woke_loot::files::sounds(folder).into_iter().map(|f| f.0).filter(|n| !is_pack(n)).collect() }
/// A name with one folder at most, never a path out of the filter's.
fn inside(id: &str) -> bool {
    let parts: Vec<&str> = id.split(['/', '\\']).collect();
    is_file(id) && !id.contains(':') && parts.len() <= 2 && parts.iter().all(|p| !p.is_empty() && !p.starts_with('.'))
}
/// Larger ones aren't played here.
const MOST: u64 = 4 * 1024 * 1024;
fn read(p: &Places, id: &str) -> Option<Vec<u8>> {
    if let Some(n) = game_file(id) { return std::fs::read(p.public.join("sounds/game").join(format!("{n}.ogg"))).ok() }
    if !inside(id) { return None }
    let at = id.split(['/', '\\']).fold(p.folder.clone(), |d, x| d.join(x));
    std::fs::metadata(&at).ok().filter(|m| m.len() <= MOST).and_then(|_| std::fs::read(at).ok()).or_else(|| pack(&p.public, id))
}
fn pack(public: &Path, id: &str) -> Option<Vec<u8>> {
    let file = PACK.iter().find(|x| x.0.eq_ignore_ascii_case(id))?.0;
    std::fs::read(public.join("sounds/neversink").join(file)).ok()
}
/// The game plays pack sounds from the filter folder: puts one there.
pub fn install(p: &Places, id: &str) -> std::io::Result<()> {
    // The game's own folder is never made here.
    if p.home.is_none() { std::fs::create_dir_all(&p.folder)? }
    put(&p.public, &p.folder, id)
}
/// The pack sounds a filter plays, beside it. A file of that name stays: it may be yours.
pub fn install_all(public: &Path, folder: &Path, doc: &Doc) -> std::io::Result<()> {
    let ids: std::collections::BTreeSet<&str> = doc.blocks().filter(|b| !b.disabled).flat_map(|b| &b.actions).filter(|a| matches!(a.key.as_str(), "CustomAlertSound" | "CustomAlertSoundOptional")).filter_map(|a| Some(a.args.first()?.as_str())).collect();
    ids.into_iter().try_for_each(|id| put(public, folder, id))
}
fn put(public: &Path, folder: &Path, id: &str) -> std::io::Result<()> {
    let Some(file) = PACK.iter().find(|x| x.0.eq_ignore_ascii_case(id)).map(|x| x.0) else { return Ok(()) };
    // Saves and picks run side by side: one copies, the rest find it there.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let to = folder.join(file);
    if to.exists() { return Ok(()) }
    // Whole or not at all: half a sound would stay, as a file that's there is never written.
    woke_loot::files::put(&to, &pack(public, id).ok_or(std::io::ErrorKind::NotFound)?)
}

/// Master times item filter volume, 0 to 1; 1 for what isn't there.
fn gain_in(ini: &str) -> f32 {
    let mut here = false;
    let mut found = vec![];
    for l in ini.lines().map(|l| l.trim_start_matches('\u{feff}').trim()) {
        if l.starts_with('[') { here = l.eq_ignore_ascii_case("[SOUND]"); continue }
        if let Some((k, v)) = l.split_once('=').filter(|_| here) { found.push((k.trim(), v.trim())) }
    }
    let part = |keys: [&str; 2]| keys.iter().find_map(|k| found.iter().find(|f| f.0 == *k)?.1.parse::<f32>().ok().filter(|n| n.is_finite())).map_or(1., |n| (n / 100.).clamp(0., 1.));
    part(["master_volume2", "master_volume"]) * part(["item_filter_sound_volume2", "item_filter_sound_volume"])
}
/// The text of the game's settings file, from its folder in My Games.
pub fn game_config(home: &Path, poe2: bool) -> Option<String> {
    let files: &[&str] = if poe2 { &["poe2_production_Config.ini", "production_Config.ini"] } else { &["production_Config.ini"] };
    files.iter().find_map(|f| std::fs::read(home.join(f)).ok()).map(|b| String::from_utf8_lossy(&b).into_owned())
}
fn gain(p: &Places) -> f32 {
    let homes = match &p.home {
        Some(h) => vec![h.clone()],
        None if woke_made_up::TEST => vec![],
        None => woke_home::at("").or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from)).into_iter().flat_map(|u| ["Documents", "OneDrive/Documents"].map(|d| u.join(d).join("My Games").join(if p.poe2 { "Path of Exile 2" } else { "Path of Exile" }))).collect(),
    };
    homes.iter().find_map(|h| game_config(h, p.poe2)).map_or(1., |t| gain_in(&t))
}

static LATEST: AtomicU64 = AtomicU64::new(0);
/// Plays it at the filter's volume (0 to 300), on a thread of its own; only
/// the last one asked for is heard. Not for the window's thread. An error is
/// what to tell the player.
pub fn play(p: &Places, id: &str, volume: f64) -> Result<(), String> {
    let mine = LATEST.fetch_add(1, Ordering::SeqCst) + 1;
    let failed = || format!("Couldn't play {}", sound_name(id));
    let bytes = read(p, id).ok_or_else(failed)?;
    let gain = gain(p);
    if LATEST.load(Ordering::SeqCst) != mine { return Ok(()) }
    if gain == 0. { return Err("The game's sound is muted (Options › Sound: Master or Item filter alert)".into()) }
    let loud = ((volume / 300.) as f32 * gain).clamp(0., 1.);
    let (tell, told) = std::sync::mpsc::channel();
    woke_base::spawn("filter sound", move || {
        let start = || -> Option<_> {
            let (out, handle) = rodio::OutputStream::try_default().ok()?;
            let sink = rodio::Sink::try_new(&handle).ok()?;
            sink.set_volume(loud);
            sink.append(rodio::Decoder::new(Cursor::new(bytes)).ok()?);
            Some((out, sink))
        };
        let made = start();
        let _ = tell.send(made.is_some());
        let Some((_out, sink)) = made else { return };
        while !sink.empty() && LATEST.load(Ordering::SeqCst) == mine { std::thread::sleep(Duration::from_millis(30)) }
    });
    if told.recv().unwrap_or(false) { Ok(()) } else { Err(failed()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn volume_of_the_game() {
        assert!((gain_in("[SOUND]\r\nmaster_volume2=9\r\nitem_filter_sound_volume2=36\r\n") - 0.0324).abs() < 1e-6);
        assert_eq!(gain_in("\u{feff}[SOUND]\nmaster_volume=50\nitem_filter_sound_volume=100"), 0.5);
        assert_eq!(gain_in("[SOUND]\nmaster_volume2=x\nitem_filter_sound_volume2=\n[DISPLAY]\nmaster_volume=5"), 1.);
    }
    #[test]
    fn names() {
        assert!(can_play("16") && can_play("shalchemy") && can_play("mine.WAV") && !can_play("17") && !can_play("0"));
    }
    /// Beside the filter, whole, and never over a file of yours; the game's folder isn't made for it.
    #[test]
    fn pack_sounds_go_beside_the_filter() {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let dir = std::env::temp_dir().join(format!("woke-sounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (PACK[0].0, PACK[1].0);
        std::fs::write(dir.join(b), "mine").unwrap();
        let doc = woke_loot::doc::parse(&format!("Show\n\tCustomAlertSound \"{a}\" 200\nShow\n\tCustomAlertSound \"{b}\" 200\nShow\n\tCustomAlertSound \"other.mp3\" 200\n"));
        install_all(&public, &dir, &doc).unwrap();
        assert_eq!(std::fs::read(dir.join(a)).unwrap(), pack(&public, a).unwrap());
        assert_eq!(std::fs::read(dir.join(b)).unwrap(), b"mine");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        let gone = dir.join("gone");
        assert!(install(&Places { public, folder: gone.clone(), home: Some(dir.clone()), poe2: false }, a).is_err() && !gone.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn one_folder_down() {
        for id in ["ping.mp3", "sounds/ping.WAV", "sounds\\ping.ogg"] { assert!(inside(id), "{id}") }
        for id in ["a/b/c.mp3", "../x.mp3", "/x.mp3", "C:x.mp3", ".hid/x.mp3", "x/.y.mp3", "x.txt"] { assert!(!inside(id), "{id}") }
    }
    /// Every sound the app ships can be read here.
    #[test]
    fn shipped_sounds_decode() {
        use rodio::Source;
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let p = Places { folder: public.join("none"), public, home: None, poe2: false };
        for id in (1..=16).map(|n| n.to_string()).chain(NAMED.iter().map(|n| n.to_string())).chain(PACK.iter().map(|x| x.0.to_string())) {
            let d = rodio::Decoder::new(Cursor::new(read(&p, &id).expect(&id))).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert!(d.sample_rate() > 0 && d.take(100).count() > 0, "{id}");
        }
        assert!(read(&p, "../neversink/3uniques.mp3").is_none());
    }
}
