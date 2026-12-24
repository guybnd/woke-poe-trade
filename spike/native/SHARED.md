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
  one the price check has: `worth("Divine Orb")` in chaos, `find`, `by_name`,
  `rates`. `prices(cx)` says there are new ones. Ask poe.ninja for nothing the
  book has.
- **A line's own time** is `line.written`, the same when it's read back after a
  restart; `line.at` is for clocks.
- **Hotkeys** come to the tool that has the number in their name, whatever the
  name begins with.
- **Settings**: `cx.tool(kind)` reads, `cx.change_tool(kind, |w| w["x"] = ..)`
  changes. The change is made on the settings of that moment, under one lock, and
  every window hears of it. Set only the keys you mean. Never keep a copy and
  put it back.
- **Caches and prices** are kept by `Played::key()` (game and league), so one
  league's never show in another.
- **Chat**: `cx.chat(text)` gives a number, `sent(number, how, cx)` says what
  became of it.
- **Never log** what a player typed, copied or was sent.

Test a feature with a made-up `App`, as `tests/feature.rs` does, and its rules
against today's code on the same log. Both games.

## 2. The window (crates/window: being built, this is its shape)

```rust
pub trait Body: Render + Focusable + 'static {
    const KIND: &'static str;
    fn spec() -> Spec;                       // title, picture, first size, least size
    fn head(&self, cx: &App) -> Head;        // status dots, data age, own buttons, hotkey, help keys
    fn go(&mut self, to: &Value, window, cx) // opened at a place: a tab, a spot, a run
    fn shown(&mut self, on: bool, cx)        // came up, or was put away
    fn back_out(&mut self, cx) -> bool       // Escape: a menu or field of its own first
}
```

- The frame is not yours: title bar with the game's art, crest, Minimize and
  Close, double-click, right-click menu, moving, eight edges, which window is in
  front, fade, zoom, and the opaque-under-mouse setting. You draw what is under
  the title bar.
- Its place, size and whether it's minimized or open stay where today's app has
  them (`anchor`, `wokeSizes`, `wokeMinimized`, `wmWants` of the tool's entry),
  so a player's windows are where they left them.
- It's made when it first opens, stays for a minute after it was closed, and is
  then let go. So nothing may depend on it: that is the feature's.
- Opening: `cx.open(kind, to)` from a feature; a card, hotkey, Ctrl + Space and
  What's new all end in the same call. `to` is `{ "tab", "spot", .. }`, with
  today's names from `tab-bar/goto-targets.ts`.
- Following a feature: `woke_window::follow(&handle, cx)` in `new`; it draws anew
  when the state changed, and not while the window is away.

## 3. The dock

`dock::play::Tool` stays the shape of an icon with its card. It gets methods
with a default body, none changes: a wheel notch, a message closed by the
player, a card held open by a key. What is new is that a tool is handed in from
outside (`Play::add`). A `Tool` only reads the feature's state and asks it.

## 4. Controls (crates/ui)

All shared looks come from `woke_ui`: today's names without the W. Coming, in
this order: tabs, segmented, select, menu, popup, toast with Undo, empty, no
match, skeleton, banner; `rows` (a list that draws what is in sight, with day
heads that stay, folds and rows of any height) and `table`; fields, item picker;
badge, stat tiles, strips, bars, sparkline, chart; the folder tree. Several move
over from `filter-ui/src/parts`: use them from there until they have.

- A row that names an item has the item's tooltip and right-click menu.
- Sizes by `look::tall`, `look::row_height`; never a font or colour of your own
  (`crates/ui/LOOK.md`).
- Every id is `placed(..)`, so the Windows script can find it.

## 5. What a port changes elsewhere

1. `settings/src/opens.rs`: its kind moves from `PAGES` to `NATIVE`.
2. `crates/app/src/features.rs`: one line for the feature, one for the window,
   one for the dock tool.
3. Today's page stops doing that tool's work in the native app by the same list
   (`drawnNatively(kind)`), so nothing is recorded or answered twice. Until your
   feature does all of it, leave the kind in `PAGES`.
4. A visible change against today's window goes on a pick page first.

## Which design tickets come first

None has to be done before a port starts. 1179 (settings), 1180 (`Played`) and
1181 (keys) change what is behind `Cx`, not what a port calls. 1184 (files) is
`Doc`. 1185 (one poe.ninja reader) comes with Market (1170). 1182, 1183 and 1186
don't touch ports.
