//! A chat line or stash search the game never got: who says so, and the words.
//! A page's lines go back to that page, which writes the note (lost-lines.ts) or
//! shows it on the trade or filter it named. A hotkey's, and those of windows
//! the app draws itself, never go there: the note here says them, in the same
//! words. So each lost line is noted once.
use crate::game_actions::Who;
use std::time::{Duration, Instant};

/// Who shows that a line is lost.
#[derive(Debug, PartialEq)]
pub enum Tell { /** The page, once for each of its names for the line; one without a name if it gave none. */ Page(Vec<Option<String>>), Note }
/// `page`: it's up and hears what it's told. A page that ended since it asked can't say anything.
pub fn who_tells(asks: &[Who], page: bool) -> Tell {
    let mut ids: Vec<Option<String>> = asks.iter().filter_map(|w| if let Who::Page(id) = w { Some(id.clone()) } else { None }).collect();
    if ids.is_empty() || !page { return Tell::Note }
    if ids.iter().any(Option::is_some) { ids.retain(Option::is_some) } else { ids.truncate(1) }
    Tell::Page(ids)
}

pub const SHOWN: Duration = Duration::from_millis(8000);
const TOGETHER: Duration = Duration::from_millis(2000);

/// What the note calls a line.
fn name(search: bool, text: &str) -> String {
    if search { return "the stash search".into() }
    if let Some((to, _)) = text.strip_prefix('@').and_then(|t| t.split_once(char::is_whitespace)) && !to.is_empty() && to != "last" { return format!("your whisper to {to}") }
    if text.chars().count() > 40 { format!("\"{}…\"", text.chars().take(40).collect::<String>()) } else { format!("\"{text}\"") }
}

struct One { name: String, busy: bool, /** When the note first showed it. */ told: Option<Instant> }
#[derive(Default)]
pub struct LostLines { lost: Vec<One>, /** Another program is in front: the note waits for the player. */ away: bool, note: Option<(String, Instant)> }
impl LostLines {
    /// True: there's a new note to show.
    pub fn lose(&mut self, search: bool, text: &str, busy: bool, now: Instant) -> bool {
        self.lost.push(One { name: name(search, text), busy, told: None });
        self.tell(now)
    }
    /// `here`: the game or the overlay is in front.
    pub fn front(&mut self, here: bool, now: Instant) -> bool {
        let back = std::mem::replace(&mut self.away, !here) && here;
        back && self.tell(now)
    }
    pub fn note(&self) -> Option<&str> { self.note.as_ref().map(|n| n.0.as_str()) }
    /// True: the note's time is up, and it's gone.
    pub fn over(&mut self, now: Instant) -> bool { self.note.take_if(|n| now.saturating_duration_since(n.1) >= SHOWN).is_some() }
    fn tell(&mut self, now: Instant) -> bool {
        if self.away || self.lost.iter().all(|l| l.told.is_some()) { return false }
        // This note takes the last one's place, so it says again what only just showed.
        self.lost.retain(|l| l.told.is_none_or(|t| now.saturating_duration_since(t) < TOGETHER));
        for l in &mut self.lost { l.told.get_or_insert(now); }
        let mut names: Vec<&str> = vec![];
        for l in &self.lost { if !names.contains(&l.name.as_str()) { names.push(&l.name) } }
        let why = if self.lost.iter().all(|l| l.busy) { "Too many at once" } else { "The game wasn't in front" };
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
        assert!(l.lose(false, "@Ann hi", false, t));
        assert_eq!(l.note(), Some("Not sent: your whisper to Ann. The game wasn't in front, try again."));
        assert!(!l.front(false, t + ms(3000)) && !l.front(true, t + ms(3000)));
        assert!(!l.over(t + ms(7999)) && l.over(t + ms(8000)) && l.note().is_none() && !l.over(t + ms(9000)));
        l.front(false, t + ms(9000));
        assert!(!l.lose(false, "@Bob hi", false, t + ms(9000)) && l.note().is_none());
        assert!(l.front(true, t + ms(70_000)));
        assert_eq!(l.note(), Some("Not sent: your whisper to Bob. The game wasn't in front, try again."));
        // The first note's time running out doesn't take the second with it.
        assert!(!l.over(t + ms(70_100)));
    }
    #[test]
    fn two_lost_together_are_both_named_with_the_right_reason() {
        let (mut l, t) = (LostLines::default(), Instant::now());
        l.lose(false, "@Ann hi", true, t);
        assert!(l.lose(false, "@Bob hi", true, t + ms(100)));
        assert_eq!(l.note(), Some("Not sent: your whisper to Ann, your whisper to Bob. Too many at once, try again."));
        l.lose(true, "maps", false, t + ms(200));
        l.lose(true, "life", true, t + ms(300));
        assert_eq!(l.note(), Some("Not sent: your whisper to Ann, your whisper to Bob, the stash search. The game wasn't in front, try again."));
        l.lose(true, "maps", true, t + ms(5000));
        assert_eq!(l.note(), Some("Not sent: the stash search. Too many at once, try again."));
    }
    #[test]
    fn each_lost_line_is_told_in_one_place() {
        let page = |id: &str| Who::Page(Some(id.into()));
        // Whoever else asked for the same line: with a page among them, the page alone says it.
        for (asks, ids) in [(vec![Who::Page(None)], vec![None]), (vec![Who::Page(None), Who::Page(None)], vec![None]), (vec![page("a"), page("b")], vec![Some("a".into()), Some("b".into())]),
            (vec![Who::Page(None), page("a")], vec![Some("a".into())]), (vec![Who::Key, Who::Page(None)], vec![None]), (vec![Who::Page(None), Who::App(None)], vec![None])] {
            assert_eq!(who_tells(&asks, true), Tell::Page(ids), "{asks:?}");
            assert_eq!(who_tells(&asks, false), Tell::Note, "nobody there to hear it: {asks:?}");
        }
        // The page notes every line without a name it's told of, so it never hears of these.
        for asks in [vec![Who::Key], vec![Who::App(None)], vec![Who::Key, Who::App(Some(1))]] { for up in [true, false] { assert_eq!(who_tells(&asks, up), Tell::Note) } }
    }
}
