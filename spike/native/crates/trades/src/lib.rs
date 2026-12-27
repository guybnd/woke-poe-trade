//! Trades and Trade searches without a window: what today's windows know and do.
//! Nothing but `ui` draws, and nothing reads a file or asks the clock.
pub mod book;
pub mod currency;
pub mod desk;
pub mod feature;
pub mod history;
pub mod read;
pub mod replies;
pub mod sales;
pub mod ui;
