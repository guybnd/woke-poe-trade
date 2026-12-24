# The dock while you play: put off until everything is connected

- Timings: hover to card with the page off screen, beside today's; opening a
  price check before and after; how often the idle dock is drawn (`Play::drawn`).
- Pictures beside today's app, both games: `goldens/dock/run.sh` makes today's
  and the page's data, `crates/dock/examples/play.rs` draws the native ones.
- The existing tests for the page files touched here (dock, trade, trade
  searches), and the page's type check after the text boxes.
- Item tooltips and keyword tooltips (Alt) on cards the page lays out.
- A second look at the code by someone else.
- Known differences: a line's countdown moves twice a second, not smoothly;
  what a card shows only under the mouse (Trades' row buttons) isn't drawn;
  gradients aren't; a picture half scrolled away in a pinned Craft window isn't.
