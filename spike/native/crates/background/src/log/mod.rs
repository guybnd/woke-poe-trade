//! The game's log, Client.txt: finding it, following it and reading it back.
mod find;
mod follow;
mod range;
mod tail;

pub use find::{Found, find_logs, looks_at, running_game_log};
pub use follow::{Follower, game_runs, soon, start_offset};
pub use range::{line_time, read_range};
pub use tail::{read_between, read_tail};
