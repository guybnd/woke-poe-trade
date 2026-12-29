//! The price check without its window: filters, presets and the trade site's
//! request bodies. No drawing, no network, no Windows calls.

pub mod actions;
pub mod add;
pub mod add_list;
pub mod filters;
pub mod frame;
pub mod look;
pub mod odd;
pub mod saved_search;
pub mod gem;
pub mod vaal_gem;
pub mod maps;
pub mod suggest;
pub mod tables;
pub mod temple;
pub mod trade;
pub mod unid;

pub use filters::types::*;
pub use filters::{Options, create_presets};

/// An item the price check can't make a search of. Today's app throws there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub &'static str);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "can't price this item: {}", self.0)
    }
}
impl std::error::Error for Error {}
impl From<woke_core::ParseError> for Error {
    fn from(e: woke_core::ParseError) -> Error {
        Error(e.as_str())
    }
}
