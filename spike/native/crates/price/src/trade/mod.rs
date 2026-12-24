//! The trade site's request bodies.

pub mod bulk;
pub mod category;
mod poe2;
pub mod request;

pub use bulk::{MapExchange, exchange_body, map_exchange};
pub use request::{search_body, search_request};
