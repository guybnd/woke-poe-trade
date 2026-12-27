//! What one of each thing counts at, against the shared price list
//! (woke_net::prices::list), which has no last read or saved days to go by.
mod common;
use common::*;
use woke_net::prices::book::{PriceBook, namespace_for_type};
use woke_net_worth::guard::{Guard, count, over_cap};
use woke_net_worth::item::{Item, Uniques};
use woke_net_worth::prefs::Prefs;
use woke_net_worth::price::{Prices, Saved};

