# Product decisions

Standing product rules Guy has decided. Change them only with his say. Process rules are in [ways-of-working.md](ways-of-working.md).

## The app

- **An app for every user.** Audits, designs, mocks and picks are about the app's defaults on a fresh profile, never Guy's own filter or settings.
- **Both games.** Every feature works in PoE 1 and PoE 2. One app with a game switch (the overlay attaches to one game, so switching restarts the app). PoE 1 paths that would run in PoE 2 are tested there or hidden there.
- **Ctrl+Space is the hub.** Almost every feature feeds its info into Ctrl+Space, and PoE 2 Ctrl+Space keeps full parity with PoE 1.
- **Game first.** Nothing stays on screen during play. Situational info lives behind a hover icon; only one-off popups tied to an action (price check, map check) show by themselves.
- **English only.** Russian, Korean and Chinese went in December 2026 (Guy's pick): the game has to be set to English.
- **A release is a clean slate.** No backwards compatibility and no migration of old settings.
- **Fewer, better tools.** A feature Guy cuts goes with its code, settings and keys (`DELETED_TYPES` in `renderer/src/web/woke/modules.ts` keeps its window from coming back). The player's own data files stay on disk.
- **Features stay free.**

## Data

- **Installed apps read `renderer/public/data` from master**, so a data file goes only when no released app in use asks for it, not when this app stops using it. `renderer/test/woke/released-app-data.test.ts` lists what the last release reads. The Russian, Korean and Chinese `items.ndjson` and `stats.ndjson` are there only for 1.330.47 and older. They stay for at least three months after the first English-only release; players who still haven't updated by then keep the data they have.
- As little third-party dependency as possible. Game files come first, in both games (`scripts/game-data`). Third parties only fill gaps on release day and the days after.
- Outside data that stays is credited: every new outside source gets an entry in `main/build/notices/sources.mjs` (which writes `THIRD_PARTY_NOTICES.txt`) and a row in Credits (`renderer/src/web/woke/settings/credits.ts`).
- Never drop data on spawn-weight evidence alone. Zero spawn weight isn't "can't roll" (Delve, fossils, other routes): check live trade listings first.
- Game sounds and art ship as extracted copies. No runtime DLL decoding in the repo.
- Hourly prices are kept for good, for comparing leagues later: never delete the archive ([price-server.md](price-server.md)).

## Licence

MIT. The repo stays a GitHub fork of Awakened PoE Trade, with Guy's own copyright line added beside the original. Keep `THIRD_PARTY_NOTICES`. Upstream code is replaced gradually as areas get reworked.

## Look and UI

- **Speak PoE.** Game words, game art, game-look panels (Fontin, bronze frames, the tokens in `renderer/src/web/woke/ui/theme.css` and `game-look.css`). Check tooltips against the real game. Check 1080p and 4K.
- **Iconography** wherever it fits, ideally real PoE art, with detail behind hover.
- **Every line item has a hover tooltip** (see CLAUDE.md).
- **Every element earns its place.** Remove anything that repeats another control or shows the same data twice. Extra detail (drill-downs, comparisons) is opt-in and starts off.
- **Labels only.** No hint lines or captions under controls, no uppercase eyebrow labels, no emoji in chrome, no em dashes. What explains goes in a hover, never longer on screen than it was. `spike/native/tools/test/words.test.mjs` reads every text and fails the build: 25 words at most in one go, no semicolon chains, none of our own words for the app. Names, buttons and headings are short nouns the game uses: [wording.md](wording.md).
- **Direct controls.** Actions on the bar where the eye is, plus a right-click menu. Every window moves, resizes from any edge, closes with ×, and never ends up off screen. Resizing a window gives the content room; only the size sliders scale.
- **UI size** is the master scale over panel zoom, price check and pins. Never scale with the root font on top of panel zoom.
- App-wide choice rows use the T1 bronze track. Charts read at a glance and are labelled.
- **Announce features in the product** (What's new with a working Show me), not only in release notes.
- Native feel: themed dialogs, no OS alerts.

## Price check

- One line per mod on the main screen; extra forms fold under the pseudo row.
- No extra trade searches unless the player clicks for one. poe.ninja's price shows first.
- An unidentified unique is never named from its art, however clear the match (24 Dec 2026). The price check always lists the uniques it can be with their prices, and the player picks. A clear match comes first, highlighted as "best match"; when none is clear, nothing is highlighted and the list is priciest first. A base with only one possible unique is still named: that isn't a guess. Net worth names one only when the stash gives the item's exact icon and one unique on that base has it.
- A magic item's search defaults rarity to Magic; base searches (base preset, unidentified, fractured, overquality) stay Any.

## Net worth

- On by default in both games since 2026-12-23. Nothing is read from or sent to pathofexile.com until the player signs in; the sign-in names the risk. PoE 2 stash sync (experimental) stays opt-in.
- Inflation is measured against divines.
- Per hour, Today and Since last read or sync count items gained and lost, in both games. Price moves on what you held show apart.
- Suspicious poe.ninja prices (thin listings) are held, not trusted at once.

## Maps

- No named maps: generic T1 to T16. Special maps are their own thing, on their own tinted card.
- PoE search regex uses `.` for `+`.

## Loot filter

Our own filter in both games. An upstream reference filter is reviewed for ideas on each release, never applied automatically, and never named in commits, PR titles, branches, release notes or What's new lines. Variant names never borrow another filter tool's or the reference filter's name.

### Words

| Say | Not |
| --- | --- |
| Strictness | |
| Min price | |
| Price bias | cost bias |
| Step (Small, Normal, Decent, Big, Tink) | bucket |
| Lowest step | |
| Custom | Own |
| step prices | ruler |

### Strictness

Levels: 0 Soft, 1 Regular, 2 Semi-strict, 3 Strict, 4 Very strict, 5 Uber strict, 6 Uber plus.

- Soft hides almost nothing in the campaign and early maps: it's a theming and teaching layer.
- Players pick up almost all currency and fragments until Strict. Early levels mainly hide useless white and magic items; stricter levels mainly show fewer rares. Real currency is only removed from Very strict on.
- Soft to Strict covers the campaign into yellow maps, Very strict red maps, Uber strict the high end. At Strict on T16, cards under 2c and uniques under 5c hide.
- Strictness sets a min price per inventory slot (big items need more value to show) and the lowest step per category. Step prices themselves stay fixed so loudness keeps its meaning.
- Unpriced or guessed items count as 1c.
- From Uber strict no currency shows at Small, in both games: it shows at Normal or louder, or hides (2026-12-23). PoE 2 items with no price at all still show.
- Gear ladder (Small / Normal / Big / Beam): Soft 22/38/54/80, Regular 30/44/58/80, Semi-strict 34/47/60/80, Strict 38/50/62/80, Very strict hidden/55/64/80, Uber hidden/60/68/80, Uber plus hidden/65/72/80.
- Two tunings: **Standard** (the default for new players, close to the reference filter level by level) and **Woke tuned** (Guy's own adjustments), one switch beside Strictness.
- **League start mode** (PoE 1): for the first 3 days of a league, all currency and fragments show and Strictness is capped, until prices settle.
- **Sticky steps:** a priced item's step holds until its price moves 20% up or 50% down for 24 hours, so steps don't flicker.

### Sections and looks

- Every class and section has a forced-show option (Off / Weighted / Always), switchable per item from Alt+F.
- League items that drop once from an encounter the player chose default to Always (Chronicles, Viscera, Reliquary keys, Inscribed Ultimatums, Mercenary warrants, Expedition logbooks).
- Breach Rings and every exotic base always show, at every Strictness and in every rarity, in both games: they only drop where the player went looking for them (2026-12-24, replaces "up to Very strict"). The exotic bases are the x1 and x2 lists in `base-ranks.json` (PoE 1) and `base-ranks2.json` (PoE 2).
- PoE 2 gear bases take the reference filter's newest ranks (2026-12-24). Rings, belts and amulets keep our own.
- The **Classic** palette is the default: classic in-game ladders per class. The top step keeps the iconic red text and red border on white.
- Label text colour always shows item rarity, the same way in every section.
- PoE 2 waystones carry no text colour of their own, so the game's rarity colour shows; the tier is the size, box, sound and icon (2027-01-02).
- Waystones have a box by tier: burnt orange, dark yellow, slate. PoE 1 maps are black on a white box tinted by rarity (light blue magic, light yellow rare), dimmer on lower tiers; the outline and icon say the kind of special map. Red outline and red square mean corrupted, in both games (Guy, 2027-01-02).
- PoE 2 tablets have one stone box, whatever their mechanic: charcoal, umber, bronze, then ember as the price goes up. The outline is the mechanic, the text the rarity (2026-12-30).
- Tink is for what is sure to be valuable: a unique base that can also be a cheap unique stops at Big, in the High variance look, whatever its average (2026-12-30).
- One minimap icon shape per class: Square maps, Circle currency, Cross gold, UpsideDownHouse fragments, Moon cards, Hexagon gear, Raindrop flasks and tinctures.
- Price moves apply automatically by default, with an optional Review mode (Apply / Keep) on the Prices tab.
- A step's start or an item's own price set in exalts or divines is kept in that unit beside its chaos (2027-01-02), and read at today's rate. Built-in steps are in chaos.
- PoE caches its filter file list: a new filter file needs a refresh in Options > Game before it shows up.

## Releases

Guy approves each release. The native app: `spike/native/packaging/release/README.md`. No naming-ban words in notes.
