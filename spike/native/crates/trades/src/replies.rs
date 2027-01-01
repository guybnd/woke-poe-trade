//! The chat lines you send, with your own words for each.
use crate::book::{Dir, Offer, Reply, Step};
use crate::read::{label, price_label};
use serde_json::Value;
use woke_core::Game;

/// Each reply's name in the settings, its name on screen and its first words.
pub const ALL: [(&str, &str, &str); 10] = [
    ("invite", "Invite", "/invite {who}"),
    ("trade", "Trade", "/tradewith {who}"),
    ("thanks", "Thanks", "@{who} Thanks, have fun!"),
    ("kick", "Kick", "/kick {who}"),
    ("busy", "Busy", "@{who} Busy right now, I'll invite you in a minute."),
    ("sold", "Sold", "@{who} Sorry, {item} is already sold."),
    ("still", "Still Interested?", "@{who} Still interested in {item} for {price}?"),
    ("hideout", "Visit Hideout", "/hideout {who}"),
    ("buyThanks", "Thanks (Buying)", "@{who} Thanks!"),
    ("wrong", "Wrong Price", "@{who} Sorry, that price was a mistake."),
];
fn key(dir: Dir, r: Reply) -> Option<&'static str> {
    Some(match r {
        Reply::Step(Step::Invite) => "invite",
        Reply::Step(Step::Trade) => "trade",
        Reply::Step(Step::Thanks) => if dir == Dir::Buy { "buyThanks" } else { "thanks" },
        Reply::Step(Step::Kick) => "kick",
        Reply::Step(Step::Hideout) => "hideout",
        Reply::Busy => "busy",
        Reply::Sold => "sold",
        Reply::Still => "still",
        Reply::Wrong => "wrong",
        Reply::Again => return None,
    })
}
/// A step's name on a row.
pub fn name(s: Step) -> &'static str { match s { Step::Invite => "Invite", Step::Trade => "Trade", Step::Thanks => "Thanks", Step::Kick => "Kick", Step::Hideout => "Hideout" } }

pub fn fill(words: &str, o: &Offer, game: Game) -> String {
    words.replace("{who}", &o.who).replace("{item}", &label(&o.item, o.qty, o.bulk)).replace("{price}", &price_label(o.price.as_ref(), game))
}
/// The line for a reply; None when you emptied its words. `own`: `replies` in the settings.
pub fn text(own: &Value, o: &Offer, r: Reply, game: Game) -> Option<String> {
    let Some(key) = key(o.dir, r) else { return (!o.body.is_empty()).then(|| format!("@{} {}", o.who, o.body)) };
    let first = ALL.iter().find(|a| a.0 == key).map_or("", |a| a.2);
    let words = own[key].as_str().unwrap_or(first);
    (!words.trim().is_empty()).then(|| fill(words, o, game))
}
