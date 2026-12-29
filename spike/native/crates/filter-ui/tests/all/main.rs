//! The loot filter's windows and what they save. One program, so it links once; by topic:
//! `cargo test -p woke-filter-ui --test all follow`. `lock` stays apart: it has the process to itself.
#[path = "../../../loot/tests/common/mod.rs"]
mod common;
mod card;
mod card_keys;
mod early;
mod editor;
mod follow;
mod logbook;
mod my_build;
mod older_settings;
mod takes;
mod tips;
