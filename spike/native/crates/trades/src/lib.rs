//! Trades and Trade searches without a window: what today's windows know and do.
//! Nothing but `ui` draws, and nothing reads a file or asks the clock.
//! `market` asks the trade site, away from the feature's thread.
pub mod book;
pub mod currency;
pub mod desk;
pub mod feature;
pub mod history;
pub mod market;
pub mod read;
pub mod replies;
pub mod sales;
pub mod ui;
