//! The Jewel searcher: trade searches for the jewels that fit a build, and the seeds of
//! Timeless jewels. A tab for each: Megalomaniac and Rare jewels in both games, Forbidden
//! Flame and Flesh and Timeless in PoE 1, Pale Sovereign's Demand in PoE 2. The rules are
//! plain functions, checked against today's app (goldens/jewels); no drawing in them.
pub mod eye;
pub mod feature;
pub mod forbidden;
pub mod megalo;
pub mod pale;
pub mod picks;
pub mod rare;
pub mod rare_view;
pub mod source;
pub mod tags;
pub mod timeless;
pub mod timeless_view;
pub mod ui;
mod words;
