// Every outside project the toolkit forks, ports from, reads data from or took
// an idea from. Shown on the Credits page in settings; add a row when a new
// source comes in. `license` is only for projects that publish one. The website
// reads this file too, so it brings nothing else in.
export interface Credit {
  name: string
  url: string
  use: string
  license?: string
}

export interface CreditGroup {
  id: string
  title: string
  credits: Credit[]
}

// What only one of the two apps is made of: today's, and the native one that
// shows this same page in Microsoft's browser.
const TODAY_ONLY: Credit[] = [
  { name: 'Electron', url: 'https://www.electronjs.org/', use: 'Runs the app.', license: 'MIT' },
  { name: 'electron-overlay-window', url: 'https://github.com/SnosMe/electron-overlay-window', use: 'Keeps the overlay on top of the game.', license: 'MIT' },
  { name: 'uiohook-napi', url: 'https://github.com/SnosMe/uiohook-napi', use: 'Global hotkeys, from Node.', license: 'MIT' },
  { name: 'libuiohook', url: 'https://github.com/kwhat/libuiohook', use: 'The keyboard and mouse hook underneath uiohook-napi.', license: 'LGPL-3.0' },
  { name: 'OpenCV', url: 'https://opencv.org/', use: 'The colour and scaling sums our scans follow.', license: 'Apache-2.0' }
]
const NATIVE_ONLY: Credit[] = [
  { name: 'GPUI', url: 'https://www.gpui.rs/', use: 'Draws the price check, the loot filter and the toolbar.', license: 'Apache-2.0' },
  { name: 'Rust', url: 'https://www.rust-lang.org/', use: 'The language the app is written in, and its libraries.', license: 'MIT, Apache-2.0' },
  { name: 'WebView2', url: 'https://developer.microsoft.com/microsoft-edge/webview2/', use: 'Microsoft\'s browser inside Windows: draws the other tools.' },
  { name: 'Leptonica', url: 'http://www.leptonica.org/', use: 'Prepares pictures of the screen for reading.', license: 'BSD-2-Clause' }
]

export const creditGroups = (native: boolean): CreditGroup[] => [
  {
    id: 'built-on',
    title: 'Built on',
    credits: [
      { name: 'Awakened PoE Trade', url: 'https://github.com/SnosMe/awakened-poe-trade', use: 'The app this toolkit forks: overlay, price check, item parsing and screen reading.', license: 'MIT' }
    ]
  },
  {
    id: 'code-data',
    title: 'Code and data we use',
    credits: [
      { name: 'Exile-UI', url: 'https://github.com/Lailloken/Exile-UI', use: 'Source for ported features: betrayal rewards, plus town and map tracker rules.', license: 'MIT' },
      { name: 'Exiled Exchange 2', url: 'https://github.com/Kvan7/Exiled-Exchange-2', use: 'How our Path of Exile 2 item and stat data is built (ported from its data parser), and the first copy of that data.', license: 'MIT' },
      { name: 'exile-leveling', url: 'https://github.com/HeartofPhos/exile-leveling', use: 'The campaign route, area data and gem sources.', license: 'MIT' },
      { name: 'GemCheck', url: 'https://github.com/Lebedevsd/GemCheck', use: 'The Divine Font maths.', license: 'MIT' },
      { name: 'NeverSink filter', url: 'https://github.com/NeverSinkDev/NeverSink-Filter', use: 'The loot filter base in both games, and its alert sounds.', license: 'MIT' },
      { name: 'poe-disenchant-tool', url: 'https://github.com/deronek/poe-disenchant-tool', use: 'The logic of the Disenchant panel: dust per chaos, catalysed jewellery, gold fees and the uniques that take no quality.', license: 'MIT' },
      { name: 'Path of Building Community', url: 'https://github.com/PathOfBuildingCommunity/PathOfBuilding', use: 'The build files and codes the PoB builds panel reads, and unique and base item data for tooltips.', license: 'MIT' },
      { name: 'dat-schema', url: 'https://github.com/poe-tool-dev/dat-schema', use: 'The names of the columns in the game\'s own data files, which our data builds read.', license: 'MIT' },
      { name: 'RePoE', url: 'https://github.com/repoe-fork/repoe', use: 'The shape of our own game data builds, the first copies of the data they now make, and the loot filter\'s item lists.', license: 'MIT' },
      { name: 'Sidekick', url: 'https://github.com/Sidekick-Poe/Sidekick', use: 'The copy of the game\'s item header and divider art in tooltips.', license: 'MIT' },
      { name: 'Atlas tree export', url: 'https://github.com/grindinggear/atlastree-export', use: 'The Atlas passive tree data, published by Grinding Gear Games.' },
      { name: 'PoE 2 passive tree export', url: 'https://github.com/grindinggear/poe2-skilltree-export', use: 'The PoE 2 passive tree and ascendancies, published by Grinding Gear Games.' }
    ]
  },
  {
    id: 'data',
    title: 'Data we ship',
    credits: [
      { name: 'Path of Exile Wiki data', url: 'https://www.poewiki.net/', use: 'Where items drop and the vault rewards, made from the wiki by its editors. Those files are shared under the same licence.', license: 'CC BY-NC-SA 3.0' },
      { name: 'Path of Exile 2 Wiki data', url: 'https://www.poe2wiki.net/', use: 'PoE 2 uniques, bosses, and gem and stackable item text, made from the wiki by its editors. Those files are shared under the same licence.', license: 'CC BY-NC-SA 3.0' },
      { name: 'poedb and poe2db data', url: 'https://poedb.tw/', use: 'Delve and Temple mod tiers, map mod bonuses, beast recipes and the pantheon, plus how often PoE 2 mods roll, its special corruptions and rune combinations.' },
      { name: 'divicards', url: 'https://github.com/shonya3/divicards-site', use: 'Where each divination card drops.' },
      { name: 'Prohibited Library', url: 'https://docs.google.com/spreadsheets/d/1PmGES_e1on6K7O5ghHuoorEjruAVb7dQ5m7PGrW7t80', use: 'Stacked Deck card weights, from their community research.' }
    ]
  },
  {
    id: 'websites',
    title: 'Websites we use',
    credits: [
      { name: 'Path of Exile website', url: 'https://www.pathofexile.com/trade', use: 'Listings for price checks, saved and live searches, and the Atlas tree page.' },
      { name: 'poe.ninja', url: 'https://poe.ninja/', use: 'Prices, market trackers, league investment history and unique listing counts.' },
      { name: 'PoELab', url: 'https://www.poelab.com/', use: 'The daily Labyrinth layouts in the Lab panel, for your lab runs.' },
      { name: "CraniumCarnage's challenge guide", url: 'https://craniumviolence.github.io/', use: 'The guide for the achievements window we are building.' },
      { name: 'poe.how', url: 'https://poe.how/economy/bosses/', use: 'Boss drop lists and community drop rates.' },
      { name: 'poe.re', url: 'https://poe.re/', use: 'Stash search strings to save in the Regex library, and the idea for our map search strings.' },
      { name: 'poe2.re', url: 'https://poe2.re/', use: 'Path of Exile 2 stash search strings (waystones, tablets, relics, vendor) to save in the Regex library.' },
      { name: 'pobb.in', url: 'https://pobb.in/', use: 'Shared build links you can import.' },
      { name: 'Pastebin', url: 'https://pastebin.com/', use: 'Shared build links you can import.' },
      { name: 'poedb', url: 'https://poedb.tw/', use: 'Item lookups from the item info hotkeys.' },
      { name: 'Craft of Exile', url: 'https://www.craftofexile.com/', use: 'Crafting lookups from the item info hotkeys.' },
      { name: 'Path of Exile Wiki', url: 'https://www.poewiki.net/', use: 'Item lookups from the item info hotkeys.' }
    ]
  },
  {
    id: 'inspiration',
    title: 'Inspiration',
    credits: [
      { name: 'Wealthy Exile', url: 'https://wealthyexile.com/', use: 'The idea behind the farming session tracker.' }
    ]
  },
  {
    id: 'libraries',
    title: 'Libraries',
    credits: [
      ...(native ? NATIVE_ONLY : TODAY_ONLY),
      { name: 'Vue', url: 'https://vuejs.org/', use: 'Draws the interface.', license: 'MIT' },
      { name: 'Tesseract', url: 'https://github.com/tesseract-ocr/tesseract', use: 'Reads text on screen for scans.', license: 'Apache-2.0' },
      { name: 'Font Awesome Free', url: 'https://fontawesome.com/', use: 'Interface icons.', license: 'CC BY 4.0, OFL-1.1, MIT' },
      { name: 'Inter', url: 'https://rsms.me/inter/', use: 'The interface font.', license: 'OFL-1.1' },
      { name: 'Hero Patterns', url: 'https://heropatterns.com/', use: 'The background textures of the game look (Temple, Texture), by Steve Schoger.', license: 'CC BY 4.0' },
      { name: 'Path of Exile art and sounds', url: 'https://www.pathofexile.com/', use: 'Window frames, title bars, checkboxes, info coins, slider handles and buttons of the game look, item frames, the item art in app icons, and the game\'s alert and drop sounds, from the game files.', license: '(c) Grinding Gear Games' },
      { name: 'Fontin', url: 'https://www.exljbris.com/fontin.html', use: 'The game\'s font, by Jos Buivenga.', license: 'exljbris Free Font License' },
      { name: 'Exo 2', url: 'https://github.com/googlefonts/Exo-2.0', use: 'The rolled numbers in mod lines.', license: 'OFL-1.1' },
      { name: 'JetBrains Mono', url: 'https://www.jetbrains.com/lp/mono/', use: 'The font for regex and code.', license: 'OFL-1.1' }
    ]
  }
]
export const CREDIT_GROUPS = creditGroups(false)

export const CREDIT_NAMES = CREDIT_GROUPS.flatMap(g => g.credits.map(c => c.name))
