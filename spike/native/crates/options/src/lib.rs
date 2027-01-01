//! A tool's page in Settings, said and not drawn: which settings it has, where
//! each is kept, and what it's called. The Settings window (crates/settings-window)
//! draws every page the same way, and gives each row its search, Undo, "changed,
//! click to reset" and the note on a key that something else has.
//!
//! A tool's crate has `options.rs` with `pub fn page(poe2: bool) -> Page`, and one line
//! in crates/app/src/features.rs. How to write one: ../../SHARED.md, "A tool's settings".
//!
//! A change is one edit of the settings as they are at that moment. Nothing here, and
//! nothing a page can say, saves a copy of them.
mod place;
#[cfg(test)]
mod tests;

pub use place::{Around, Doc, Docs, Place, See, Which, all, app, at_tool, by, change, entry as entry_of, fact, look, tool, tool_field};

use gpui::{AnyElement, App, Entity, SharedString, Window};
use serde_json::Value;
use std::rc::Rc;
use woke_ui::parts::popup::Popups;

/// The settings of one tool, or a part of a page of the app's own.
#[derive(Default)]
pub struct Page {
    /** Its `wmType`; empty: the page is of no tool. */ pub kind: &'static str,
    pub parts: Vec<Part>,
    /// What today's page fills in as it opens, in all of the settings: an old form made new, a game's own list.
    pub opens: Option<Rc<dyn Fn(&mut Value, i64, bool)>>,
    /// Asked of the app as the page opens; each answer stands in the facts, under `asked` and that name.
    pub asks: Vec<(&'static str, Value)>,
}
/// Rows under one heading.
#[derive(Default)]
pub struct Part {
    pub title: SharedString,
    pub hint: SharedString,
    pub rows: Vec<Row>,
    /** So many beside each other, for many small ones: a name and its box. 0: one per line. */ pub columns: u8,
    /** Its heading alone, until it's clicked. */ pub folded: bool,
    /** Where it's kept that it was unfolded. */ pub open_at: Option<Place>,
    /** Over the switches of its rows, when each has several. */ pub heads: &'static [&'static str],
    pub when: Option<When>,
    pub dress: Dress,
    pub tab: Option<Tab>,
    /** Before its heading. */ pub sign: Option<char>,
}
/// One of several alike, side by side: all of them take the place of the first, one is seen at a time.
pub struct Tab {
    pub name: SharedString,
    /// What a row is: over their names.
    pub what: SharedString,
    /// The one it opens on.
    pub first: When,
}
/// How the rows of a part are drawn, where they aren't a setting per line.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Dress {
    #[default]
    Rows,
    /// The tools, under a carved bar: the switch first, its name and a line about it, what it costs or does at the end.
    Tools,
    /// Many alike, close together: a name and a word about it, the control at the end, a line under each.
    Close,
    /// Names that open a page: a line about each under it, the status in a box at the end.
    Links,
    /// One line of its own: the words at the start, the control at the end.
    Line,
    /// How it is now, after a light of the row's colour; a switch and its name at the end.
    Light,
}
impl Page {
    pub fn new(kind: &'static str) -> Page { Page { kind, ..Page::default() } }
    /// The next heading and what is under it.
    pub fn part(mut self, title: impl Into<SharedString>, rows: Vec<Row>) -> Page { self.parts.push(Part { title: title.into(), rows, ..Part::default() }); self }
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Page { if let Some(p) = self.parts.last_mut() { p.hint = hint.into() } self }
    pub fn sign(mut self, sign: char) -> Page { if let Some(p) = self.parts.last_mut() { p.sign = Some(sign) } self }
    pub fn columns(mut self, n: u8) -> Page { if let Some(p) = self.parts.last_mut() { p.columns = n } self }
    pub fn folded(mut self) -> Page { if let Some(p) = self.parts.last_mut() { p.folded = true } self }
    /// Folded, until `at` says it's open.
    pub fn folded_at(mut self, at: Place) -> Page { if let Some(p) = self.parts.last_mut() { p.folded = true; p.open_at = Some(at) } self }
    pub fn heads(mut self, heads: &'static [&'static str]) -> Page { if let Some(p) = self.parts.last_mut() { p.heads = heads } self }
    /// See `Tab`. Its rows' words under the name stand in a column of their own, in the row's colour.
    pub fn tab(mut self, name: impl Into<SharedString>, what: impl Into<SharedString>, first: impl Fn(&See) -> bool + 'static) -> Page { if let Some(p) = self.parts.last_mut() { p.tab = Some(Tab { name: name.into(), what: what.into(), first: Rc::new(first) }) } self }
    pub fn dress(mut self, dress: Dress) -> Page { if let Some(p) = self.parts.last_mut() { p.dress = dress } self }
    /// All of it is only there then.
    pub fn when(mut self, f: impl Fn(&See) -> bool + 'static) -> Page { if let Some(p) = self.parts.last_mut() { p.when = Some(Rc::new(f)) } self }
    pub fn ask(mut self, op: &'static str, args: Value) -> Page { self.asks.push((op, args)); self }
    /// See `opens`: the settings, the tool's number and whether it's PoE 2. It changes nothing once it did.
    pub fn opens(mut self, f: impl Fn(&mut Value, i64, bool) + 'static) -> Page { self.opens = Some(Rc::new(f)); self }
    pub fn rows(&self) -> impl Iterator<Item = &Row> { self.parts.iter().flat_map(|p| &p.rows) }
}

pub type When = Rc<dyn Fn(&See) -> bool>;
pub type Words = Rc<dyn Fn(&See) -> String>;
/// A picture of one of them.
pub type Picture = Rc<dyn Fn(&Value, &See, &mut App) -> AnyElement>;
/// Values to pick from, with their names, as they are now.
pub type Picks = Rc<dyn Fn(&See) -> Vec<(Value, SharedString)>>;

#[derive(Clone)]
pub struct Row {
    /// Unique on its page, and never changed: tests and links go by it.
    pub id: SharedString,
    pub label: SharedString,
    /// Behind the "?".
    pub hint: SharedString,
    /// The same, as it is now.
    pub tells: Option<Words>,
    /// Under the label instead.
    pub shown: Option<Words>,
    /// More words the search finds it by.
    pub words: &'static str,
    /// It works from the next start on.
    pub restart: bool,
    /// The control goes under the label, as wide as the page.
    pub wide: bool,
    /// Not there otherwise.
    pub when: Option<When>,
    /// There, but greyed.
    pub off: Option<When>,
    pub control: Control,
    /// What it is when nobody changed it. None: it has no mark to go back.
    pub first: Option<Value>,
    /// Says itself whether it was changed; going back takes the setting out.
    pub own: Option<When>,
    /// Beside the control: "Ready", "1.330.47".
    pub status: Option<Words>,
    /// A number before it.
    pub before: Option<Words>,
    /// After it.
    pub beside: Vec<Button>,
    /// Asked before it's turned on: the question, and what to know.
    pub sure: Option<(SharedString, SharedString)>,
    /// The status in a box of that colour.
    pub tag: Option<Rc<dyn Fn(&See) -> gpui::Rgba>>,
    /// A heading over it; in a part of `Dress::Tools` it and those after it are plain rows.
    pub over: SharedString,
    /// Before the words of each choice of a `Pick`.
    pub signs: &'static [char],
    /// A picture before the label, and the colour of the line at its left.
    pub art: Option<(Option<SharedString>, Option<gpui::Rgba>)>,
    /// A sign there instead.
    pub sign: Option<char>,
}

#[derive(Clone)]
pub enum Control {
    Switch(Place),
    /// One under each of the part's `heads`; the second of a pair is greyed then.
    Switches(Vec<(Place, Option<When>)>),
    /// One of a few, side by side when they are short, else in a dropdown.
    Pick { at: Place, picks: Picks, side: bool },
    /// One of a few, each with its picture beside its name. `columns`: so many next to each other, 0 as they fit. `says`: a quiet line under the name.
    Cards { at: Place, picks: Picks, picture: Picture, columns: u16, says: Option<Rc<dyn Fn(&Value) -> SharedString>> },
    /// One of many in a row of chips. `own`: a last chip to type one that isn't there: its name, what it looks like, what it's for.
    Chips { at: Place, picks: Picks, own: Option<[&'static str; 3]> },
    /// Several of a few: a list of values.
    Many { at: Place, picks: Picks },
    Slider { at: Place, from: f64, to: f64, step: f64, unit: &'static str, /** Only once it's let go: it moves what is under the mouse. */ late: bool },
    Number { at: Place, from: f64, to: f64, unit: Unit, /** An emptied box takes the setting out; otherwise the last number stays. */ clears: bool, placeholder: SharedString },
    Text { at: Place, placeholder: SharedString, /** What stands there instead while it is empty, if that says something. */ stands: Option<Words>, /** What is wrong with it, if something is. */ wrong: Option<Rc<dyn Fn(&str) -> Option<String>>>, /** Handed over once it's left, or by Enter: half of it does harm. */ whole: bool },
    /// Several lines.
    Lines { at: Place, placeholder: SharedString },
    /// A folder, or a file with one of these endings.
    Path { at: Place, file: Option<&'static [&'static str]>, placeholder: SharedString, /** Said of an empty one. */ empty: &'static str },
    Key { at: Place, /** It can't be taken off. */ keep: bool, /** Ctrl or Alt held beside it, picked apart. */ held: Option<Place> },
    Colour(Place),
    Buttons(Vec<Button>),
    /// Only words.
    Note,
    /// Much text to read or copy, as it is now, in a box of its own.
    Block(Words),
    List(Rc<List>),
    /// What no other fits: a grid, a table. `See` is as it's drawn; changes go by `Hands`.
    Own(Rc<dyn Fn(&See, &Hands, &mut Window, &mut App) -> AnyElement>),
}
/// Behind a number: "div", or whatever prices read in now.
#[derive(Clone)]
pub enum Unit { Is(&'static str), Now(Words) }

/// What a click does.
#[derive(Clone)]
pub enum Do {
    /// Changes that document, as it is then.
    Change(Doc, Rc<dyn Fn(&mut Value, &Around)>),
    /// Another page of Settings.
    Page(&'static str),
    /// Opens a tool's window.
    Tool(&'static str),
    /// The same on a tab of it, at something there.
    At(&'static str, &'static str, &'static str),
    Link(SharedString),
    /// Asks the app for something (`Setup::answer` and the like). The answer stands in the facts, under `asked` and that name.
    Ask(&'static str, Value),
    /// Something of the tool's own.
    Run(Rc<dyn Fn(&mut Window, &mut App)>),
}
#[derive(Clone)]
pub struct Button { pub words: SharedString, pub act: Do, /** It asks once more, with these words. */ pub sure: Option<SharedString>, pub when: Option<When>, pub off: Option<When>, /** The one to press. */ pub main: bool, /** Before its words, or alone. */ pub sign: Option<char>, /** Words that light up, without a plate. */ pub quiet: bool, /** On hover. */ pub says: SharedString }
pub fn button(words: impl Into<SharedString>, act: Do) -> Button { Button { words: words.into(), act, sure: None, when: None, off: None, main: false, sign: None, quiet: false, says: "".into() } }
impl Button {
    pub fn main(mut self) -> Button { self.main = true; self }
    pub fn sign(mut self, sign: char) -> Button { self.sign = Some(sign); self }
    pub fn quiet(mut self) -> Button { self.quiet = true; self }
    pub fn says(mut self, words: impl Into<SharedString>) -> Button { self.says = words.into(); self }
    pub fn sure(mut self, words: impl Into<SharedString>) -> Button { self.sure = Some(words.into()); self }
    pub fn when(mut self, f: impl Fn(&See) -> bool + 'static) -> Button { self.when = Some(Rc::new(f)); self }
    pub fn off(mut self, f: impl Fn(&See) -> bool + 'static) -> Button { self.off = Some(Rc::new(f)); self }
}

/// Entries the player adds, orders and takes out.
pub struct List {
    pub at: Place,
    /// "Add a search".
    pub add: SharedString,
    /// A new one, among those there. Without it none can be added.
    pub new: Option<Rc<dyn Fn(&[Value], &See) -> Value>>,
    /// What an entry is called while it's folded.
    pub name: Rc<dyn Fn(&Value) -> String>,
    /// Its settings. `At` names a place in that entry.
    pub rows: Rc<dyn Fn(&At) -> Vec<Row>>,
    /// Beside putting it in the list, and beside taking it out: the list's document, and the entry.
    pub came: Option<Rc<dyn Fn(&mut Value, &Value)>>,
    pub gone: Option<Rc<dyn Fn(&mut Value, &Value)>>,
    /// To the clipboard, and from it.
    pub share: Option<Share>,
    pub ordered: bool,
}
impl List {
    /// `rows`: an entry's settings.
    pub fn new(at: Place, name: impl Fn(&Value) -> String + 'static, rows: impl Fn(&At) -> Vec<Row> + 'static) -> List {
        List { at: at.or(Value::Array(vec![])), add: "".into(), new: None, name: Rc::new(name), rows: Rc::new(rows), came: None, gone: None, share: None, ordered: false }
    }
    pub fn add(mut self, words: impl Into<SharedString>, new: impl Fn(&[Value], &See) -> Value + 'static) -> List { self.add = words.into(); self.new = Some(Rc::new(new)); self }
    pub fn came(mut self, f: impl Fn(&mut Value, &Value) + 'static) -> List { self.came = Some(Rc::new(f)); self }
    pub fn gone(mut self, f: impl Fn(&mut Value, &Value) + 'static) -> List { self.gone = Some(Rc::new(f)); self }
    /// By dragging.
    pub fn ordered(mut self) -> List { self.ordered = true; self }
    /// `out`: the text for the clipboard. `back`: the new entries in a pasted one, among those there.
    pub fn share(mut self, out: impl Fn(&[Value]) -> String + 'static, back: impl Fn(&str, &[Value], &See) -> Result<Vec<Value>, String> + 'static) -> List { self.share = Some(Share { out: Rc::new(out), back: Rc::new(back) }); self }
}
/// An entry's number or name, as text.
pub fn show_id(v: &Value) -> String { plain(v) }
/// The number after the last one: 1 in an empty list.
pub fn next_id(all: &[Value]) -> i64 { all.iter().filter_map(|e| e["id"].as_f64()).fold(0., f64::max) as i64 + 1 }
#[derive(Clone)]
pub struct Share {
    pub out: Rc<dyn Fn(&[Value]) -> String>,
    /// The new entries in a pasted text, among those there; or what is wrong with it.
    pub back: Rc<dyn Fn(&str, &[Value], &See) -> Result<Vec<Value>, String>>,
}
/// One entry of a list.
#[derive(Clone)]
pub struct At { list: Place, which: Which }
impl At {
    pub fn new(list: &Place, which: Which) -> At { At { list: list.clone(), which } }
    pub fn which(&self) -> Which { self.which }
    /// A field of it, in one of its own lists too.
    pub fn at(&self, field: Place) -> Place { place::in_list(&self.list, self.which, &field) }
    pub fn field(&self, name: &'static str) -> Place { self.at(tool(name)) }
}

/// What a row that draws itself changes things with. The window gives it.
#[derive(Clone)]
pub struct Hands {
    pub popups: Entity<Popups>,
    /// Writes one setting. The words are what Undo calls it.
    pub set: Rc<dyn Fn(&Place, Value, &str, &mut Window, &mut App)>,
    pub act: Rc<dyn Fn(Do, &str, &mut Window, &mut App)>,
}

// ---- rows ----

fn row(id: impl Into<SharedString>, label: impl Into<SharedString>, control: Control) -> Row {
    Row { id: id.into(), label: label.into(), hint: "".into(), tells: None, shown: None, words: "", restart: false, wide: false, when: None, off: None, control, first: None, own: None, status: None, before: None, beside: vec![], sure: None, tag: None, over: "".into(), signs: &[], art: None, sign: None }
}
/// Names for fixed values.
pub fn picks(all: &'static [(&'static str, &'static str)]) -> Picks { Rc::new(move |_| all.iter().map(|(v, n)| (Value::from(*v), SharedString::from(*n))).collect()) }
pub fn numbers(all: &'static [(i64, &'static str)]) -> Picks { Rc::new(move |_| all.iter().map(|(v, n)| (Value::from(*v), SharedString::from(*n))).collect()) }

impl Row {
    /// `first`: how it stands before anyone touches it.
    pub fn switch(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, first: bool) -> Row { Row { first: Some(first.into()), ..row(id, label, Control::Switch(at.or(first))) } }
    /// Side by side; `drop` makes it a dropdown.
    pub fn pick(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, first: impl Into<Value>, picks: Picks) -> Row {
        let first = first.into();
        Row { first: Some(first.clone()), ..row(id, label, Control::Pick { at: at.or(first), picks, side: true }) }
    }
    pub fn switches(id: impl Into<SharedString>, label: impl Into<SharedString>, all: Vec<(Place, Option<When>)>) -> Row { row(id, label, Control::Switches(all)) }
    pub fn cards(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, picks: Picks, picture: impl Fn(&Value, &See, &mut App) -> AnyElement + 'static) -> Row { Row { wide: true, ..row(id, label, Control::Cards { at, picks, picture: Rc::new(picture), columns: 0, says: None }) } }
    pub fn chips(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, picks: Picks) -> Row { Row { wide: true, ..row(id, label, Control::Chips { at, picks, own: None }) } }
    pub fn block(id: impl Into<SharedString>, label: impl Into<SharedString>, words: impl Fn(&See) -> String + 'static) -> Row { Row { wide: true, ..row(id, label, Control::Block(Rc::new(words))) } }
    pub fn many(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, picks: Picks) -> Row { row(id, label, Control::Many { at, picks }) }
    pub fn slider(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, first: f64, (from, to, step): (f64, f64, f64), unit: &'static str) -> Row {
        Row { first: Some(num(first)), ..row(id, label, Control::Slider { at: at.or(num(first)), from, to, step, unit, late: false }) }
    }
    pub fn number(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, first: f64, (from, to): (f64, f64), unit: &'static str) -> Row {
        Row { first: Some(num(first)), ..row(id, label, Control::Number { at: at.or(num(first)), from, to, unit: Unit::Is(unit), clears: false, placeholder: "".into() }) }
    }
    pub fn text(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, placeholder: impl Into<SharedString>) -> Row { row(id, label, Control::Text { at: at.or(""), placeholder: placeholder.into(), stands: None, wrong: None, whole: false }) }
    pub fn lines(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, placeholder: impl Into<SharedString>) -> Row { Row { wide: true, ..row(id, label, Control::Lines { at: at.or(""), placeholder: placeholder.into() }) } }
    pub fn folder(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, placeholder: impl Into<SharedString>, empty: &'static str) -> Row { Row { wide: true, ..row(id, label, Control::Path { at, file: None, placeholder: placeholder.into(), empty }) } }
    pub fn file(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place, endings: &'static [&'static str], placeholder: impl Into<SharedString>, empty: &'static str) -> Row { Row { wide: true, ..row(id, label, Control::Path { at, file: Some(endings), placeholder: placeholder.into(), empty }) } }
    /// A tool's own keys are already on its page: they come from the settings' list of tools
    /// (crates/settings, `ToolKey`). Only for a key that list hasn't.
    pub fn key(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place) -> Row { row(id, label, Control::Key { at: at.nulls(), keep: false, held: None }) }
    pub fn colour(id: impl Into<SharedString>, label: impl Into<SharedString>, at: Place) -> Row { row(id, label, Control::Colour(at)) }
    pub fn buttons(id: impl Into<SharedString>, label: impl Into<SharedString>, all: Vec<Button>) -> Row { row(id, label, Control::Buttons(all)) }
    pub fn note(id: impl Into<SharedString>, words: impl Into<SharedString>) -> Row { row(id, words, Control::Note) }
    pub fn list(id: impl Into<SharedString>, label: impl Into<SharedString>, list: List) -> Row { Row { wide: true, ..row(id, label, Control::List(Rc::new(list))) } }
    pub fn own(id: impl Into<SharedString>, label: impl Into<SharedString>, draw: impl Fn(&See, &Hands, &mut Window, &mut App) -> AnyElement + 'static) -> Row { Row { wide: true, ..row(id, label, Control::Own(Rc::new(draw))) } }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Row { self.hint = hint.into(); self }
    pub fn tells(mut self, words: impl Fn(&See) -> String + 'static) -> Row { self.tells = Some(Rc::new(words)); self }
    /// Of cards.
    pub fn grid(mut self, n: u16) -> Row { if let Control::Cards { columns, .. } = &mut self.control { *columns = n } self }
    pub fn each(mut self, f: impl Fn(&Value) -> SharedString + 'static) -> Row { if let Control::Cards { says, .. } = &mut self.control { *says = Some(Rc::new(f)) } self }
    pub fn shown(mut self, words: impl Fn(&See) -> String + 'static) -> Row { self.shown = Some(Rc::new(words)); self.tells = None; self }
    pub fn words(mut self, words: &'static str) -> Row { self.words = words; self }
    pub fn status(mut self, words: impl Fn(&See) -> String + 'static) -> Row { self.status = Some(Rc::new(words)); self }
    pub fn before(mut self, words: impl Fn(&See) -> String + 'static) -> Row { self.before = Some(Rc::new(words)); self }
    pub fn tag(mut self, ink: impl Fn(&See) -> gpui::Rgba + 'static) -> Row { self.tag = Some(Rc::new(ink)); self }
    pub fn over(mut self, title: impl Into<SharedString>) -> Row { self.over = title.into(); self }
    pub fn signs(mut self, signs: &'static [char]) -> Row { self.signs = signs; self }
    pub fn art(mut self, picture: Option<SharedString>, line: Option<gpui::Rgba>) -> Row { self.art = Some((picture, line)); self }
    pub fn sign(mut self, sign: char) -> Row { self.sign = Some(sign); self }
    pub fn beside(mut self, b: Button) -> Row { self.beside.push(b); self }
    pub fn sure(mut self, question: impl Into<SharedString>, know: impl Into<SharedString>) -> Row { self.sure = Some((question.into(), know.into())); self }
    /// Of chips: see `Control::Chips`.
    pub fn typed(mut self, name: &'static str, like: &'static str, what: &'static str) -> Row { if let Control::Chips { own, .. } = &mut self.control { *own = Some([name, like, what]) } self }
    pub fn restart(mut self) -> Row { self.restart = true; self }
    pub fn wide(mut self) -> Row { self.wide = true; self }
    /// The control beside its words after all.
    pub fn beside_words(mut self) -> Row { self.wide = false; self }
    pub fn when(mut self, f: impl Fn(&See) -> bool + 'static) -> Row { self.when = Some(Rc::new(f)); self }
    pub fn off(mut self, f: impl Fn(&See) -> bool + 'static) -> Row { self.off = Some(Rc::new(f)); self }
    pub fn no_reset(mut self) -> Row { self.first = None; self }
    /// For one whose first value isn't fixed. `changed`: the player has their own.
    pub fn back(mut self, changed: impl Fn(&See) -> bool + 'static) -> Row { self.own = Some(Rc::new(changed)); self }
    pub fn first(mut self, v: impl Into<Value>) -> Row { self.first = Some(v.into()); self }
    /// A choice in a dropdown.
    pub fn drop(mut self) -> Row { if let Control::Pick { side, .. } = &mut self.control { *side = false } self }
    /// A slider that acts once it's let go.
    pub fn late(mut self) -> Row { if let Control::Slider { late, .. } = &mut self.control { *late = true } self }
    /// A number that may be left empty.
    pub fn clears(mut self, placeholder: impl Into<SharedString>) -> Row {
        if let Control::Number { clears, placeholder: p, at, .. } = &mut self.control { *clears = true; *p = placeholder.into(); *at = at.clone().or(Value::Null) }
        self.first = None;
        self
    }
    pub fn unit(mut self, words: impl Fn(&See) -> String + 'static) -> Row { if let Control::Number { unit, .. } = &mut self.control { *unit = Unit::Now(Rc::new(words)) } self }
    /// Half of it, as it's typed, would be acted on: it counts once it's left, or by Enter.
    pub fn whole(mut self) -> Row { if let Control::Text { whole, .. } = &mut self.control { *whole = true } self }
    /// What counts while it is empty, in its place.
    pub fn stands(mut self, f: impl Fn(&See) -> String + 'static) -> Row { if let Control::Text { stands, .. } = &mut self.control { *stands = Some(Rc::new(f)) } self }
    pub fn wrong(mut self, f: impl Fn(&str) -> Option<String> + 'static) -> Row { if let Control::Text { wrong, .. } = &mut self.control { *wrong = Some(Rc::new(f)) } self }
    pub fn keep(mut self) -> Row { if let Control::Key { keep, .. } = &mut self.control { *keep = true } self }
    pub fn held(mut self, by: Place) -> Row { if let Control::Key { held, .. } = &mut self.control { *held = Some(by) } self }

    pub fn here(&self, see: &See) -> bool { self.when.as_ref().is_none_or(|f| f(see)) }
    /// The one setting it changes, if it is about one.
    pub fn at(&self) -> Option<&Place> {
        match &self.control {
            Control::Switch(at) | Control::Colour(at) => Some(at),
            Control::Pick { at, .. } | Control::Cards { at, .. } | Control::Chips { at, .. } | Control::Many { at, .. } | Control::Slider { at, .. } | Control::Number { at, .. } | Control::Text { at, .. } | Control::Lines { at, .. } | Control::Path { at, .. } | Control::Key { at, .. } => Some(at),
            Control::List(l) => Some(&l.at),
            Control::Switches(_) | Control::Buttons(_) | Control::Note | Control::Block(_) | Control::Own(_) => None,
        }
    }
    /// What to write to have it as it was before, when it isn't that now.
    pub fn changed(&self, see: &See) -> Option<Value> {
        if let Some(own) = &self.own { return own(see).then_some(Value::Null) }
        let first = self.first.as_ref()?;
        (!same(&see.get(self.at()?), first)).then(|| first.clone())
    }
    /// What the search shows beside it: "On", "30 seconds", "Alt + M".
    pub fn says(&self, v: &Value, see: &See) -> String {
        let named = |picks: &Picks, v: &Value| picks(see).into_iter().find(|p| same(&p.0, v)).map(|p| p.1.to_string());
        match &self.control {
            Control::Switch(_) => if *v == true { "On" } else { "Off" }.into(),
            Control::Pick { picks, .. } | Control::Cards { picks, .. } => named(picks, v).unwrap_or_default(),
            Control::Chips { picks, .. } => named(picks, v).unwrap_or_else(|| plain(v)),
            Control::Many { picks, .. } => v.as_array().into_iter().flatten().filter_map(|v| named(picks, v)).collect::<Vec<_>>().join(", "),
            Control::Slider { unit, .. } => format!("{}{unit}", v.as_f64().map_or(String::new(), |n| num((n + 0.5).floor()).to_string())),
            Control::Number { unit, .. } => match unit { _ if v.is_null() => String::new(), Unit::Is("") => plain(v), Unit::Is(u) => format!("{} {u}", plain(v)), Unit::Now(u) => format!("{} {}", plain(v), u(see)) },
            Control::Key { held, .. } => match (plain(v), held) { (k, Some(h)) if !k.is_empty() => format!("{} + {k}", plain(&see.get(h))), (k, _) => k },
            Control::Text { .. } | Control::Path { .. } | Control::Colour(_) => plain(v),
            Control::List(_) => v.as_array().map_or(String::new(), |l| l.len().to_string()),
            Control::Lines { .. } | Control::Switches(_) | Control::Buttons(_) | Control::Note | Control::Block(_) | Control::Own(_) => String::new(),
        }
    }
}
/// A whole number is written as one, as today's page writes it.
pub fn num(n: f64) -> Value { if n.fract() == 0. && n.abs() < 1e15 { Value::from(n as i64) } else { Value::from(n) } }
/// 5 and 5.0 are one number.
pub fn same(a: &Value, b: &Value) -> bool { match (a.as_f64(), b.as_f64()) { (Some(a), Some(b)) => a == b, _ => a == b } }
fn plain(v: &Value) -> String { match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Number(n) => n.as_f64().map(woke_ui::text_input::show_number).unwrap_or_default(), v => v.to_string() } }
