# The dock while you play: what is left

- Timings that need the laptop: hover to card with the page off screen, and key
  press to price check, each beside today's app.
- The full test on the devbox is done: pictures of every card, pin and toolbar
  pop-up beside today's app in both games (`goldens/dock/run.sh`, `rail.sh`, then
  `crates/dock/examples/play.rs` and `woke-look`), the page's tests, a review.
  Drawn while nothing changes: 0 times in 20 s in all 11 scenes. A frame with the
  icons, debug build: 0.10 to 0.22 ms (0.01 without); UI and Text size at 130%
  with a pinned card: 1.1 ms in PoE 1, 2.2 ms in PoE 2.
- The page really hidden for over 5 minutes in play: a zone change, a whisper and
  a campaign step each reach the dock at once.
- Known differences: a line's countdown moves twice a second, not smoothly; a
  tooltip of a card that was dragged off is a picture, so words in it no longer
  open their own; a slanted fade is drawn straight; a picture half scrolled away in a
  pinned Craft window isn't drawn; the tooltip of a price in All tools has no
  price line; outline signs (clock, keyboard, copy) are drawn solid; small
  capitals have no letter-spacing.

# The final test, on the laptop, in each game

With the game (or the stand-in game) in front and the overlay shut:

1. Hover each icon. Its card opens after a moment and shuts after you leave. The
   game stays in front: walking and skills go on beside the icons and cards.
2. Click a button on a card. It does its thing, and the character doesn't move.
3. PoE 1: hover an item's name on a card (League mechanics, Boss runs). Its
   tooltip shows beside the mouse and goes when you leave.
4. Pin a card, then sweep the mouse over it: the character still walks. Rest on
   it: it turns solid, and its buttons work. Drag it by the head, set how
   see-through it is, unpin it. In a hideout and in a map it keeps its own place.
5. Click a price on the Stacked decks card, type, press Escape: the old price
   stays and the game has the keyboard back. Again with Enter: yours is kept.
   The log says how the box was left ("dock: stacked-decks press Escape").
6. Right-click an icon: dismiss it for this map. It stays away until the next map.
7. Pin the Craft window with an item in it and go back to the game: it's still
   to be seen, and clicks on it go to the game.
8. Loot filter: hover its icon, pick another level, turn the wheel over it. Its
   card says what was done. Use a copy of the filter folder.
9. What's new: Show me opens the overlay at that place; Dismiss all empties it.
10. The key that hides all panels: icons, cards, pins and lines go, and come back.
11. Both games: leave the overlay shut for over 5 minutes, then change zone and
    get a whisper. Both reach the dock at once. PoE 1: a campaign step too.
12. Nothing moves on screen for a minute: the overlay isn't drawn (`Play::drawn`).

13. All tools: type part of an item's name. Its prices show; a click opens the
    search on it. The box takes the keyboard while the overlay is open.
14. The layout button: change the theme and the UI size. Tools and settings
    follow, and it's kept after a restart.
15. With new settings: the welcome card shows once, then the names beside the
    buttons, and neither comes back. `Try it` opens the search.

16. Campaign and run timer, both games: start a run by entering the first zone
    (a log line will do), with the overlay shut. The icon and its line show, and
    the next zone moves the step. Without the Campaign tool on, the Run timer
    has its own icon. Pin each card: its clock counts every second in play, also
    after 5 minutes, and it stays after the overlay opens and shuts. Their
    windows stay hidden in play, as today.

17. Open the overlay and click the Campaign icon: the whole card shows, with Step
    done, the character switch and the gem build (Run timer in PoE 1 and PoE 2).
    Its key in play holds the card open, and the same key lets it go. The Lab
    icon does the same in PoE 1.
18. Overlay open, hover an item's name on a card. Right-click: its menu opens
    beside the mouse, and Copy name puts it on the clipboard. It goes when the
    mouse leaves it and the card, and on Escape. Hold Alt over the name: the mod
    ranges show, and go when you let go. Over a gem, the wheel turns its level.
    With Alt still held, drag the tooltip by its name: it stays where you drop
    it after Alt goes up, a second one dropped on it snaps beside it with its own
    lines lit, and its pin leaves it over the game. Alt + click a word: its card
    stays too.
19. A card taller than its frame scrolls with the wheel. On a touchpad too, and
    the wheel over an icon with levels takes one step at a time.
20. PoE 1: Log a kill on the Boss runs card opens the form in its window.
21. Start the app while already in a map, then in a hideout. The loot filter icon
    is there at once, with the right level.
22. Overlay open, rest on an icon, a grip, a line of the shelf and a button in a
    card: each says what it does, with the mouse signs under it.
    A name that ends in "…" shows whole.
23. Trades: with another program in front, click a reply. It says "Not sent", and
    a second click sends it once the game is in front.
24. Overlay open, nothing clicked: type "head" fast. Search opens with all four
    letters, and goes on taking them. Over a price check, Settings or an open
    menu a letter does nothing.
25. Overlay open, Ctrl + V with an item copied from the game, from Path of
    Building and from poe.ninja: it is price checked each time, in the All tools
    box too. Over Settings it does nothing.
26. With a price check up, Alt + F's Reload or a scan's note shows at the foot of
    the screen, and the check stays.
27. PoE 1, Net worth card: the chart shows the point under the mouse, a click
    keeps it, a click beside it lets it go. Both games, Sessions card: a tile
    and a stretch of the bar say what they are.
28. Overlay open, dismiss an icon, Ctrl + Z: it's back. The same with a scan's
    or the filter's note that has an Undo, also over a price check: the check stays.
29. Overlay open: right-click the toolbar's grip, arrow keys and Enter pick a
    line, Escape shuts only the menu. Click a pin's half-moon: Up and Down
    change it by 5.
30. PoE 1: an atlas strategy or a build drawn on the game's tree, then the key
    that hides everything, twice: the drawing is gone and stays gone. The
    Challenges card explains "4m ago" on hover.
31. Dismiss an icon, then copy an item's name from a right-click menu: both notes
    show. Ctrl + Z brings the icon back and leaves the other note. The same over a
    price check: the check stays.

A scan that copies the screen sees the dock, as with today's app. The places
that take the mouse are in `PlayEvent::Areas`, in real pixels.

# The same steps for a script

Written as parts of the Windows test in `tools/test/parts/toolbar.mjs`. They find nearly every button,
menu row and tooltip of the toolbar by name in `overlay where`, with the overlay open too. The parts
that don't ask the tools' page are tried on Linux by `tools/test/toolbar.test.mjs`.

`tools/drive/drive.mjs` does the keys and clicks. With `--title` and `--log` the
app also writes `dock where {"areas": [...], "words": [...]}` each time something
moves: every icon, card, menu and pin by name (`icon trade`, `card trade`,
`menu trade`, `pin campaign`, `grip`, `item menu`, `button 1` for the lines and
notes) and every word on a card of the page's, each with `[x, y, width, height]`
in the screen's own pixels. Click the middle of one. `got` says which keys the
game had, and with `WOKE_CLICKS=1` its clicks too. Run all of it once a game.
What's new, Loot filter, Regex library, Challenges and Toolkit are drawn by the
app, so their words aren't in it: those need a place read off a picture.

| Step | Do | It passes when |
| --- | --- | --- |
| 1 | a whisper in the game's log, `move` to `icon trade`, wait 600 ms; then `move` away | `card trade` comes into `dock where` and goes again; `front` stays true |
| 2 | with that card: `click` the words Busy, then Invite | `got` has the chat line each time and no click |
| 3 | PoE 1: `click` Boss runs, `move` to a drop's name | a picture shows its tooltip beside the mouse |
| 4 | right-click an icon, Pin card on screen; `click` through the pin at once; rest 1 s on it, `drag` its head | the first click is in `got`; `pin ...` moves; after a restart it is still there |
| 5 | Stacked decks: `click` a price, `type` 777, `key` Escape; again with Enter | `dock: stacked-decks press Escape`; the word is the old price, then 777; `front` is true after both |
| 6 | right-click an icon, dismiss for this map; then a new area in the log | the icon leaves `dock where` and is back after the new area |
| 7 | `key` the Craft key on an item, pin it, back to the game, `click` on it | "craft pinned" in `dock over the game`; the click is in `got` |
| 8 | `move` to `icon loot-filter`, `wheel` one notch down, one up | the picture shows the level one step on, then back |
| 9 | open, `click` What's new, Dismiss all | `icon whats-new` leaves `dock where` |
| 10 | the hide key, twice | `areas` is empty, then as before |
| 11 | shut for 5 min, then a new area and a whisper in the log | `card` or `button` for the whisper within 1 s |
| 12 | nothing for 60 s | no new `dock where` line, apart from a clock that counts |
| 16 | the first zone in the log, then the next | `icon campaign` or `icon run-timer`; the step's words change |
| 17 | overlay open, `click` `icon campaign`; shut it and press the card's key twice | the word Step done is there; the card comes with the key and goes with the second press |
| 18 | overlay open, card with an item: `right` on its name; `down` Alt, `up` Alt | `item menu` comes and goes on Escape; a picture shows the ranges |
| 18b | `down` Alt over such a name, `drag` the tooltip's name 200 px, `up` Alt | a picture shows it where it was dropped; its X closes it |
| 19 | a card taller than its frame: `wheel` | its words move up |
| 20 | PoE 1: Boss runs, `click` Log a kill | the page has the form ("Tick what this kill dropped.") |
| 21 | start with an area already in the log | `icon loot-filter` in the first `dock where` |
| 22 | overlay open, rest on `grip` and on an icon | a picture shows the hint with the mouse signs |
| 23 | another program in front, `click` a Trades reply in the overlay's place | the page says "Not sent" once the game is back |
| 24 | overlay open, type h e a d with 60 ms between | the page's Search box holds `head` |
| 25 | overlay open, an item's text on the clipboard (one plain, one of Path of Building's), Ctrl + V | the check of that item is up |
| 26 | a price check up, then a filter reload | a picture shows both |
| 27 | PoE 1: Net worth card held, move along the chart; both: Sessions card, rest on a tile | a picture shows the point's card, and the tile's help |
| 28 | right-click an icon, dismiss for this map, Ctrl + Z | the icon is in `dock where` again |
| 29 | right-click `grip`, Up, Enter | the page opens Settings on Icon row |
| 30 | PoE 1: a tree drawn, the hide key twice | a picture shows no lines on the tree |
| 31 | dismiss an icon, then one more within 5 s; Ctrl + Z twice | a picture shows both notes; the last one dismissed is back first, then the other |

By hand only: 13 to 15 (typing a search, the layout menu, a first start).
