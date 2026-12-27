//! `woke-pack <app folder> <version> <out folder> [--before <version>] [--exe <name>]`:
//! the release's `native.json` and `woke-<version>.pack`.
use woke_install::{Version, pack};
fn main() {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let opt = |n: &str| all.iter().position(|a| a == n).and_then(|i| all.get(i + 1)).cloned();
    let go = || -> Result<(), String> {
        let [from, version, out, ..] = &all[..] else { return Err("woke-pack <app folder> <version> <out folder> [--before <version>] [--exe <name>]".into()) };
        let read = |v: &str| Version::read(v).ok_or(format!("Not a version: {v}"));
        let before = opt("--before").map(|b| read(&b)).transpose()?;
        let m = pack::make(from.as_ref(), read(version)?, before, &opt("--exe").unwrap_or("woke-app.exe".into()), out.as_ref())?;
        println!("{}: {} files, {:.1} MB, {:.1} MB packed", m.version, m.files.len(), m.bytes() as f64 / 1e6, m.pack.size as f64 / 1e6);
        Ok(())
    };
    if let Err(e) = go() { eprintln!("{e}"); std::process::exit(1) }
}
