//! The starter's icon, name and manifest. Without a resource compiler it is
//! built without them, which only a test may be.
use std::path::Path;
use std::process::Command;
fn main() {
    for f in ["starter.rc", "starter.manifest", "../../../../main/build/icons/icon.ico"] { println!("cargo:rerun-if-changed={f}") }
    println!("cargo:rerun-if-env-changed=RC");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return }
    let (out, here) = (std::env::var("OUT_DIR").unwrap(), std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let icons = Path::new(&here).join("../../../../main/build/icons");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let to = Path::new(&out).join(if msvc { "starter.res" } else { "starter.o" });
    let tools: Vec<String> = std::env::var("RC").map(|r| vec![r]).unwrap_or_else(|_| (if msvc { &["rc.exe", "llvm-rc"][..] } else { &["x86_64-w64-mingw32-windres", "windres", "llvm-windres"][..] }).iter().map(|s| s.to_string()).collect());
    for t in tools {
        let mut c = Command::new(&t);
        c.current_dir(&here);
        if msvc { c.arg("/nologo").arg("/i").arg(&icons).arg("/fo").arg(&to).arg("starter.rc") } else { c.arg("-I").arg(&icons).arg("-O").arg("coff").arg("starter.rc").arg(&to) };
        if c.status().is_ok_and(|s| s.success()) { println!("cargo:rustc-link-arg-bin=woke-start={}", to.display()); return }
    }
    println!("cargo:warning=no resource compiler: the starter has no icon and no manifest");
}
