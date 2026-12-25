//! A chat line or stash search the game never got: who says so, and the words.
//! A line a page gave a name goes back to that page, which shows it on the trade
//! or filter it's about. Every other one, a page's too, is said by the note here,
//! in the words of lost-lines.ts, and no page hears of it: it would note it again.
use crate::game_actions::{Who, Why};
use std::time::{Duration, Instant};

/// Who shows that a line is lost.
#[derive(Debug, PartialEq)]
pub enum Tell { /** The page, once for each of its names for the line. */ Page(Vec<String>), Note }
/// `page`: it's up and hears what it's told. A page that ended since it asked can't say anything.
pub fn who_tells(asks: &[Who], page: bool) -> Tell {
    let ids: Vec<String> = asks.iter().filter_map(|w| if let Who::Page(id) = w { id.clone() } else { None }).collect();
    if ids.is_empty() || !page { Tell::Note } else { Tell::Page(ids) }
}

pub const SHOWN: Duration = Duration::from_millis(8000);
const TOGETHER: Duration = Duration::from_millis(2000);

/// What the note calls a line.
fn name(search: bool, text: &str) -> String {
    if search { return "the stash search".into() }
    if let Some((to, _)) = text.strip_prefix('@').and_then(|t| t.split_once(char::is_whitespace)) && !to.is_empty() && to != "last" { return format!("your whisper to {to}") }
    if text.chars().count() > 40 { format!("\"{}…\"", text.chars().take(40).collect::<String>()) } else { format!("\"{text}\"") }
}

struct One { name: String, why: Why, /** When the note first showed it. */ told: Option<Instant> }
#[derive(Default)]
pub struct LostLines { lost: Vec<One>, /** Another program is in front: the note waits for the player. */ away: bool, note: Option<(String, Instant)> }
impl LostLines {
    /// True: there's a new note to show.
    pub fn lose(&mut self, search: bool, text: &str, why: Why, now: Instant) -> bool {
        self.lost.push(One { name: name(search, text), why, told: None });
        self.tell(now)
    }
    /// `here`: the game or the overlay is in front.
    pub fn front(&mut self, here: bool, now: Instant) -> bool {
        let back = std::mem::replace(&mut self.away, !here) && here;
        back && self.tell(now)
    }
    pub fn note(&self) -> Option<&str> { self.note.as_ref().map(|n| n.0.as_str()) }
    fn tell(&mut self, now: Instant) -> bool {
        if self.away || self.lost.iter().all(|l| l.told.is_some()) { return false }
        // This note takes the last one's place, so it says again what only just showed.
        self.lost.retain(|l| l.told.is_none_or(|t| now.saturating_duration_since(t) < TOGETHER));
        for l in &mut self.lost { l.told.get_or_insert(now); }
        let mut names: Vec<&str> = vec![];
        for l in &self.lost { if !names.contains(&l.name.as_str()) { names.push(&l.name) } }
        let any = |why: Why| self.lost.iter().any(|l| l.why == why);
        let why = if any(Why::Away) { "The game wasn't in front" } else if any(Why::Held) { "Another program is using the clipboard" } else { "Too many at once" };
        self.note = Some((format!("Not sent: {}. {why}, try again.", names.join(", ")), now));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const fn ms(n: u64) -> Duration { Duration::from_millis(n) }

    #[test]
    fn names_the_search_the_buyer_or_the_command() {
        assert_eq!(name(true, "\"!eflec\""), "the stash search");
        assert_eq!(name(false, "@Kaltenhalt Hi, I'd like your 200 Chaos Orb"), "your whisper to Kaltenhalt");
        assert_eq!(name(false, "/hideout"), "\"/hideout\"");
        assert_eq!(name(false, "@last thanks"), "\"@last thanks\"");
        assert_eq!(name(false, &"é".repeat(41)), format!("\"{}…\"", "é".repeat(40)));
    }
    #[test]
    fn says_it_once_and_waits_until_you_are_back() {
        let (mut l, t) = (LostLines::default(), Instant::now());
        assert!(l.lose(false, "@Ann hi", Why::Away, t));
        assert_eq!(l.note(), Some("Not sent: your whisper to Ann. The game wasn't in front, try again."));
        assert!(!l.front(false, t + ms(3000)) && !l.front(true, t + ms(3000)));
        l.front(false, t + ms(9000));
        assert!(!l.lose(false, "@Bob hi", Why::Away, t + ms(9000)));
        assert!(l.front(true, t + ms(70_000)));
        assert_eq!(l.note(), Some("Not sent: your whisper to Bob. The game wasn't in front, try again."));
    }
    #[test]
    fn two_lost_together_are_both_named_with_the_right_reason() {
        let (mut l, t) = (LostLines::default(), Instant::now());
        l.lose(false, "@Ann hi", Why::Busy, t);
        assert!(l.lose(false, "@Bob hi", Why::Busy, t + ms(100)));
        assert_eq!(l.note(), Some("Not sent: your whisper to Ann, your whisper to Bob. Too many at once, try again."));
        l.lose(true, "maps", Why::Away, t + ms(200));
        l.lose(true, "life", Why::Busy, t + ms(300));
        assert_eq!(l.note(), Some("Not sent: your whisper to Ann, your whisper to Bob, the stash search. The game wasn't in front, try again."));
        l.lose(true, "maps", Why::Busy, t + ms(5000));
        assert_eq!(l.note(), Some("Not sent: the stash search. Too many at once, try again."));
    }
    #[test]
    fn another_programs_hold_on_the_clipboard_is_said_as_that() {
        let (mut l, t) = (LostLines::default(), Instant::now());
        l.lose(false, "/hideout", Why::Held, t);
        assert_eq!(l.note(), Some("Not sent: \"/hideout\". Another program is using the clipboard, try again."));
        l.lose(true, "maps", Why::Busy, t + ms(100));
        assert_eq!(l.note(), Some("Not sent: \"/hideout\", the stash search. Another program is using the clipboard, try again."));
        l.lose(true, "life", Why::Away, t + ms(200));
        assert!(l.note().unwrap().ends_with("The game wasn't in front, try again."));
    }
    #[test]
    fn each_lost_line_is_told_in_one_place() {
        let page = |id: &str| Who::Page(Some(id.into()));
        // Whoever else asked for the same line: with a name among them, the page alone says it.
        for (asks, ids) in [(vec![page("a"), page("b")], vec!["a", "b"]), (vec![Who::Page(None), page("a")], vec!["a"]), (vec![Who::Key, page("a")], vec!["a"])] {
            assert_eq!(who_tells(&asks, true), Tell::Page(ids.into_iter().map(Into::into).collect()), "{asks:?}");
            assert_eq!(who_tells(&asks, false), Tell::Note, "nobody there to hear it: {asks:?}");
        }
        // The page notes every line without a name it's told of, so it never hears of these.
        for asks in [vec![Who::Key], vec![Who::App(None)], vec![Who::Key, Who::App(Some(1))], vec![Who::Page(None)], vec![Who::Page(None), Who::Page(None)], vec![Who::Page(None), Who::Key]] { for up in [true, false] { assert_eq!(who_tells(&asks, up), Tell::Note) } }
    }
}
