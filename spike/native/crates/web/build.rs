//! Microsoft's loader is a static library for MSVC only. Any other Windows
//! toolchain gets its WebView2Loader.dll into the program itself (loader.rs),
//! so nothing has to be copied beside it by hand.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") != "windows" || var("CARGO_CFG_TARGET_ENV") == "msvc" { return }
    let arch = match var("CARGO_CFG_TARGET_ARCH").as_str() { "aarch64" => "arm64", "x86" => "x86", _ => "x64" };
    let dll = found(arch).expect("webview2-com-sys isn't in cargo's own folder, so its WebView2Loader.dll can't be found");
    // Where it lies, not a copy in OUT_DIR: that path differs in each worktree, and all that uses this crate
    // would be built again in a new one (tools/warm.mjs).
    println!("cargo:rerun-if-changed={}", dll.display());
    println!("cargo:rustc-env=WEBVIEW2_LOADER={}", dll.display());
}

/// As the webview2-com-sys crate brings it, of the version in Cargo.lock.
fn found(arch: &str) -> Option<PathBuf> {
    // From this crate's folder, as cargo runs it: a full path would name the worktree it was first built in.
    let lock = "../../Cargo.lock";
    println!("cargo:rerun-if-changed={lock}");
    let lock = std::fs::read_to_string(lock).ok()?.replace('\r', "");
    let version = lock.split("name = \"webview2-com-sys\"\nversion = \"").nth(1)?.split('"').next()?.to_string();
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?).join(".cargo")))?;
    std::fs::read_dir(home.join("registry").join("src")).ok()?.flatten()
        .map(|d| d.path().join(format!("webview2-com-sys-{version}")).join(arch).join("WebView2Loader.dll")).find(|f| f.is_file())
}
