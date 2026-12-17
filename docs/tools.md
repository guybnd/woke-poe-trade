---
title: Tools
---

Woke PoE Trade is a set of tools on one overlay. Each one is a module you can switch on or off.

### Finding a tool

- Press `Shift + Space` in game to open the overlay. The rail on the left edge holds your pinned tools and search; the launcher on it lists every tool. You can drag the rail to another edge.
- Many tools also sit as an icon in the icon row while you play. Rest the mouse on an icon to see its card, and click it to open the full window.
- Settings is on the rail too. Each tool's settings are on a page with its name (some pages cover a few related tools), and **All modules** switches tools on and off.
- A tool that's off doesn't load, doesn't register hotkeys and doesn't poll anything.

### Every tool

<!-- modules:start (checked against renderer/src/web/woke/modules.ts by renderer/test/woke/readme.test.ts) -->
| Area | Module | What it does |
| --- | --- | --- |
| Economy | Market | Every poe.ninja price by category, plus movers and a watchlist |
| Economy | Flips | Vendor recipes and Harvest rerolls worth doing: threads, catalysts, delirium orbs and more |
| Economy | Disenchant | Uniques with the most Thaumaturgic Dust per chaos, to buy and disenchant |
| Economy | Soul cores | Which skill gems pay most with each Soul Core |
| Economy | Drop counter | A tally of the drops you choose, and maps run |
| Economy | Stacked decks | Cards from the Stacked Decks you open: profit, big hits and luck |
| Economy | Session analytics | Profit per map, strategy and hour over time |
| Economy | Wickerman (3.30) | Viscera versions and drop sources: price check, Ctrl+Space, and a dock icon where a boss drops one |
| Economy | Scrying | Which map to scry: the divination cards a Scrying Orb adds per map, against what the orb costs |
| Economy | Boss runs | Profit per boss kill |
| Mapping | Map mods | Danger strip on price check, map regex, and map scan (reads hovered maps on screen) |
| Mapping | Session story | A summary card when you log off, a per map run toast, and your map history |
| Mapping | Death recap | Where you died, and the mods of maps you checked |
| Mapping | Expedition Solver | PoE 2: marks the gilded runes worth carrying, prices the rewards and rates Island Rumours |
| Mapping | Essence scan | Reads essence monoliths and flags MEDS |
| Mapping | Loot filter editor | Your own filter priced daily; Alt+F on a drop opens its rule |
| Mapping | Atlas strategies | Atlas tree, Threads and regex per strategy |
| Mapping | League mechanics | Prices and picks for each league mechanic |
| Campaign & lab | Campaign | Next steps for the act you are in |
| Campaign & lab | Run timer | Act splits and personal bests |
| Campaign & lab | Lab layouts | Today's poelab layout and reset countdown |
| Campaign & lab | Lab gems | Divine Font gem values by colour |
| Campaign & lab | Challenge guide | League challenge guide with your progress |
| Builds & trade | PoB builds | Your Path of Building folder |
| Builds & trade | Trade searches | Saved trade site searches |
| Builds & trade | Trades | Trade whispers, quick replies and a sales log |
| Builds & trade | Megalomaniac searcher | A trade search for the Megalomaniac notables your build wants |
| Builds & trade | Craft | Hover an item and press Alt + C: its tiers, free slots, and what each currency, essence and omen can add, with chances |
| Builds & trade | Watcher's Eye finder | Every Watcher's Eye mod for the auras you run, picked and priced in one search |
| Builds & trade | Forbidden pair finder | The Forbidden Flame and Flesh notables your class can take, with what each pair costs |
| Builds & trade | Regex library | Saved stash search strings |
| Price check (Awakened PoE Trade) | Price check hotkeys | Check an item under the cursor |
| Price check (Awakened PoE Trade) | Item info hotkeys | Item info, wiki, poedb, Craft of Exile, similar items |
<!-- modules:end -->

**Net worth** reads your own stash tabs to chart what you're worth and what each map earned. It's off until you turn it on under Settings, **All modules**, Economy, because it signs in to pathofexile.com through a page GGG doesn't support for tools.

### What tools need

- **Client.txt:** tools that follow your zones or chat read the game's log file: campaign, run timer, drop counter, stacked decks, boss runs, death recap, essence scan, loot filter editor, league mechanics and trades. The setup window finds it; change it under Settings, **Game & league**.
- **Screen reading:** map scan, essence scan and death recap read the game screen. The installer ships everything they need.
- **Hotkeys:** each tool's keys are on its Settings page. A few tools start with an Alt key (map mods, map scan, essence scan, loot filter) and search uses `Ctrl + Space`; most others have none until you set one.
- **Prices** come from poe.ninja and the official trade site for the league picked under **Game & league**.
