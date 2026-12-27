//! Tesseract and Leptonica, compiled in: only the reading of a line, with no
//! image formats, old engine, viewer or training. See vendor/README.md.
use std::path::{Path, PathBuf};

fn sources(dir: &Path, end: &str, out: &mut Vec<PathBuf>) {
    let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    all.sort();
    for p in all {
        if p.is_dir() { sources(&p, end, out) } else if p.extension().is_some_and(|e| e == end) { out.push(p) }
    }
}

fn main() {
    // For a type check of another system's build without its C++ compiler.
    println!("cargo:rerun-if-env-changed=WOKE_NO_READER");
    if std::env::var_os("WOKE_NO_READER").is_some() { return }
    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=build.rs");
    let vendor = Path::new("vendor");
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let x86 = env("CARGO_CFG_TARGET_ARCH") == "x86_64";
    let windows = env("CARGO_CFG_TARGET_OS") == "windows";
    let msvc = env("CARGO_CFG_TARGET_ENV") == "msvc";

    let base = |cpp: bool| {
        let mut b = cc::Build::new();
        b.cpp(cpp).warnings(false).opt_level(2).include(vendor.join("leptonica/src")).define("NO_CONSOLE_IO", None);
        if cpp { b.std("c++17") }  else { &mut b };
        if windows { for d in ["_CRT_SECURE_NO_WARNINGS", "_CRT_NONSTDC_NO_DEPRECATE", "WIN32_LEAN_AND_MEAN", "NOMINMAX"] { b.define(d, None); } }
        // Calls and data of their own section, so the linker drops the unused.
        b.flag_if_supported("-ffunction-sections").flag_if_supported("-fdata-sections");
        b
    };

    let mut tess = base(true);
    for d in ["src/api", "src/arch", "src/ccmain", "src/ccstruct", "src/ccutil", "src/classify", "src/cutil", "src/dict", "src/lstm", "src/textord", "src/viewer", "src/wordrec", "include"] { tess.include(vendor.join("tesseract").join(d)); }
    for d in ["DISABLED_LEGACY_ENGINE", "GRAPHICS_DISABLED", "FAST_FLOAT"] { tess.define(d, None); }
    if x86 { for d in ["HAVE_AVX", "HAVE_AVX2", "HAVE_FMA", "HAVE_SSE4_1"] { tess.define(d, None); } }
    // Newer compilers no longer bring these in by themselves.
    if msvc { tess.flag("/D_USE_MATH_DEFINES").flag("/EHsc").flag("/FIcstdint").flag("/FIcstdlib"); } else { tess.flag("-includecstdint").flag("-includecstdlib"); }
    // Which of these runs is chosen by what the processor has.
    let special: [(&str, &[&str], &[&str]); 5] = [
        ("dotproductavx", &["-mavx"], &["/arch:AVX"]), ("dotproductfma", &["-mfma"], &["/arch:AVX2", "-D__FMA__"]), ("dotproductsse", &["-msse4.1"], &["-D__SSE4_1__"]),
        ("intsimdmatrixavx2", &["-mavx2"], &["/arch:AVX2"]), ("intsimdmatrixsse", &["-msse4.1"], &["-D__SSE4_1__"]),
    ];
    let mut files = vec![];
    sources(&vendor.join("tesseract/src"), "cpp", &mut files);
    files.push(vendor.join("ocr.cpp"));
    let mut objects = vec![];
    for (name, gnu, ms) in special {
        files.retain(|f| f.file_stem().unwrap() != name);
        if !x86 { continue }
        let mut one = tess.clone();
        for f in if msvc { ms } else { gnu } { one.flag(f); }
        objects.extend(one.file(vendor.join(format!("tesseract/src/arch/{name}.cpp"))).compile_intermediates());
    }
    tess.files(files).objects(objects);
    let llvm = env("CARGO_CFG_TARGET_ABI") == "llvm";
    // Its C++ library goes in the program too: no DLL to ship beside it.
    if llvm { tess.cpp_link_stdlib(None); }
    tess.compile("woke_tesseract");

    let mut lept = base(false);
    for d in ["HAVE_LIBJPEG", "HAVE_LIBTIFF", "HAVE_LIBPNG", "HAVE_LIBZ"] { lept.define(d, "0"); }
    let mut files = vec![];
    sources(&vendor.join("leptonica/src"), "c", &mut files);
    lept.files(files).compile("woke_leptonica");

    if llvm {
        let out = tess.get_compiler().to_command().arg("-print-file-name=libc++.a").output().expect("clang++");
        let file = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        println!("cargo:rustc-link-search=native={}", file.parent().unwrap().display());
        println!("cargo:rustc-link-lib=static:-bundle=c++");
    }
}
