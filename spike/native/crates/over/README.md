# over: what's drawn over the game itself

One view, `Over`, a child of the overlay's window under the price check. It never takes the mouse, holds no thread and no timer while nothing changes, and is drawn again only when something did.

    let over = cx.new(|cx| Over::new(Sources { ask, settings, book, unit, icon, tip, marks, file }, cx));
    cx.subscribe(&over, …)                 // OverEvent::Shows(bool): the overlay window can go or must come
    over.update(cx, |o, cx| o.heard(&payload, cx));      // every MAIN->CLIENT::woke-event of host.sight()
    if over.update(cx, |o, cx| o.key(target, cx)) { return }   // before the page gets a key
    over.update(cx, |o, cx| o.front(in_front, cx));
    over.update(cx, |o, cx| o.clear(cx));                // another league or game, or the game went

`ask` is the parts' `answer_text`: `host.sight()` for the scans, the background part for `market-latest`. It's called off the drawing thread.

## Tooltips

With the overlay open (`Over::open`) every mark has one: an item's own (`Sources.tip`, by its name) on prices, essences and the big hit's card, words on the rest. While you play the game has the mouse, so there are none. Today's page gives the same words, but its marks let the mouse through: only a price there ever shows its tooltip.

## Our marks are never read back

A grab of the screen has our marks in it, and they lie on what they were read from. `Sources.marks` is `Screen::marks()`: `Over` says there where its marks are, and the reader

- fills those places from the last picture without marks to see whether anything changed (no flicker, nothing hidden);
- asks the marks off the screen for one grab only when something new has to be read, and shows what it read right after.

A mark tells its place with `.child(places.note())` as its last child; one with no shadow uses `note_with(side, foot)`.

`cargo run --release -p woke-over --example readback -- <goldens/over's output> <the example over's pictures> [raw]` runs the real scans under the real marks. `raw` leaves the reader untold, as today's app is.

## Essence (PoE 1)

The card by the monolith while the scan runs, and pins on every monolith for 10 s after "read once". Keys: `woke-essence-once:` is native, `woke-essence-scan:` stays the page's (it remembers a stop by hand for that map). If the player presses "Read once" in the page's window, pass its answer to `Over::labels`.

Prices are the ones the app last saved (`market-latest`), the same file the essence window reads, with the same rule for prices that look fake. Only while none were ever saved are poe.ninja's live ones used, through the same check. So a card and a window never show two prices.

## Expedition (PoE 2)

The gilded runes to take, what each row pays, the island rumours' and islands' ratings. Prices are poe.ninja's live ones, as today: call `known(cx)` after new prices, and after a settings change from a page.

- An imprisoned monster's essences, at the read key alone, when none of Expedition's panels is there: a price beside each and the word under the label (`rules/essence2.rs`). The odds are players' counts, and every kind counts as equally likely. `showEssences` leaves them out.
- The options of an atlas passive that names essences (Essence Dowsing, Crystalline Patterns), at the same key: each essence's price beside its option, the dearest Greater and Perfect in green. The other passives with options name nothing that has a price.
- A boss's map (`boss2::arenas`, by the game's own area names): who is fought there and its drops, beside the tooltip (`showBosses`). Such an island has no mods, so the reader finds it by its gold title over "Biome: …" (`rumour::plain`). Any other map without mods shows nothing and ends the single look.
- Native keys: `woke-runeshape-read:`, `-carry:`, `-reset:`. `-scan:` (watching on and off) stays the page's.
- `heard` gives false for a right-click on the panel: it's done here, so the page isn't to get that event.
- The reader ends a single read itself, 3 s with nothing found or 1.5 s after it's gone. Its state event and status say `once`, so the page leaves those stops alone.
- `OverEvent::Settings`: save, and tell the page. `Say { undo: true }`: a note with an Undo that calls `Over::undo`.
- `Sources.file` gives a data file's text by name; it's asked for `runeshape-combinations.json` at each start.
- `placed(Some(bounds), cx)` when the game isn't the whole of this window.

## Against today's app

- `goldens/over/rules.golden.ts` saves what today's rules make of real, misread and mixed readings; `tests/rules.rs` compares.
- `goldens/over/run.sh <folder> [essence|expedition]` takes pictures of today's page over the test screenshots and saves its prices; `tests/prices.rs` compares those.
- `cargo run -p woke-over --example over -- <that folder> <out>` draws the same with this crate. On Linux it needs no screen: `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`. `WOKE_SCALE=1.5` draws as at 150%.

`goldens/over/essence.webp` and `expedition.webp`: today left, native right, in each pair.
