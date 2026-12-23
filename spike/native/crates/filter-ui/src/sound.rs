//! Plays a filter's sounds as loud as the game would (sounds.ts,
//! main/src/woke/sound-volume.ts). The game's own settings are only read.
use crate::parts::label::{NAMED, PACK, sound_name};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Where sounds come from: the app's own, your filter folder, and the game's settings file.
#[derive(Clone)]
pub struct Places { pub public: PathBuf, pub folder: PathBuf, pub poe2: bool }

pub fn is_file(id: &str) -> bool { [".mp3", ".wav", ".ogg"].iter().any(|e| id.to_lowercase().ends_with(e)) }
pub fn is_pack(id: &str) -> bool { PACK.iter().any(|p| p.0.eq_ignore_ascii_case(id)) }
fn game_file(id: &str) -> Option<String> {
    if let Some(n) = NAMED.iter().find(|n| n.eq_ignore_ascii_case(id)) { return Some((*n).into()) }
    id.parse::<u8>().ok().filter(|n| (1..=16).contains(n) && !id.starts_with(['0', '+'])).map(|n| n.to_string())
}
pub fn can_play(id: &str) -> bool { is_file(id) || game_file(id).is_some() }
/// Your own sounds in the filter folder.
pub fn own(folder: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|f| f.file_name().into_string().ok()).filter(|n| is_file(n) && !is_pack(n)).collect();
    out.sort_by_key(|n| n.to_lowercase());
    out
}
fn read(p: &Places, id: &str) -> Option<Vec<u8>> {
    if let Some(n) = game_file(id) { return std::fs::read(p.public.join("sounds/game").join(format!("{n}.ogg"))).ok() }
    // A name, never a path out of the folder.
    if !is_file(id) || id.contains(['/', '\\', ':']) { return None }
    std::fs::read(p.folder.join(id)).ok().or_else(|| pack(p, id))
}
fn pack(p: &Places, id: &str) -> Option<Vec<u8>> {
    let file = PACK.iter().find(|x| x.0.eq_ignore_ascii_case(id))?.0;
    std::fs::read(p.public.join("sounds/neversink").join(file)).ok()
}
/// The game plays pack sounds from the filter folder: puts one there.
pub fn install(p: &Places, id: &str) -> std::io::Result<()> {
    let Some(file) = PACK.iter().find(|x| x.0.eq_ignore_ascii_case(id)).map(|x| x.0) else { return Ok(()) };
    let to = p.folder.join(file);
    if to.exists() { return Ok(()) }
    std::fs::create_dir_all(&p.folder)?;
    std::fs::write(to, pack(p, id).ok_or(std::io::ErrorKind::NotFound)?)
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
fn gain(poe2: bool) -> f32 {
    let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) else { return 1. };
    let (folder, files): (&str, &[&str]) = if poe2 { ("Path of Exile 2", &["poe2_production_Config.ini", "production_Config.ini"]) } else { ("Path of Exile", &["production_Config.ini"]) };
    let docs = [home.join("Documents"), home.join("OneDrive/Documents")];
    docs.iter().flat_map(|d| files.iter().map(move |f| d.join("My Games").join(folder).join(f))).find_map(|f| std::fs::read(f).ok()).map_or(1., |b| gain_in(&String::from_utf8_lossy(&b)))
}

static LATEST: AtomicU64 = AtomicU64::new(0);
/// Plays it at the filter's volume (0 to 300), on a thread of its own; only
/// the last one asked for is heard. Not for the window's thread. An error is
/// what to tell the player.
pub fn play(p: &Places, id: &str, volume: f64) -> Result<(), String> {
    let mine = LATEST.fetch_add(1, Ordering::SeqCst) + 1;
    let failed = || format!("Couldn't play {}", sound_name(id));
    let bytes = read(p, id).ok_or_else(failed)?;
    let gain = gain(p.poe2);
    if LATEST.load(Ordering::SeqCst) != mine { return Ok(()) }
    if gain == 0. { return Err("The game's sound is muted (Options › Sound: Master or Item filter alert)".into()) }
    let loud = ((volume / 300.) as f32 * gain).clamp(0., 1.);
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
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
    /// Every sound the app ships can be read here.
    #[test]
    fn shipped_sounds_decode() {
        use rodio::Source;
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let p = Places { folder: public.join("none"), public, poe2: false };
        for id in (1..=16).map(|n| n.to_string()).chain(NAMED.iter().map(|n| n.to_string())).chain(PACK.iter().map(|x| x.0.to_string())) {
            let d = rodio::Decoder::new(Cursor::new(read(&p, &id).expect(&id))).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert!(d.sample_rate() > 0 && d.take(100).count() > 0, "{id}");
        }
        assert!(read(&p, "../neversink/3uniques.mp3").is_none());
    }
}
