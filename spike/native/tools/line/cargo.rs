//! Stands in cargo's place on Guy's laptop, so that every build takes its turn, whoever starts it and from wherever.
//! `install.mjs` puts it there three times:
//! - `cargo` is what Git Bash finds, `cargo.com` what node, cmd and PowerShell find. They wait in the line. Neither is
//!   called cargo.exe: scripts, and the line itself, take a cargo.exe for a build that is running.
//! - `cargo.exe` is what is left for a program that asks for just that. It never waits, but says what to call instead.
//!
//! What compiles nothing goes straight to the real cargo, and so does a command that has the turn already.
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, exit};

/// Has turn.mjs, and in the folder cargo: cargo.mjs and the real cargo.exe.
const HERE: &str = env!("WOKE_LINE");
const NODE: &str = env!("WOKE_NODE");

/// Everything that isn't here takes a turn, also what nobody thought of.
const QUICK: &[&str] = &[
    "metadata", "tree", "fmt", "version", "help", "fetch", "update", "generate-lockfile", "locate-project", "pkgid", "search", "info", "add", "remove", "rm",
    "new", "init", "clean", "vendor", "config", "read-manifest", "verify-project", "login", "logout", "owner", "yank", "uninstall", "report",
];
fn quick(args: &[String]) -> bool {
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "-V" | "-vV" | "-Vv" | "--version" | "-h" | "--help" | "--list" | "--explain" => return true,
            "--color" | "--config" | "-Z" | "-C" => drop(rest.next()),
            a if a.starts_with('-') || a.starts_with('+') => {}
            a => return QUICK.contains(&a) || rest.take_while(|a| *a != "--").any(|a| a == "--help" || a == "-h"),
        }
    }
    true
}
/// Started by a command that has the turn: it would wait for itself.
fn has_turn() -> bool {
    let line = std::env::var_os("WOKE_BUILD_LINE").unwrap_or_else(|| r"C:\GitHub\woke\cache\build-line".into());
    let holder = std::fs::read_to_string(Path::new(&line).join("turn")).unwrap_or_default();
    !holder.is_empty() && std::env::var("WOKE_TURN").is_ok_and(|t| t == holder)
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    let (real, line) = (Path::new(HERE).join(r"cargo\cargo.exe"), Path::new(HERE).join(r"cargo\cargo.mjs"));
    let mut command = Command::new(&real);
    if !quick(&words) && !has_turn() {
        if std::env::current_exe().is_ok_and(|e| e.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))) {
            eprintln!("Builds take turns on this PC. Call it as `cargo`, not `cargo.exe`: then it waits for its turn.");
            exit(2);
        }
        if line.exists() && Path::new(NODE).exists() {
            command = Command::new(NODE);
            command.arg(line);
        } else {
            eprintln!("The build line isn't there ({HERE}): this builds without a turn.");
        }
    }
    let together = together::Together::new();
    let ended = command.args(args).status();
    together.over();
    exit(match ended {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => { eprintln!("{}: {e}", command.get_program().to_string_lossy()); 1 }
    })
}

/// Whoever stops this one stops the build too, and gives its place in the line back.
mod together {
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(safety: *const c_void, name: *const u16) -> Handle;
        fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, size: u32) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn GetCurrentProcess() -> Handle;
        fn SetConsoleCtrlHandler(f: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }
    /// JOBOBJECT_EXTENDED_LIMIT_INFORMATION.
    #[repr(C)]
    #[derive(Default)]
    struct Limits { times: [i64; 2], flags: u32, sizes: [usize; 2], most: u32, affinity: usize, classes: [u32; 2], io: [u64; 6], memory: [usize; 4] }
    const EXTENDED: i32 = 9;
    const KILL_ON_JOB_CLOSE: u32 = 0x2000;

    pub struct Together(Handle);
    impl Together {
        pub fn new() -> Self {
            /// Ctrl+C reaches the command itself, and that says when it's done.
            unsafe extern "system" fn stay(_: u32) -> i32 { 1 }
            unsafe {
                SetConsoleCtrlHandler(Some(stay), 1);
                let job = Together(CreateJobObjectW(std::ptr::null(), std::ptr::null()));
                job.limit(KILL_ON_JOB_CLOSE);
                AssignProcessToJobObject(job.0, GetCurrentProcess());
                job
            }
        }
        /// It ended by itself: what it left running, like an app it started, goes on.
        pub fn over(&self) { self.limit(0) }
        fn limit(&self, flags: u32) {
            let l = Limits { flags, ..Limits::default() };
            unsafe { SetInformationJobObject(self.0, EXTENDED, (&raw const l).cast(), size_of::<Limits>() as u32) };
        }
    }
}

#[test]
fn only_what_compiles_nothing_is_quick() {
    let q = |s: &str| quick(&s.split(' ').filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>());
    for s in ["", "-V", "--version", "-vV", "+stable --version", "metadata --format-version 1", "tree -p woke-app", "fmt --check", "--list", "test --help", "--color never tree", "-q metadata", "--explain E0308"] {
        assert!(q(s), "{s}");
    }
    for s in ["build", "b", "test -p woke-app", "t", "check", "c", "run", "r -q", "clippy", "rustc", "bench", "doc", "fix", "install x", "nextest run", "+stable run -q", "--color never build", "--offline check", "-C there build", "test -- --help", "unheard-of"] {
        assert!(!q(s), "{s}");
    }
}
