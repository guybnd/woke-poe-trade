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
  right-click on an item in a card doesn't open the item's menu; the wheel over
  a gem doesn't change its tooltip's level; a slanted fade is drawn straight; a
  picture half scrolled away in a pinned Craft window isn't drawn; the tooltip of
  a price in All tools has no price line; outline signs (clock, keyboard, copy)
  are drawn solid; small capitals have no letter-spacing.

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

A scan that copies the screen sees the dock, as with today's app. The places
that take the mouse are in `PlayEvent::Areas`, in real pixels.
