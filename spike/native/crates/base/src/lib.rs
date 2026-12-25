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
