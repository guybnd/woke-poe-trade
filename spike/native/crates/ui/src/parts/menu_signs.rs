//! The sign of a menu's line that names none, from the first words of its label (menu-icons.ts).
use crate::signs::glyph;

const LINES: &[(&[Rule], &str)] = {
    use Rule::*;
    // The first that fits wins, so the more specific words come first.
    &[
        (&[FirstAnd(&["copy", "copied"], &["regex", "search"]), Holds("stash search")], "box-archive"),
        (&[Any(&["copy"])], "copy"),
        (&[First(&["search", "find", "look up", "price check"])], "magnifying-glass"),
        (&[First(&["open", "show on poe.ninja", "show in poe.ninja", "show on poeninja", "show on the wiki", "show in the wiki", "show on trade", "show in trade", "show on the trade site", "show on pathofexile"])], "arrow-up-right-from-square"),
        (&[First(&["remove", "delete", "forget", "drop"])], "trash"),
        (&[First(&["clear", "reset"])], "xmark"),
        (&[First(&["undo", "restore", "put back", "back to"])], "rotate-left"),
        (&[First(&["rename", "edit"])], "pen"),
        (&[First(&["unpin"])], "thumbtack-slash"),
        (&[First(&["pin", "keep on top"])], "thumbtack"),
        (&[Any(&["hide"]), First(&["never show"])], "eye-slash"),
        (&[First(&["show", "reveal"]), Last("show")], "eye"),
        (&[First(&["never", "exclude", "block", "ignore"])], "ban"),
        // Never a tick here: in a menu a tick means the one chosen.
        (&[First(&["always"])], "thumbtack"),
        (&[First(&["tick", "include"])], "plus"),
        (&[First(&["move to folder", "move to a folder"])], "folder-open"),
        (&[First(&["move up", "send up", "move to the top", "send to the top"])], "arrow-up"),
        (&[First(&["move down", "send down", "move to the bottom", "send to the bottom"])], "arrow-down"),
        (&[First(&["move", "send"])], "arrow-right"),
        (&[First(&["add", "new"])], "plus"),
        (&[First(&["duplicate", "clone"])], "clone"),
        (&[First(&["fold"])], "compress"),
        (&[First(&["change to", "price as", "swap"])], "right-left"),
        (&[Any(&["under", "lower", "bottom"])], "arrow-down"),
        (&[Any(&["over", "higher", "top"])], "arrow-up"),
        (&[First(&["sell", "list", "price"])], "coins"),
        (&[First(&["export", "share"])], "share-from-square"),
        (&[First(&["import", "paste"])], "paste"),
        (&[First(&["refresh", "reload", "rescan", "scan"])], "arrows-rotate"),
        (&[First(&["settings", "options"])], "gear"),
        (&[First(&["help", "what"])], "circle-question"),
        (&[First(&["close", "dismiss"])], "xmark"),
    ]
};
/// A heading's own, by how it begins, in the middle of a word too.
const HEADS: &[(&[&str], &str)] = &[
    (&["search"], "magnifying-glass"), (&["min", "max", "range", "roll"], "sliders"), (&["next price checks", "tick"], "rotate-right"), (&["copy"], "copy"),
    (&["price as", "swap"], "right-left"), (&["open", "link"], "arrow-up-right-from-square"), (&["show", "view", "display"], "eye"),
    (&["sort", "order"], "arrow-down-wide-short"), (&["move", "send"], "arrow-right"), (&["filter", "loot"], "filter"),
];
enum Rule { /** It begins with one of these, whole words. */ First(&'static [&'static str]), /** And has one of the others further on. */ FirstAnd(&'static [&'static str], &'static [&'static str]), Any(&'static [&'static str]), Last(&'static str), Holds(&'static str) }

fn in_word(c: Option<char>) -> bool { c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') }
fn first(t: &str, w: &str) -> bool { t.strip_prefix(w).is_some_and(|rest| !in_word(rest.chars().next())) }
fn any(t: &str, w: &str) -> bool { t.match_indices(w).any(|(i, _)| !in_word(t[..i].chars().next_back()) && !in_word(t[i + w.len()..].chars().next())) }
impl Rule {
    fn fits(&self, t: &str) -> bool {
        match self {
            Rule::First(all) => all.iter().any(|w| first(t, w)),
            Rule::FirstAnd(all, then) => all.iter().any(|w| first(t, w) && then.iter().any(|x| any(&t[w.len()..], x))),
            Rule::Any(all) => all.iter().any(|w| any(t, w)),
            Rule::Last(w) => t.ends_with(w) && any(&t[t.len() - w.len()..], w) && !in_word(t[..t.len() - w.len()].chars().next_back()),
            Rule::Holds(w) => t.contains(w),
        }
    }
}
fn name_of(label: &str) -> Option<&'static str> { let t = label.to_lowercase(); LINES.iter().find(|(all, _)| all.iter().any(|r| r.fits(&t))).map(|x| x.1) }
/// None: a small dot.
pub fn of_line(label: &str) -> Option<char> { name_of(label).map(|n| glyph(&format!("fa-{n}"))) }
pub fn of_head(words: &str) -> Option<char> {
    let t = words.to_lowercase();
    HEADS.iter().find(|(all, _)| all.iter().any(|w| t.starts_with(w))).map(|x| glyph(&format!("fa-{}", x.1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_line_gets_the_sign_of_its_words() {
        for (label, want) in [
            ("Copy regex", "box-archive"), ("Copy name", "copy"), ("Search only this", "magnifying-glass"), ("Open the wiki", "arrow-up-right-from-square"), ("Show in trade", "arrow-up-right-from-square"),
            ("Show in the list", "eye"), ("Remove from the list", "trash"), ("Unpin", "thumbtack-slash"), ("Pin", "thumbtack"), ("Always hide", "eye-slash"), ("Always show", "eye"), ("Never sell", "ban"),
            ("Move to a folder", "folder-open"), ("Move to the top", "arrow-up"), ("Move to Maps", "arrow-right"), ("New folder", "plus"), ("Newest first", ""), ("Price as rare", "right-left"),
            ("Price", "coins"), ("Overlay", ""), ("Hidden", ""), ("Close", "xmark"), ("Édition", ""),
        ] { assert_eq!(name_of(label).unwrap_or(""), want, "{label}") }
        assert_eq!((of_head("Prices in"), of_head("Links"), of_head("Minimum roll")), (None, Some(glyph("fa-arrow-up-right-from-square")), Some(glyph("fa-sliders"))));
        let none = glyph("fa-there-is-none");
        for n in LINES.iter().map(|x| x.1).chain(HEADS.iter().map(|x| x.1)) { assert!(glyph(&format!("fa-{n}")) != none, "{n} has no picture") }
    }
}
