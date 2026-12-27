# The other tools: what each needs from the native app

Each is today's own page (`renderer/dist`), served by `crates/pages` in one see-through browser window over the game. Nothing in `renderer/` is changed for it. All were opened off screen in both games on 24 December, with no internet: about half a second from nothing to drawn.

`READY` in `crates/app/src/tools.rs` lists the tools the dock may open. The others say "isn't in the native app yet".

## Ready: nothing more needed

Regex library, Trade searches, Lab gems, Boss runs, Disenchant, Soul cores, Wickerman, Scrying, Challenges, Map mods, Flips.

They get their files, settings, saved documents and poe.ninja prices. Prices were not loaded in the off-screen check.

## Missing a part

"Main today" is the size of the code that does the part in today's app, in lines: what has to be written again in Rust.

| Tool | Needs | Main today |
|---|---|---|
| Labyrinth | the layout picture fetched | 28 |
| Sessions, Stacked decks | session files | 152 |
| Trades | trade log and offer history, Client.txt lines | 91 + 263 (the log) |
| Campaign, Run timer | Client.txt: finding it, reading back, following it | 263 |
| Market | price history files | 492 |
| Jewel searcher, Watcher's Eye finder, Craft | trade searches through the price check's own client, so the site's limits are counted once | none: a route to `crates/net` |
| Item search | not drawn in the check; cause not looked into | ? |
| Settings | opening it from outside the page (it shuts itself on load), key recording, app switches | 187 + settings files 62 |
| poe.re | a browser view inside the page, which this window doesn't have | none |
| PoB builds | build files, reading and starting PoB | 1,022 |
| PoB builds: timeless jewels | the seed search | 519 |
| PoB builds, Atlas: overlay on the game's tree | finding the tree on screen | 874 |
| Essence scan, Expedition Solver | screen capture and text reading | 1,361, and the scan code in `main/src` |
| League mechanics, card drops, pins | live on today's icon row: they need a place on the native dock | native work |
| Stash reader, character sync | sign-in first | about 2,365 |

Trade site calls from these windows are refused (`Home::pass_on`): the site counts all calls of a PC together, and only the native client keeps count.

## Work that goes on with no window open

In today's app the page does these all the time, so a closed browser stops them. Each needs a native home before the switch:

- following Client.txt: sessions, campaign steps, whispers, deaths
- saving price history
- data updates from GitHub
- PoE 2 stash sync

## Open

- A page that crashes isn't noticed: its window stays empty until the overlay is closed and opened.
- An area of 40 px around a tool takes clicks (its shadow).
- A tool kept on screen while playing, such as the Run timer, isn't shown over the game yet.

The page stays loaded with no window open (24 December): it writes down maps, deaths, whispers and price history then, and a window opens at once. `WOKE_BROWSER=off`, `minute` or `asleep` is for measuring the difference.
