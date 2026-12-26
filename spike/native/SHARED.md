# How a tool is built here

For everyone who moves one of today's web windows into the native app. One
shape for all of them, so a port is its own logic and its own look and nothing
else. If something you need is missing here, ask for it (thread "Review and
clean up native code"); don't make a copy in your crate.

A tool has three parts, and each knows only the one above it:

| Part | Where | Knows | Runs |
|---|---|---|---|
| Rules | `crates/<tool>/src`, plain functions and types | nothing of the app | anywhere, tested against today's code |
| Feature | the same crate, `impl Feature` | the rules, `Cx` | on its own thread, with no window open and no game |
| Window, dock card | the same crate, `src/ui/` | the feature's `State` and its `Do`s | on the window's thread, draws only |

One crate for each group of tools (`crates/trades`, `crates/sessions`,
`crates/campaign`). `crates/app` only names them in its list.

## 1. The feature (crates/feature: ready)

`crates/feature/src/lib.rs` is the whole contract, `tests/feature.rs` shows it
at work. In short:

```rust
impl Feature for Trades {
    const KINDS: &'static [&'static str] = &["woke-trade"];
    type State = Shown;          // what is drawn
    type Do = Do;                // what a click asks for
    fn state(&self) -> Shown;
    fn start(&mut self, cx)      // reads its files, before the first line
    fn act(&mut self, what: Do, cx)
    fn back_to(&self, cx) -> Option<i64>   // from when on it wants old lines
    fn log(&mut self, log: Log, cx)        // Log::Back once, then Log::Live
    // played, settings, key, sent, told, tick, docs, stop
}
```

- **It owns its data.** Window, card and hotkey are views of it: they read
  `handle.state()` and call `handle.act(Do::..)`. No state is kept in a window
  but what is about the window itself (scroll, an open fold, a half-typed text).
- **One for the whole run of the app**, for both games. `played(was, cx)` says
  the game or league changed: save what is `was`'s, turn to the new one's.
- **Log lines** (`Line { text, at, said }`) are parsed once, for everybody:
  `said` is `zone::Said`. `zone::Zone` keeps where you are. `at` is the time
  written on a line read back, and the arrival of a live one. A line comes once.
- **Time**: `cx.tick_in(..)` once each time you want it. No tick asked for, no
  work done. Never a loop or a sleep.
- **Files**: `Doc<T>` for a small kept document (woke-docs): read strictly, never
  written over when it couldn't be read, tried again after a minute, changes
  made meanwhile go on top. Name each in `docs()`. Lists of records
  (`trades-add`, `sessions-save`) through `cx.ask_later(Lane::Files, ..)`: in
  order, away from the thread, the error comes back to `then`. What asks a site:
  `Lane::Aside`.
- **Which game's file** a request is about is the game played as it was asked,
  however late its turn comes. In `played` that is the new one: what is left to
  save of the last game goes through `cx.ask_later_in(was.game, ..)`. An answer
  may come when another game or league is played: `then` checks that.
- **Prices**: `cx.prices()` is poe.ninja's book for the league played now, the
  one the price check has: `worth("Divine Orb")` in chaos, `woke_net::prices::worth::Worth` for a
  price with the trade site's tag (every orb of both games, never a table of your own), `find`, `by_name`,
  `rates`. `prices(cx)` says there are new ones. Ask poe.ninja for nothing the
  book has.
- **A line's own time** is `line.written`, the same when it's read back after a
  restart; `line.at` is for clocks.
- **Hotkeys** come to the tool that has the number in their name, whatever the
  name begins with.
- **A key and the overlay**: in `key`, `cx.overlay_up()` says whether the overlay
  was open at the press. `const ONLY_LISTENS: bool = true` is for a feature beside
  another of the same tool (a recorder): it never gets the tool's keys.
- **The game's data**: `cx.data_root()` is the folder with the newest there is.
  `told` hears `topics::DATA` when it's another, and `played` when the game is. Tables read from it belong to it: read them again then, and never keep that one failed to read (tooltips' own: `crates/panel/src/tables.rs`).
- **A copied item**: `topics::ITEM`, `{ "text", "position": { "x", "y" } }`, in real
  pixels from the corner of the game's window.
- **Settings**: `cx.tool(kind)` reads, `cx.change_tool(kind, |w| w["x"] = ..)`
  changes. The change is made on the settings of that moment, under one lock, and
  every window hears of it. Set only the keys you mean. Never keep a copy and
  put it back.
- **A tool that is there twice.** Until December a player could add any tool several
  times, and settings from then still have them. When what yours shows is kept in its
  entry (a list, a watchlist, filters), set `const OWN_COPY: bool = true` and make its
  window with `h.of(at.id)` (see `app/src/features.rs`). Each entry then has a feature
  of its own: `cx.tool`, `cx.change_tool`, `cx.open` and the hotkeys are its own entry's,
  with nothing more to do. In `cx.change` take `cx.tool_in(settings, KIND)`, never a search
  by `wmType`. Leave it off for one that writes files or counts what happens in the game:
  two would write it twice. Its icon in the dock is the first's. A page of `site::led_by` is
  each one's own too.
- **Caches and prices** are kept by `Played::key()` (game and league), so one
  league's never show in another.
- **Chat**: `cx.chat(text)` gives a number, `sent(number, how, cx)` says what
  became of it.
- **Never log** what a player typed, copied or was sent.

Test a feature with a made-up `App`, as `tests/feature.rs` does, and its rules
against today's code on the same log. Both games.

## 2. The window (crates/window: ready and connected)

`crates/window/src/lib.rs` is the whole contract:

```rust
impl EventEmitter<Say> for TradesWindow {}
impl Focusable for TradesWindow { .. }
impl Body for TradesWindow {
    const KIND: &'static str = "woke-trade";
    fn spec(poe2: bool) -> Spec { Spec { title: "Trades", picture: Some("/images/chaos.png"), width: 460., tall: Tall::Fits(0.75), least: (340., 240.) } }
    fn first(poe2: bool) -> Value { json!({ "wmTitle": "", "hotkey": .., .. }) } // what its entry starts with (its widget.ts)
    fn head(&mut self, w, cx) -> Head { Head { hotkey, lights, updated, busy, keys, buttons, title } }  // asked for on every draw
    fn go(&mut self, to: &Value, w, cx) {}        // opened at a place: { "tab", "spot", .. }
    fn shown(&mut self, on: bool, cx) {}          // in sight, or gone
    fn up(&mut self, on: bool, cx) {}             // the same, but minimized still counts
    fn back_out(&mut self, w, cx) -> bool { false } // Escape, after open menus
    fn key(&mut self, e, w, cx) -> bool { false }   // a key nobody in the window took
    fn search_box(&self) -> Option<Entity<Field>> { None } // where "/" goes
}
```

- **You draw what is under the title bar**: a column that fills its room,
  `div().flex().flex_col().flex_1().min_h_0()`, tabs and tools at the top, what
  scrolls in the middle, a foot below. Ground, edge and text colour are there.
- **`At` comes with a new body**: `id` (the number of its entry in the settings:
  a player can have a tool twice), `poe2`, and `popups`, in which every menu and
  list of yours opens (`parts::popup`, `parts::choose`). The frame draws them.
  `data` has the game's items and mods: `at.data.now()` on every draw, none
  until they are read.
- **`first` replaces what the page did when a tool was first shown** (`fillTool`):
  a new entry gets all of it, an older one what it lacks. A key taken off stays off.
  That is done each time settings come in, from a page, an import or another window, not
  only at the start (`fill_entries`), so a window never meets an entry without them.
  Three things it doesn't do, and your feature does as it reads its settings: a switch
  an older entry lacks isn't written (`tool["x"] != false` if it is on unless turned
  off); only the entry's own keys are filled, not what is inside a list, a profile or
  `poe2`; and nothing old is rewritten. Read the old form too, in `settings()`, which is
  called each time as well, and write the new one with the player's next change. Never
  fill or convert from a window's `new`: it runs once, and other settings may follow.
- **`closed`** says it was shut and not only out of sight: let go there of what only an open window
  needs, a site above all. Never go by `wmWants` in the settings: that is the overlay's, and says
  "hide" for one that is alone even while it's open.
- **`cx.emit(Say::..)`** closes it (`Away`: for a page in the browser or another tool, so the overlay stays), makes it small, gives the game the keyboard,
  or puts a note at its foot; with an Undo that Ctrl + Z does too.
- A note (`Say::Note`) goes on over the game, with its Undo, when its window is shut or the overlay goes: its Undo must work with the window gone.
- The frame is not yours: title, crest, buttons, double-click, right-click menu
  (a row with a menu of its own stops the event), moving, eight edges, the
  anchor, which window is in front, fade, zoom, Tab, "/".
- Its place, size and whether it's minimized or open stay where today's app has
  them (`anchor`, `wokeSizes.main`, `wokeMinimized`, `wmWants` of the entry), so
  a player's windows are where they left them.
- It's made when it first opens, stays for a minute after it was closed, and is
  then let go. So nothing may depend on it: that is the feature's.
- Following a feature: `woke_window::follow(&handle, cx)` in `new`; it draws anew
  when the state changed.
- Opening: `cx.open(kind, to)` from a feature; a card, a hotkey, Ctrl + Space and
  What's new all end in the same call. The player's own hotkey for a tool opens
  and shuts it. `to` has today's names from `tab-bar/goto-targets.ts`.
- **A tool is ours or the page's, never both**: its line in
  `crates/app/src/features.rs` (`windows.add(|at, w, cx| TradesWindow::new(..))`)
  makes the page stop that tool: its component isn't even made. What the page does
  for it elsewhere (a recorder in the background) stops by `drawnNatively(kind)`,
  which you put there.
- **To check it**: `crates/window/examples/stage/mod.rs` runs your real window on Linux
  with no display, in both games' looks: clicks, drags, keys, and pictures of it. Use it
  from an example of your own (`#[path = "../../window/examples/stage/mod.rs"] mod stage;`,
  as `crates/window/examples/window.rs` does). Every port has one. `cargo test` doesn't run them:
  `python3 tools/windows_worked.py` does, all of them in both games, or the ones you name.
- **`const ALONE: bool = true`** is for a card that is looked at and gone (the map check): while it's open
  no other tool is drawn, nor covers anything, neither the loot filter nor a pinned check nor a page's
  window, and opening any other tool shuts it. The others aren't shut; `shown` tells them.
  It has no minimize button, unless it says `const FOLDS: bool = true` (the map card). The settings never open it by themselves (a start, a change of game): only
  `cx.open` and its key do.
- **Buttons under the frame**, on no ground (the map card's "Map mods" and "Close"): `Body::row_under`. Their
  height counts as the window's, and they go while it's minimized.
- **`const PIN: bool = true`** puts the pin in the title bar (Craft): pinned it stays on the screen while
  you play, clicks going through it to the game, and `shown` stays on; not pinned it shuts when the
  overlay goes. The window writes `pinned` and the `hide-on-blur` flag into your entry; you draw nothing.
- **A window that shuts when the overlay goes** without a pin (`first` has `"wmFlags": ["hide-on-blur"]`)
  needs nothing more. The X of either kind also takes you back to the game.
- **The gear** goes to the tool's page in Settings. A tool whose window had none
  (`readonly` in its Widget.vue) says `const SETTINGS: bool = false`. The "?" is always
  there: `Head::keys` are the lines in it.

Controls are in `crates/ui/src/parts`: `popup` (menus), `choose` (dropdown,
segmented buttons, a box that suggests names, a number box: `number_box` hands over when it's left or on Enter, `number_or_none` with every letter), `search`, `slider`,
`number` (typed in place), `tick`, `spark` (a bare line, or `marked`: by time, with
moments and levels), `strip` (a stretch of time as blocks with marks), `tiles` (named
numbers: a grid of boxes, or a row of `cells`), `bars` (share, progress, pace, whisker), `chart`
(the one line chart, prices and levels: older lines behind, marks with words, dates under
it, a hover you write; `woke_panel::chart::patches` gives it the game's patches), `blocks`
(rows of bars made of blocks, with hover), `item` (an item by name: picture, tooltip, menu), `item_text` (a whisper's text to its
item), `price` (numbers with their coins), `zoomable` (a picture that fits or shows at its
real size), `draw` (the strokes under all lines), `fit` (draws once it knows its width), `help` (the "?"), `in_sight` (rows
made only when seen), `reach` (Tab and Enter), `bits` (icon button, quiet button,
switch, key caps), `carved` (`group(words, set)`, the bar over a group of rows, and `slot(size, lit, set)`,
the bag slot an icon sits in; what else is on them is a child), `price` (`price_text("6.9 div", 13., poe2)`, with the coins; a right-click on it adds "Prices in" to the menu
that opens, or opens it alone: nothing for you to do). `parts::look` has the colours. A new one is a file beside them. A picture of the
number ones: `cargo run -p woke-ui --example charts -- out/assets out.png`; of the chart,
blocks and picture, with the mouse on them: `--example controls -- out/assets <folder>`.

**Items by name** (`parts::item`), of the played game, swapped with it by the app:
`item::names(div().id(..), Named::new(name).kind(type).variant(v), &at.popups, || vec![..the row's own lines..])`
gives a row the game tooltip and the item's right-click menu; `item::art` is its
picture, `item::tipped` the tooltip alone. `kind` is poe.ninja's word
("UniqueArmour"), for where a list knows it, and
`.note(text)` puts your row's own lines under the tooltip's. `item::is(Is::Unique, name)` and
`item::bases(unique)` answer what a name is. What a menu did ("Watching X", with
Undo) shows at the window's foot by itself (`popup::Did`). With no data read yet
a name is plain and its menu has the row's own lines only.

**One item with its own mods** (a build's, a saved one): `item::whole(div().id(..), Whole { named, text, item }, &at.popups, || vec![])`
gives the full tooltip and a menu whose Price checks that very item. `text` is the item as the
game copies it, `item` as the trade site sends a listing's `item`. `item::whole_tip` is the
tooltip alone, `item::check(text, at, w, cx)` a button that opens the price check.
**A passive** has `.tooltip(passive::tip(poe2, Passive { name, stats, frame, note }))`.

### Another site in the window

`woke_window::site`. A page of another site (trade, a wiki) stands where you draw its
pane, moves and hides with it, and comes back by itself if its browser had to start
again. You never give it a place. pathofexile.com is shown with the player's login.

- `Site::new(KIND, cx)`, kept by the body; `site.update(cx, |s, cx| s.go(url, cx))`.
  Draw `bar(&site, buttons, cx)` (back, forward, load again, title, open in the browser)
  and under it `div().flex_1().min_h_0().child(pane(&site, cx))`. `cx.observe(&site, ..)`
  for a new title or load, `cx.subscribe` for `SiteEvent`.
- Tabs with a site each: one `Site` per tab, and only the picked one's pane is drawn.
  The others keep their pages a while, then load again where they were.
- A page that works with the window shut (a live search) goes by the feature's state:
  one line in `sites` of crates/app/src/features.rs,
  `site::led_by(&handle, wish, tell, cx)`. `wish` makes a `Wish { url, visit, reads }`
  of the state, `tell` makes what the feature does with an answer or the page's end. The
  window draws `site::of(KIND, cx)`.
- Next to a list, in a window that gets wider for it: `Body::beside` gives a `Beside` with
  the bar and the pane. The list keeps its width, the player's size for the page is kept
  apart (`wokeSizes.browser`, as today), and the window is moved when there's no room.
  `bar_as` is a bar with a title of your own.
- Something to ask before the player shuts it (changes that aren't saved): `Body::asks` says
  true and shows the question, and the body says `Say::Shut` itself once it's answered. The X,
  its menu, its key and its icon ask; the overlay going never does.
- A passive tree to move about in: `woke_builds::ui::board::Board`, fed by a `Map`
  (`Map::plain` for a tree with only points on it). One `paint::Kept` per window holds its
  pictures; let it go a while after the last tree went.
- Pages with no list or card beside them, in a window that also has a small card (Item info):
  `Body::page` says how wide and high while they show, in shares of the game's window, and the
  player's size for them is kept apart (`wokeSizes.item-lookup`, as today).
- A key of your tool with the keyboard on the page: `site.keys(vec!["Alt + W".into()], cx)`,
  and `SiteEvent::Key` says it was pressed. Escape is the app's by itself. `Tab::keys` shows a
  tab's key on it.
- `run` and `read` run scripts, seen or not. On pathofexile.com only those in
  `woke_pages::signed::SCRIPTS` run: a new one is added there, and reviewed.
- The page is a real browser over what we draw. Menus, tooltips, the window's notes and
  windows in front get a hole by themselves. Something of your own over a pane needs
  `.child(site::over())` in it.

## 3. The dock (ready)

An icon over the game with its card is a `woke_dock::play::Tool`. A tool of your crate
is handed in by one line in `crates/app/src/features.rs`, `icons`:

```rust
if let Some(h) = of.get::<Trades>() { to.add(&h, |h, game| Some(Box::new(TradesIcon(h))), cx) }
```

- `id` is one of `row::ORDER`. From then on the page's icon of that name counts for
  nothing, in both games. `make` runs again when the game changes, so nothing is kept in a
  tool that must last: a `Tool` only reads the feature's state (`h.state()`: none while it
  is off, so `Look::show` is false) and asks it (`h.act(..)`).
- `look` says what the icon shows, `card` draws under its title with `Ink` (`ink.px`,
  `row`, `button`, `chip`, `keys`, `wheel`, `help`: sized for a pinned card too).
- `changed` runs when the feature's state is another, and once when it's made: put up lines
  (`w.peek_as(id, key, text, ms)`, `w.unpeek`), or hold the card for a key (`w.hold(id)`,
  the same key lets go). Compare with what you had, so an old line doesn't come back.
- `held` hears that its card is held open, by a click or a key, or let go, whoever did it;
  `World::held` has it for `look` and `card`. `lines` hears which of its lines are still
  up: one the player closed, or whose time is over, is gone.
- The wheel over the icon (`Look::wheel`) or a card (`ink.steps`) comes as `act("wheel", "1")`,
  a click while you play (`Look::game_click`) as `"game-click"`, a part of the card under
  the name you gave it.

- An item's name in a card gets its tooltip and menu as in a window:
  `names(d, named, ink.popups(), more)`. The menu works while the game has the keyboard, and
  goes with its card. What a line did is said by the icon.
- A number typed on the card: `ink.box_of(name)` is the box when it's open, else draw the number with
  `ink.types(name, now)` as its click. What was typed comes once, as `act(name, text)`; the card stays meanwhile.
- `overlay(on)` hears the overlay open and shut. `PlayEvent::Overlay` opens it with nothing new.
- A summary that comes by itself while you play: `w.pop(id, ms)` puts it up, `Tool::pop` draws it (`Popped`:
  title, a small word beside it, the body), `w.unpop(id)` takes it away. One at a time, in the upper middle of the
  screen. It goes after `ms` (`f64::INFINITY`: when you take it down), stays while the mouse rests on it, and never takes the
  keyboard. A click dismisses it. Dragged, it says `act("pop-at", "x y")`, shares of the screen: keep them and give them back as `Popped::at`.
  Its corner resizes it: `act("pop-size", "wide tall")`, tall 0 for as high as what is in it; give it back as `Popped::size`.
  `Popped::cog` puts a cog in its title: what that offers is the tool's. A button in the body is `ink.does_there`, or the click takes the summary away too.
- A thin bar that stands over the game: `Tool::bar` says that it's up, where, and when it says something else by itself
  (`Bar`), `Tool::bar_body` draws what is on it. While you play, clicks go through it. With the overlay open it can be
  dragged: `act("bar-at", "x y")`.
- `PlayEvent::Settings` takes a page's name or a tool's kind ("woke-...").
- `w.note(id, text, undo)` says something by the icon, with Undo when `undo` names what
  `act` gets for it.

### Prices, and rows in the Ctrl + Space search

- Every price of the league is one list, `woke_net::prices::list::List`, from
  `book.list()`: read once for whoever holds it, so keep the `Arc` in your feature's state.
  `item.counted()` is the price to count with (one that looks fake at its usual price);
  `item.chaos` is what poe.ninja says. Don't read the book's rows into a list of your own.
- What the book lacks (how much is traded or listed, imbued gems, cluster jewels) is a page
  of poe.ninja's: `cx.ask_later(Lane::Aside, "ninja-overview", ..)`, see
  `crates/net/src/prices/overview.rs`. All share one request and one pause.
- "Try again" is `cx.prices_again()`: it asks for the price list now. In the pause after "too
  many requests" it asks nothing and says how long is left. A category's page that failed
  isn't kept, so asking for it again is all it takes; `{"wait":ms}` is the same pause.
- A feature with answers for the search implements `woke_search_rows::Offers`
  (`crates/search-rows`): plain cards, no window code. The line that hands it in
  (`searches` in `features.rs`) comes with the search itself (1171).
- What the player saved (a search, a regex, a build) goes in "Your saved items" with the
  other tools' and is ranked with them: implement `woke_search_rows::saved::Keeps`, not
  `Offers`. The Trade searches one is `woke_searches::search_box::InSearch(handle)`.

## 4. Controls (crates/ui)

All shared looks come from `woke_ui::parts`, by what they are:

| You need | It is |
|---|---|
| A table: heads that sort, thousands of rows, rows of two heights, the arrow keys | `table`: `Table`, `Sort`, `Col`, `Table::heads`, `Rows`, `key_line`, `time_key` with `stepped` |
| Nothing yet, nothing found, loading, what went wrong | `states`: `empty_with`, `no_match`, `skeleton`, `banner` |
| A button | `widgets::button`: today's metal plate of the game being played, with its own height, padding and colours (give it none). `widgets::bar_button` is the compact one for a title bar (`Head::buttons`), `bits::ghost` the quiet one. `widgets::bevel` is only for the price check and an offer's steps. A window of its own calls `look::draws(poe2)` before it draws; the shared window does it for you |
| What a price is in chaos | `Worth::from_book` for listings of a price check (no orb counts while a divine has no price), `Worth::of_sales` for sales and your own listings (every orb with a price counts) |
| A chip, a change in %, a row with a second line | `states`: `chip`, `chip_button`, `delta`, `list_row` |
| A box that finds an item, with prices | `picker` |
| A filter box | `search` |
| A bar for what scrolls | Nothing to do: in a tool's window all that has `overflow_y_scroll` and an id, and every `list` (give it `reset_with_uniform_height`), gets the game's bar while there is more than fits, and its rows are that much narrower. Heads that stay over such rows: `Table::heads`, or `look::BAR` more at the right. `scrollbar` is only for a popup and the search |
| An item by name; a price with its coin | `item`; `price`: `window_price` in a window, `price_text` in the price check |
| How old prices are, at the foot of a window | `states::age_light`: the light, "just now", and the source on hover; give it the minutes after which it turns yellow and red |
| Tabs; a dropdown; one that is a chip; one of a few buttons; a switch | `tabs`; `choose`; `choose::drop_chip`; `choose::segmented` (`segmented_told`: with words on hover); `bits::toggle` (`bits::check` without words; `bits::slide` is the loot filter's own) |
| Words in small capitals | `.label(size)` with today's letter spacing: `.spaced(0.04)` for heads and buttons, 0.03 chips and switches, 0.05 tabs. The shared parts have it |
| What stands in a toolbar | `.min_h(look::row_height())`, so chips and switches are as high as the search box |
| A menu or a popover | `popup` |
| A note with Undo | `Say::Note` of your window, `Did` of a menu |
| Stat tiles, a strip, bars, a small line, a chart, blocks, a picture to zoom | `tiles`, `strip`, `bars`, `spark`, `chart`, `blocks`, `zoomable` |

A table in a window, whole: `crates/window/examples/table.rs`. In short:

- Keep one `Table` and one `Sort` in your window. Filter and sort when the rows,
  the words or the sort change, never in `render`; then `table.top()`.
- `Rows::key(|i| ..)` says what a row is, so the picked one stays picked when prices change the order;
  `table.picked_key()` has it for a key press.
- `Body::key` gives its key to `table.key(..)`; `Body::search_box` names the
  filter box. Then `/`, the arrows, Enter, Down out of the box and Escape in it
  work as in every table.
- `Rows::open` is a click on a row and Enter on the picked one. A button inside a
  row stops its own click.
- Put the item's tooltip and menu on what `line.cells(..)` gives (`item::names`).

- A row that names an item has the item's tooltip and right-click menu.
- Sizes by `look::tall`, `look::row_height`; never a font or colour of your own
  (`crates/ui/LOOK.md`).
- Every id is `placed(..)`, so the Windows script can find it.

### A tool's settings (crates/options)

A tool's page in Settings comes from its own crate: `options.rs` with
`pub fn page(poe2: bool) -> Page`, and one line beside its window's in
`crates/app/src/features.rs`. It says which settings there are, it draws nothing:

```rust
use woke_options::*;
pub fn page(_poe2: bool) -> Page {
    Page::new(crate::KIND).part("Offers", vec![
        Row::switch("ping", "Ping on a new offer", tool("ping"), true).hint("A short sound when a buyer whispers you."),
        Row::pick("bubble", "Keep the offer bubble", tool("bubbleSeconds"), 60, numbers(&[(30, "30 seconds"), (60, "1 minute")])).drop(),
        Row::text("busy", "Busy reply", tool("replies.busy"), "One moment"),
    ])
}
```

- The Settings window draws every page alike and gives each row its search, Undo,
  "changed, click to reset", and saving. A change is one edit of that one field.
- **Its keys are there already**: they come from the settings' list of tools
  (`ToolKey`). `Row::key` is for one that isn't in it.
- **An old form, or one value a game**: `by(doc, get, put)`, with the same reading as
  your `settings()`, and a `put` that writes only that field.
- **The default stands in the row and in your `settings()`**: a test goes over every
  row in both games and fails where they differ.
- What no row fits draws itself: `Row::own`. It changes things through `Hands`, never
  by itself, so Undo knows of it.
- `when`: not there otherwise. `off`: there, but greyed. Facts that aren't settings
  (signed in, the league list) are in `see.facts()`.

## 5. What a port changes elsewhere

1. Nothing in `settings/src/opens.rs`: a window added in 2. is ours by itself.
2. `crates/app/src/features.rs`: one line for the feature, one for the window,
   one for the dock tool.
3. Today's page stops doing that tool's work in the native app by the same list
   (`drawnNatively(kind)`), so nothing is recorded or answered twice. Until your
   feature does all of it, leave out its window's line.
4. A visible change against today's window goes on a pick page first.

## Which design tickets come first

All three that ports lean on are done. 1179 (settings) is done: `Setup` owns
them, a copy is a `held::Copied`, everything else changes them with `edit`, which is
what `cx.change_tool` does. 1180 is done: the overlay makes one `Played` (game,
league, the league poe.ninja prices, its start) and hands it to the features and
the price store (`Prices::play`); a question for an unidentified price says its
league itself (`unid::Shop`). 1181 is done: the keys' thread waits for no window
(`platform/overlay_window.rs`). 1184 (files) is
`Doc`. 1185 (one poe.ninja reader) comes with Market (1170). 1182, 1183 and 1186
don't touch ports.
