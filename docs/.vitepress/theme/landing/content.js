// The landing page's words. `shot` is a picture in public/shots/, taken by
// testing/e2e/landing-shots.spec.ts and landing-highlights.spec.ts (the real
// overlay over a real game frame). `module` is the app's module id
// (renderer/src/web/woke/modules.ts): modules with a slide stay off the plain
// list at the end, which comes from the app itself so it can't drift.
// `focus` is what a phone shows of the shot: [x, y, width] measured as if the
// shot were 2560x1440 (smaller shots are scaled), a 4:5 box on the window that matters (docs/scripts/phone-shots.mjs).
// Keep the width near 900 so its text stays readable on a phone.
// `clip` is a looping recording of the tool in use, public/clips/<clip>.mp4 and
// .webm, recorded by the `clip:` tests in landing-highlights.spec.ts. Its still
// (`shot`, a frame the test picks) shows before it plays, in the picture strip,
// and instead of it for visitors who turned motion off. A clip's focus is 1152
// wide, the share of a 16:9 clip a phone's 4:5 stage shows, so the still's crop
// and the clip's match.

export const REPO = 'https://github.com/guybnd/woke-poe-trade'
export const DOWNLOAD = `${REPO}/releases/latest`
export const DISCORD = 'https://discord.gg/XrUcvXrt4e'

export const HIGHLIGHTS = [
  {
    id: 'loot-filter',
    name: 'Loot Filter',
    tag: 'Your own filter, priced every day',
    slides: [
      { label: 'Alt+F on a drop', module: 'loot-filter', shot: 'clip-filter', clip: 'clip-filter', focus: [1000, 0, 1152], text: 'Hover any drop and press Alt+F. Its rule opens beside it, with the step it shows at and every unique an unidentified base can be.', alt: 'An unidentified Studded Belt on the ground: Alt+F opens its filter card with its price step and the uniques it can be, and the mouse points at Ryslatha\'s Coil to show its tooltip' },
      { label: 'What it can be', module: 'loot-filter', shot: 'hl-filter-altf', focus: [1350, 230, 900], text: 'An unidentified unique is priced by what it can turn into, each with its chance, so a cheap base with one big unique still shows.', alt: 'Filter card for an unidentified Studded Belt: Ryslatha\'s Coil, The Magnate and Ynda\'s Stand with their chances and prices, and the average drop the filter uses' },
      { label: 'One Strictness', module: 'loot-filter', shot: 'hl-filter-loot', focus: [300, 80, 1000], text: 'One slider for every drop. Each step has its own look, and a price decides which step an item lands on.', alt: 'Loot tab of the filter editor: one Strictness slider with the Faint to Tink steps, the loot sections down the side and a live drops preview' },
      { label: 'Currency by price', module: 'loot-filter', shot: 'hl-filter-currency', focus: [700, 80, 1000], text: 'Every currency section follows today\'s poe.ninja prices, and the preview shows how the drops will look before you save.', alt: 'Currency page of the filter editor: sections such as Orbs and Essences with their step bars, and the preview of currency labels' },
      { label: 'Gear page', module: 'loot-filter', shot: 'hl-filter-gear', focus: [700, 150, 1000], text: 'Rares ranked by base, item level and mods, slot by slot, with one ladder for how strict each step is.', alt: 'Gear page of the filter editor: base ranks, item level and mod weights with a step ladder from Faint to Tink' }
    ]
  },
  {
    id: 'price-check',
    name: 'Price Check',
    tag: 'The price, then why',
    slides: [
      { label: 'Competing listings', module: 'apt-price-check', shot: 'clip-price-check', clip: 'clip-price-check', focus: [900, 0, 1152], text: 'Every listing beside yours, stat by stat. Green where yours is better, red where theirs is. Hover one to see its tiers and rolls.', alt: 'Price check of a body armour: the mouse moves down the listings, each compared stat by stat to yours, and the tooltip of each opens with its mod tiers' },
      { label: 'poe.ninja first', module: 'apt-price-check', shot: 'hl-pc-instant', focus: [450, 180, 1000], text: 'Currency, cards, gems and beasts get poe.ninja\'s price on a card at once, with no search. Space opens live offers.', alt: 'Instant card for a Divine Orb: its price in chaos, the last day\'s line, a divine split into chaos tenths, and the cards that turn into it' },
      { label: 'Who sells it', module: 'apt-price-check', shot: 'hl-pc-seller', focus: [880, 0, 900], text: 'Point at a listing\'s time to see its seller, and every other row from the same seller lights up.', alt: 'Price check listings of a body armour with one seller\'s rows marked after hovering a listing time' },
      { label: 'Listing tooltip', module: 'apt-price-check', shot: 'hl-price-tooltip', focus: [1060, 90, 920], text: 'Hover a listing to see the item as the game shows it, with mod tiers and a line under each mod showing how good its roll is.', alt: 'Tooltip of a listed body armour with the tier and roll quality of each mod' },
      { label: 'Mod menu', module: 'apt-price-check', shot: 'hl-pc-mod-menu', focus: [830, 120, 920], text: 'Right-click a mod to search only it, set its minimum from its tier, or always tick it on later checks.', alt: 'Price check of a body armour with the right-click menu of its life row: search only this, minimums and tick choices' },
      { label: 'Saved searches', module: 'trade-searches', shot: 'hl-trade-searches', focus: [180, 60, 1100], text: 'Save a price check\'s trade search, then reopen it, or its live search, from a folder.', alt: 'Trade searches window: folders of saved searches with when each was last opened, and a pinned live search' }
    ]
  },
  {
    id: 'answers',
    name: 'Item Answers',
    tag: 'The question you were about to look up',
    slides: [
      { label: 'Vaal it?', module: 'apt-price-check', shot: 'hl-ans-vaal', focus: [880, 80, 960], text: 'A gem shows what a Vaal Orb on it gives: every outcome with its chance and price, and whether it pays on average.', alt: 'Price check of a Haste gem with the Vaal it card: each corruption outcome with its chance, price and the average result' },
      { label: 'Card stack', module: 'apt-price-check', shot: 'hl-ans-divstack', focus: [460, 180, 1000], text: 'A divination card against what a full set turns into, where it drops, and the cards like it.', alt: 'Instant card for The Doctor: its price, a full set of 8 gives Headhunter with the reward\'s value, the maps it drops in, and related cards' },
      { label: 'Blood Altar', module: 'apt-price-check', shot: 'hl-ans-beast', focus: [700, 360, 1000], text: 'A captured beast shows its price and the Blood Altar recipes it makes, with what the other beasts cost.', alt: 'Instant card for a Craicic Vassal with its Blood Altar recipes: corrupt a map to have an implicit modifier, and corrupt a map twice with a Fenumal Scorpion' },
      { label: 'Last league', module: 'apt-price-check', shot: 'hl-ans-league', focus: [1080, 280, 1000], text: 'Today\'s price against the same day of last league, so you know if it will drop or climb from here.', alt: 'Price check of Headhunter with its price history drawn against the same days of last league' }
    ]
  },
  {
    id: 'net-worth',
    name: 'Net Worth',
    tag: 'Stash, maps and trades, one number',
    // A story: numbered plates in order, and a line on how they add up.
    steps: true,
    flow: 'Stash reads + maps + trades = what you made per map and per hour',
    slides: [
      { label: 'Stash reads', shot: 'clip-profit', clip: 'clip-profit', focus: [700, 0, 1152], text: 'Pick your stash tabs. Each read is priced at poe.ninja, so your stash keeps the score.', more: 'A price that jumps 5× or more overnight is held at its usual price until the market agrees, so one fake listing can\'t move your total.', alt: 'Net worth window: a refresh reprices the stash, then the Runs tab shows a map run with what came in, and the Sales tab what sold' },
      { label: 'Holdings', shot: 'hl-nw-holdings', focus: [380, 160, 1000], text: 'Your total, what it made per hour, and every item by its share, so you know what is worth selling.', alt: 'Net worth Holdings tab: the total with today\'s change and per hour, and each item with its quantity, value, share and tab' },
      { label: 'Every map', module: 'session-analytics', modules: ['session-story'], shot: 'hl-profit-maps', focus: [600, 120, 1000], text: 'Each map is timed and logged, with a small card after it. Stash reads land between maps, so a change is tied to the maps that made it.', alt: 'Map history grouped by day with stash reads between the maps, and the card after a map with its time against the last hour' },
      { label: 'Buys and sales', shot: 'hl-profit-sales', focus: [700, 120, 1000], text: 'Your trade history is read in, so a sale shows what it went for against the market, and a buy isn\'t counted as a loss.', alt: 'Net worth Sales tab: each sale with its price and how far under the market it went' }
    ]
  },
  {
    id: 'quick-search',
    name: 'Quick Search',
    tag: 'Ctrl+Space, from anywhere',
    slides: [
      { label: 'Type anything', shot: 'clip-search', clip: 'clip-search', focus: [300, 0, 1152], text: 'Press Ctrl+Space and type. A beast\'s Blood Altar recipes, a unique\'s price and mods, every unique with a mod: the answer fills in as you go.', alt: 'Search palette: typing craicic brings up the beast with its Blood Altar recipes, then headhunter its price and mods, then rarity every unique with an item rarity mod' },
      { label: 'Any price', shot: 'hl-search-price', focus: [180, 130, 900], text: 'Press Ctrl+Space and type. Any item\'s price now, a day ago and a week ago, without leaving the game.', alt: 'Search palette on Mageblood: each variant\'s price now, 24 hours ago and 7 days ago, with buttons for the wiki, poedb and the trade site' },
      { label: 'Compare', shot: 'hl-search-compare', focus: [190, 140, 900], text: 'Pin a few prices to keep them side by side while you look up the next one.', alt: 'Search palette with Divine Orb, Headhunter and Mirror of Kalandra pinned along the top' },
      { label: 'Lookups', shot: 'hl-search-lookups', focus: [1320, 180, 1000], text: 'Bench and Harvest crafts, ring anoints with their oils, bestiary recipes, bosses and campaign zones, with today\'s prices.', alt: 'Search palette for arc tower chains: the Blight ring anoint with Amber and Golden Oil priced' },
      { label: 'Tools and settings', shot: 'hl-search-tools', focus: [190, 150, 900], text: 'It finds tools, actions and settings too. Paste an item from chat and it opens in price check.', alt: 'Search palette for "filter": the loot filter tool, a reload action with its hotkey, and the settings page' }
    ]
  },
  {
    id: 'pob',
    name: 'Path of Building',
    tag: 'Your build, no alt-tab',
    slides: [
      { label: 'Loadouts', module: 'pob-builds', shot: 'clip-pob', clip: 'clip-pob', focus: [950, 0, 1152], text: 'Switch loadouts, flip through the gear and filter tabs, and open the passive tree with what the next tree changes.', alt: 'PoB builds: switching loadout, then the Gear and Filter tabs, then the passive tree with the changes of the next tree marked' },
      { label: 'Gear and links', module: 'pob-builds', shot: 'hl-pob-gear', focus: [800, 130, 920], text: 'Your gear and links from PoB. Search any item to price check it.', alt: 'A build\'s gear tab with an item tooltip and a price check button on each item' },
      { label: 'Passive tree', module: 'pob-builds', shot: 'hl-pob-tree', focus: [900, 190, 1000], text: 'The tree right in the overlay: your points in gold, new ones in green, respecs in red. Alt+T draws it over the game\'s own tree.', alt: 'Passive tree panel with allocated paths, new points and a list of what the next tree adds and removes' },
      { label: 'Compare builds', module: 'pob-builds', shot: 'hl-pob-compare', focus: [690, 0, 1150], text: 'Pick any two of your builds to see how their stats, gear, gems and tree differ.', alt: 'Compare builds panel: the gear that differs, the gems only one has, and tree differences' },
      { label: 'Swap check', module: 'pob-builds', shot: 'hl-pob-swap', focus: [800, 128, 1100], text: 'Price check a piece of gear and compare its numbers to what your build wears.', alt: 'Price check of a body armour with a tooltip comparing its numbers to the build\'s body armour' }
    ]
  },
  {
    id: 'poe2',
    name: 'Path of Exile 2',
    tag: 'The same overlay, the other game',
    slides: [
      { label: 'Price check', module: 'apt-price-check', shot: 'hl-poe2-pc', focus: [820, 0, 900], text: 'PoE 2 items search the PoE 2 trade site, priced in exalts and divines.', alt: 'PoE 2 price check of a rare ring: its mods as filters and five listings priced in exalts' },
      { label: 'Waystones', module: 'map-mods', shot: 'hl-poe2-waystone', focus: [800, 100, 960], text: 'Alt+M on a waystone rates its mods against your build and adds up its rewards.', alt: 'Map mods card for a tier 15 waystone: rated Risky, with its rarity, pack size and waystone bonuses and each mod' },
      { label: 'Ctrl+Space', shot: 'hl-poe2-search', focus: [190, 220, 1000], text: 'PoE 2\'s own answers: omens by the craft they change, socketables, uncut gems and more.', alt: 'PoE 2 search palette for omens for exalted orb: each omen and what it does' },
      { label: 'Loot filter', module: 'loot-filter', shot: 'hl-poe2-filter', focus: [400, 150, 1000], text: 'NeverSink\'s PoE 2 filter with your own rules on top, Strictness by waystone tier.', alt: 'PoE 2 loot filter editor: Strictness steps, the Currency page and the sections down the side' }
    ]
  }
]

// The hero's rotating demo: one scene per answer, each a clip (or a still for
// visitors who turned motion off) with the item it is about in the picture.
export const HERO = {
  tagline: 'The answer, right when you need it',
  sub: 'Hard-to-find prices, odds and picks, on the item in front of you.',
  scenes: [
    { label: 'Price check', clip: 'clip-price-check', shot: 'clip-price-check', say: 'Every listing against yours, stat by stat.' },
    { label: 'Alt+F', clip: 'clip-filter', shot: 'clip-filter', say: 'A drop\'s filter rule, and every unique it can be.' },
    { label: 'Vaal it?', shot: 'hl-ans-vaal', say: 'Every corruption outcome, with its chance and price.' },
    { label: 'Ctrl+Space', clip: 'clip-search', shot: 'clip-search', say: 'Type a beast, a unique or a mod. The answer fills in.' }
  ]
}
