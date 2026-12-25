//! The campaign guide, the run timer and the lab. All but `ui` is without
//! drawing: they hear the game's log and say what to show. Both games. Ported from today's
//! campaign/, poe2/campaign/, poe2/run-timer.ts and lab/lab.ts; goldens/campaign
//! holds what today's code answers.
pub mod acts;
pub mod build;
pub mod feature;
pub mod offers;
pub mod guide;
pub mod lab;
pub mod labs;
pub mod lines;
pub mod marks;
pub mod place;
pub mod route;
pub mod runs;
mod soft;
pub mod timeline;
pub mod timer;
pub mod viscera;
pub mod words;
pub mod ui;
