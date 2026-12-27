//! The small helpers more than one crate needs. No packages and no Windows
//! crate. README.md says what is kept apart, and why.
pub mod file;
pub mod links;
pub mod names;
pub mod node;
pub mod num;
pub mod place;
pub mod pulse;
pub mod sync;
pub mod text;
pub mod time;
pub use sync::lock;
/// The same file as GPUI's, for the crates that know nothing of it.
#[path = "../../../vendor/gpui/src/wakes.rs"]
pub mod wakes;

/// A thread with a name, so that what it costs has an owner (`WOKE_WAKES`, crates/app/src/wakes.rs).
pub fn spawn<T: Send + 'static>(name: &str, run: impl FnOnce() -> T + Send + 'static) -> std::thread::JoinHandle<T> {
    std::thread::Builder::new().name(name.into()).spawn(run).expect("a thread")
}
