//! What the listings say on hover and when something goes wrong.
use woke_net::client::number_text;
use woke_net::table::currency::Floor;
use woke_net::table::rows::BULK_ENOUGH;
use woke_net::trade::ask::NO_ANSWER;
use woke_net::trade::ratelimit::wait_named;

/// Under the count over the table. `found`: the search's total, and whether it is a guess.
pub(crate) fn count(found: Option<(f64, bool)>, shown: usize, no_answer: bool) -> String {
    let Some((total, inexact)) = found else { return if no_answer { NO_ANSWER } else { "Searching the trade site" }.into() };
    let all = format!("{}{}", number_text(total), if inexact { "+" } else { "" });
    if total > shown as f64 { return format!("{shown} listings shown of the {all} the search found") }
    format!("The search found {all} {}", if total == 1. { "listing" } else { "listings" })
}
/// `least`: how many a seller has at least.
pub(crate) fn bulk(on: bool, more_pages: bool, least: u32) -> String {
    let said = match (on, more_pages) {
        (true, _) => format!("Showing sellers with {least} or more. Click to show all."),
        (_, true) => format!("Only sellers with {least} or more. Loads more listings if fewer than {BULK_ENOUGH} sellers show (up to 100)."),
        _ => format!("Only sellers with {least} or more."),
    };
    format!("{said} Scroll to change how many.")
}
pub(crate) fn bulk_search(least: u32) -> String {
    format!("The same search, showing only sellers with {least} or more. Loads up to 100 listings if fewer than {BULK_ENOUGH} sellers show.\n\nScroll here, or drag the number, to change how many.")
}
/// Sellers with fewer than asked for, but more than one.
pub(crate) fn fewer(sellers: usize, least: u32) -> String {
    format!("Show {sellers} with {}", if least > 3 { format!("2 to {}", least - 1) } else { "2".into() })
}
pub(crate) fn pricier(from: &Floor) -> String {
    let n = number_text(from.min);
    let price = match from.unit { "divine" => format!("{n} div"), "exalted" => format!("{n} ex"), _ => format!("{n}c") };
    format!("Adds listings from {price} up. The trade site gives 100 per search at most. Uses one trade search.")
}
pub(crate) fn load_more(waits: bool, left: usize) -> String {
    if waits { return "The trade site asked Woke to slow down. Loading more is back when this reaches 0.".into() }
    format!("Load the next {} listings", left.min(20))
}
/// Why a search failed, in the box that takes the listings' place.
pub(crate) fn failure(error: &str) -> String {
    match () {
        _ if wait_named(error).is_some() => "The trade site is limiting requests. Searching again too soon makes the wait longer.".into(),
        _ if error.contains("JSON") => "The realm may be under maintenance, or the site wants a CAPTCHA. Press Browser to check.".into(),
        _ => format!("Error: {error}"),
    }
}
/// The trade site's word to someone signed out: its exchange answers nobody else since December 2026.
pub(crate) fn wants_sign_in(error: &str) -> bool { error == "Unauthorized" }
pub(crate) const FAILED: &str = "Trade site request failed";
pub(crate) const EXCHANGE: &str = "Also on the Currency Exchange";
pub(crate) const WAIT: &str = "The trade site asked Woke to slow down. Searching again sooner makes the wait longer, so Woke searches again by itself when this reaches 0.";
