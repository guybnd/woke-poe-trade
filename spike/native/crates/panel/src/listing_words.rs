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
pub(crate) const FAILED: &str = "Trade site request failed";
pub(crate) const EXCHANGE: &str = "Also on the Currency Exchange";
pub(crate) const WAIT: &str = "The trade site asked Woke to slow down. Searching again sooner makes the wait longer, so Woke searches again by itself when this reaches 0.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_says_what_was_found() {
        assert_eq!(count(None, 0, false), "Searching the trade site");
        assert_eq!(count(None, 0, true), NO_ANSWER);
        assert_eq!(count(Some((1., false)), 1, false), "The search found 1 listing");
        assert_eq!(count(Some((0., false)), 0, false), "The search found 0 listings");
        assert_eq!(count(Some((10_000., true)), 20, false), "20 listings shown of the 10000+ the search found");
    }
    #[test]
    fn a_failure_says_why() {
        assert!(failure("Retry after 12 seconds").starts_with("The trade site is limiting requests."));
        assert!(failure("Unexpected token < in JSON at position 0").contains("CAPTCHA"));
        assert_eq!(failure("Query is too complex."), "Error: Query is too complex.");
    }
    #[test]
    fn the_buttons_say_what_they_do() {
        assert_eq!(load_more(false, 80), "Load the next 20 listings");
        assert_eq!(load_more(false, 7), "Load the next 7 listings");
        assert!(load_more(true, 80).contains("slow down"));
        assert!(pricier(&Floor { min: 12.5, unit: "divine" }).contains("from 12.5 div up"));
        assert!(pricier(&Floor { min: 140., unit: "chaos" }).contains("from 140c up"));
        assert!(pricier(&Floor { min: 3., unit: "exalted" }).contains("from 3 ex up"));
        assert!(bulk(true, true, 5).contains("Click to show all.") && bulk(false, true, 5).contains("fewer than 10") && !bulk(false, false, 5).contains("Loads"));
    }
}
