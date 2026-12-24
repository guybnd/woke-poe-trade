# The dock while you play: put off until everything is connected

- Timings: hover to card with the page off screen, beside today's; opening a
  price check before and after; how often the idle dock is drawn (`Play::drawn`).
- Pictures beside today's app, both games: `goldens/dock/run.sh` makes today's
  and the page's data, `crates/dock/examples/play.rs` draws the native ones.
- The existing tests for the page files touched here (dock, trade, trade
  searches), and the page's type check after the text boxes.
- A second look at the code by someone else.
- The page really hidden for over 5 minutes in play: a zone change, a whisper and
  a campaign step each reach the dock at once.
- Known differences: a line's countdown moves twice a second, not smoothly; a
  right-click on an item in a card doesn't open the item's menu; the wheel over
  a gem doesn't change its tooltip's level; a slanted fade is drawn straight; a
  picture half scrolled away in a pinned Craft window isn't drawn.
