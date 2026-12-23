// The settings window's pages: General (shared settings), Modules (one page
// per module or pair of modules) and App. Each page lists the setting labels
// it holds so search can find them without rendering every page.
import { defineAsyncComponent, shallowReactive, type Component } from 'vue'
import { CURRENCY_ICONS, MECHANIC_ICONS } from '../ui/game-icons'
import { MODULES, isModuleAllowed } from '../modules'
import { CREDIT_NAMES } from './credits'
import type { Game } from '../game-profile'

// Page parts load when their page opens, not at startup (startup JS budget).
const SettingsItemcheck = defineAsyncComponent(() => import('@/web/item-check/settings-item-check.vue'))
const SettingsChat = defineAsyncComponent(() => import('@/web/settings/chat.vue'))
const SettingsDebug = defineAsyncComponent(() => import('@/web/settings/debug.vue'))
const PerfSettings = defineAsyncComponent(() => import('../ui/PerfSettings.vue'))
const DisenchantVerdictSetting = defineAsyncComponent(() => import('../disenchant/DisenchantVerdictSetting.vue'))
const ModulesSettings = defineAsyncComponent(() => import('../switchboard/ModulesSettings.vue'))
const GamePage = defineAsyncComponent(() => import('./GamePage.vue'))
const HotkeysPage = defineAsyncComponent(() => import('./HotkeysPage.vue'))
const ScreenPage = defineAsyncComponent(() => import('./ScreenPage.vue'))
const AboutPage = defineAsyncComponent(() => import('./AboutPage.vue'))
const SettingsPricecheck = defineAsyncComponent(() => import('@/web/price-check/settings-price-check.vue'))

export type PageGroup = 'general' | 'modules' | 'app'

export interface PageIcon {
  // Game art (bundled image or item art URL).
  art?: string | null
  // Item name for art from the item data.
  item?: string
  // Font Awesome fallback, and the icon for UI-only pages.
  fa: string
}

export interface SettingsPage {
  id: string
  name: string
  // The name and description in PoE 2, where the page has less.
  poe2Name?: string
  description: string
  poe2Description?: string
  group: PageGroup
  // Sub-heading inside Modules.
  sub?: string
  icon: PageIcon
  // Module switches shown on the page (and one switch in the sidebar).
  modules?: string[]
  // Widgets whose settings editor the page shows, in order.
  widgets?: string[]
  // Whole-config pages (APT's, or our shared pages), shown after the widgets.
  parts?: Component[]
  // Setting labels for search.
  find: string[]
  // Of those, the ones the page shows in PoE 1 only.
  poe1Only?: string[]
  // Old page names that other code opens by (settings::page=…).
  aliases?: string[]
}

// A module page shows its module's icon (modules.ts), the same one the tab
// bar and dock use. Item art is looked up when drawn.
function modulePageIcon (moduleId: string): PageIcon {
  const i = MODULES.find(m => m.id === moduleId)?.icon
  if (!i) return { fa: 'fas fa-puzzle-piece' }
  if (i.src) return { art: i.src, fa: i.fa }
  if (i.item) return { item: i.item, fa: i.fa }
  if (i.mechanic) {
    const m = MECHANIC_ICONS[i.mechanic]
    return m?.item ? { item: m.item, fa: i.fa } : { art: m?.src ?? null, fa: i.fa }
  }
  if (i.currency) return { art: CURRENCY_ICONS[i.currency] ?? null, fa: i.fa }
  return { fa: i.fa }
}

// Reactive: the stash reader's page joins and leaves at runtime.
export const PAGES: SettingsPage[] = shallowReactive<SettingsPage[]>([
  // ---------- General ----------
  {
    id: 'game',
    name: 'Game & league',
    group: 'general',
    icon: { fa: 'fas fa-flag' },
    description: 'Set once here. Every module reads these.',
    parts: [GamePage],
    find: ['League', 'Private league', 'Trade site', 'Game language', 'Client.txt', 'Game log', 'production_Config.ini', 'Loot filter folder', 'Character', 'Account name', 'Prices in', 'Price unit', 'Exalted', 'Chaos', 'Divines', 'Currency', 'Per hour', 'Time counted', 'Hideout time', 'AFK', 'Game closed', 'Leave out hideout', 'Count hideout'],
    aliases: ['settings.general']
  },
  {
    id: 'hotkeys',
    name: 'Hotkeys',
    group: 'general',
    icon: { fa: 'fas fa-keyboard' },
    description: 'Every key the app listens for. Click a key, then press the new one.',
    parts: [HotkeysPage],
    find: ['Overlay key', 'Hotkey clashes', 'Stash scroll', 'Ctrl + mouse wheel', 'Give clicks back to the game'],
    aliases: ['Hotkey list', 'settings.hotkeys']
  },
  {
    id: 'search',
    name: 'Search',
    group: 'general',
    icon: { fa: 'fas fa-search' },
    description: 'What the search box (Ctrl Space) shows of each kind: every row, the top 3 with "+N more", or none. Also under its cog.',
    widgets: ['woke-search'],
    find: ['Search', 'Ctrl Space', 'Ctrl + Space', 'Search results', 'Result groups', 'What search shows', 'Folded', 'Search the web']
  },
  {
    id: 'look',
    name: 'Look & icon row',
    group: 'general',
    icon: { fa: 'fas fa-paint-brush' },
    description: 'UI size, theme, app colours, text size, panel opacity, the overlay backdrop and the row of icons you see while playing.',
    // Loaded when opened: kept out of the startup JS (perf budget).
    parts: [defineAsyncComponent(() => import('./LookPage.vue'))],
    find: ['Theme', 'PoE 1', 'PoE 2', 'Window art', 'App colours', 'Colours', 'Colors', 'Accent', 'App icon', 'Tray icon', 'UI size', 'Bigger', 'Smaller', 'Zoom', 'Scale', 'Panel size', 'Pinned size', 'Font size', 'Text size', 'Price check window size', 'Window size', 'Overlay background', 'Panel opacity', 'Transparency', 'See-through', 'Darken the game', 'Restore clipboard', 'Window title', 'Overlay ready notice', 'Icon row', 'Peek', 'Dock', 'Tips', 'Hints', 'Show tips again'],
    aliases: ['Appearance', 'Icon row']
  },
  {
    id: 'screen',
    name: 'Screen reading',
    group: 'general',
    icon: { fa: 'fas fa-eye' },
    description: 'Text recognition (OCR) for the scans that read the game screen.',
    parts: [ScreenPage],
    find: ['OCR', 'Text recognition', 'Essence scan'],
    poe1Only: ['Essence scan']
  },
  {
    id: 'builds',
    name: 'Builds (PoB)',
    group: 'general',
    icon: modulePageIcon('pob-builds'),
    description: 'Your Path of Building folder. The build helpers and the campaign guide use the active build.',
    modules: ['pob-builds'],
    widgets: ['woke-pob-builds'],
    find: ['Path of Building', 'PoB folder', 'Builds folder', 'PoB.exe']
  },

  // ---------- Modules ----------
  {
    id: 'modules',
    name: 'All modules',
    group: 'modules',
    icon: { fa: 'fas fa-th-large' },
    description: 'Switch modules on and off, pick a preset, and see what runs in the background.',
    parts: [ModulesSettings],
    find: ['Modules', 'Presets', 'Shared services', 'Run setup again', 'Hide all toolkit panels', 'Net worth (stash reader)', 'PoE 2 stash sync (experimental)'],
    aliases: ['Modules']
  },
  {
    id: 'price-check',
    name: 'Price check',
    group: 'modules',
    sub: 'Trade & prices',
    icon: modulePageIcon('apt-price-check'),
    description: 'Prices for the item under your cursor.',
    modules: ['apt-price-check'],
    parts: [SettingsPricecheck, DisenchantVerdictSetting, defineAsyncComponent(() => import('../harvest-swap/SwapSetting.vue'))],
    find: ['Window style', 'PoE mode', 'Listings', 'Classic', 'Improved', 'Disenchant or sell', 'Dust per chaos', 'Show seller', 'Fill rolls', 'Stock filter', 'Price prediction', 'Built-in browser', 'Auto search', 'poe.ninja price first', 'Instant price card', 'Collapse listings'],
    aliases: ['price_check.name']
  },
  {
    id: 'item-info',
    name: 'Item info',
    group: 'modules',
    sub: 'Trade & prices',
    icon: modulePageIcon('apt-item-info'),
    description: 'Item details, and wiki and poedb links.',
    modules: ['apt-item-info'],
    parts: [SettingsItemcheck],
    find: ['Item info', 'Wiki', 'poedb', 'Craft of Exile'],
    aliases: ['item.info']
  },
  {
    id: 'trade-searches',
    name: 'Trade searches',
    group: 'modules',
    sub: 'Trade & prices',
    icon: modulePageIcon('trade-searches'),
    description: 'Saved trade site searches and live search alerts.',
    modules: ['trade-searches'],
    widgets: ['woke-trade-searches'],
    find: ['Saved searches', 'Live search alert', 'Open old searches in the current league']
  },
  {
    id: 'trade',
    name: 'Trades',
    group: 'modules',
    sub: 'Trade & prices',
    icon: modulePageIcon('trade'),
    description: 'Trade whispers in the icon row, one-key replies and a sales log.',
    modules: ['trade'],
    widgets: ['woke-trade'],
    find: ['Trade whispers', 'Next step', 'Busy reply', 'Invite', 'Kick', 'Sales log', 'Replies', 'Ping']
  },
  {
    id: 'market',
    name: 'Market & flips',
    poe2Name: 'Market',
    group: 'modules',
    sub: 'Trade & prices',
    icon: modulePageIcon('market'),
    description: 'Movers, watchlist, flips and dust from poe.ninja.',
    poe2Description: 'Movers and watchlist from poe.ninja.',
    modules: ['market', 'scarab-flip', 'disenchant', 'soul-cores'],
    widgets: ['woke-market-tracker', 'woke-scarab-flip', 'woke-disenchant', 'woke-soul-cores'],
    find: ['Market', 'Watchlist', 'Flips', 'Scarab flip', 'Scarab vendor recipe', 'Harvest reroll', 'Lifeforce', 'Catalyst', 'Delirium orb', 'Disenchant', 'Thaumaturgic Dust', 'Kingsmarch', 'Gold fee', 'Net worth', 'Soul cores', 'Imbue'],
    poe1Only: ['Flips', 'Scarab flip', 'Scarab vendor recipe', 'Harvest reroll', 'Lifeforce', 'Catalyst', 'Delirium orb', 'Disenchant', 'Thaumaturgic Dust', 'Kingsmarch', 'Gold fee', 'Soul cores', 'Imbue']
  },
  {
    id: 'campaign',
    name: 'Campaign & run timer',
    group: 'modules',
    sub: 'Campaign & lab',
    icon: modulePageIcon('campaign'),
    description: 'Next steps for your act, and act splits with personal bests.',
    modules: ['campaign', 'run-timer'],
    widgets: ['woke-campaign', 'woke-run-timer'],
    find: ['League start stops', 'Library gem', 'Guide card', 'Act notes', 'Zone notes', 'Auto start', 'Sub-splits', 'Splits']
  },
  {
    id: 'lab',
    name: 'Lab & lab gems',
    group: 'modules',
    sub: 'Campaign & lab',
    icon: modulePageIcon('lab'),
    description: "Today's lab layout, and Divine Font gem values.",
    modules: ['lab', 'lab-gems'],
    widgets: ['woke-lab', 'woke-lab-gems'],
    find: ['Lab layout', 'poelab', "Aspirants' Plaza", 'Lab notes', 'Lab gems']
  },
  {
    id: 'challenges',
    name: 'Challenge guide',
    group: 'modules',
    sub: 'Campaign & lab',
    icon: modulePageIcon('challenges'),
    description: 'The league challenge guide on a hotkey, ticked from your profile.',
    modules: ['challenges'],
    widgets: ['woke-challenges'],
    find: ['Challenges', 'Challenge guide', 'Account name', 'Sync']
  },
  {
    id: 'map-mods',
    name: 'Map mods',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('map-mods'),
    description: 'Danger strip for map mods, profiles and weights, and the death recap.',
    modules: ['map-mods', 'death-recap'],
    widgets: ['woke-map-mods'],
    find: ['Death recap', 'Map mod weights', 'Profiles', 'Danger strip', 'Map regex', 'Map check', 'Heist', 'Charts', 'T17', 'Nightmare'],
    aliases: ['map_check.name']
  },
  {
    id: 'runeshape-scan',
    name: 'Expedition Solver',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('runeshape-scan'),
    description: 'Marks gilded runes worth carrying and rates Island Rumours (PoE 2).',
    modules: ['runeshape-scan'],
    widgets: ['woke-runeshape-scan'],
    find: ['Runes of Aldur', 'Runeshape scan', 'Runeshape', 'Gilded runes', 'Carried runes', 'Island Rumours', 'Uncharted Waters', 'Expedition', 'RuneTracker']
  },
  {
    id: 'essence-scan',
    name: 'Essence scan',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('essence-scan'),
    description: 'Reads essence monoliths and flags Misery, Envy, Dread and Scorn.',
    modules: ['essence-scan'],
    widgets: ['woke-essence-scan'],
    find: ['MEDS', 'Value alert', 'Essence']
  },
  {
    id: 'atlas',
    name: 'Atlas strategies',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('atlas'),
    description: 'Tree, scarabs, device and regex for each strategy.',
    modules: ['atlas'],
    widgets: ['woke-atlas-strategies'],
    find: ['Strategies', 'Atlas tree', 'Scarabs', 'Atlas data']
  },
  {
    id: 'boss-runs',
    name: 'Boss runs',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('boss-runs'),
    description: 'Profit per boss kill.',
    modules: ['boss-runs'],
    widgets: ['woke-boss-runs'],
    find: ['Boss runs', 'Boss kill']
  },
  {
    id: 'farming',
    name: 'Sessions',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('session-analytics'),
    description: 'Profit per map and strategy over time, and a card of each play session.',
    modules: ['session-analytics', 'session-story'],
    widgets: ['woke-session-analytics', 'woke-session-story'],
    find: ['Session analytics', 'Session story', 'Map chip', 'Middle of the screen', 'Glance bar', 'Bar shows', 'On the bar']
  },
  {
    id: 'drop-counter',
    name: 'Drop counter',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('drop-counter'),
    description: 'A tally of the drops you choose, and maps run.',
    modules: ['drop-counter'],
    widgets: ['woke-drop-counter'],
    find: ['Drop counter', 'Tally', 'Hover card', 'Maps run']
  },
  {
    id: 'stacked-decks',
    name: 'Stacked decks',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('stacked-decks'),
    description: 'Cards from the Stacked Decks you open: profit, big hits, luck, and whether to open or sell them.',
    modules: ['stacked-decks'],
    widgets: ['woke-stacked-decks'],
    find: ['Stacked Deck', 'Divination card', 'Big hit', 'Open or sell', 'Prohibited Library']
  },
  {
    id: 'mechanics',
    name: 'League mechanics',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('mechanics'),
    description: 'What the overlay shows for each league mechanic, when it shows it, and what you can change.',
    modules: ['mechanics'],
    widgets: ['woke-mechanics'],
    find: ['Panel follows my zone', 'Show or hide a mechanic', 'Betrayal rewards', 'Syndicate', 'Delve', 'Expedition', 'Harvest', 'Blight', 'Essence', 'Breach', 'Legion', 'Delirium', 'Ritual', 'Ultimatum', 'Sanctum', 'Heist', 'Bestiary', 'Incursion']
  },
  {
    id: 'loot-filter',
    name: 'Loot filter editor',
    group: 'modules',
    sub: 'Maps & atlas',
    icon: modulePageIcon('loot-filter'),
    description: 'Your own filter, and the rule for an item you hover.',
    modules: ['loot-filter'],
    widgets: ['woke-loot-filter'],
    find: ['Reload filter via chat', 'Area level']
  },
  {
    id: 'regex-library',
    name: 'Regex library',
    group: 'modules',
    sub: 'Tools',
    icon: modulePageIcon('regex-library'),
    description: 'Saved stash search strings, with hotkeys.',
    modules: ['regex-library'],
    widgets: ['woke-regex-library'],
    find: ['Regex', 'Stash search strings', 'Import', 'Export']
  },
  {
    id: 'chat',
    name: 'Chat commands',
    group: 'modules',
    sub: 'Tools',
    icon: { fa: 'fas fa-comment-dots' },
    description: 'Text pasted into chat with one key, like /hideout.',
    parts: [SettingsChat],
    find: ['/hideout', '/exit', 'Chat command'],
    aliases: ['settings.chat']
  },

  // ---------- App ----------
  {
    id: 'install',
    name: 'Install & updates',
    group: 'app',
    icon: { fa: 'fas fa-download' },
    description: 'Updates, starting with Windows, crash reports, reporting an issue, the Discord and the setup window.',
    // Loaded when the page opens, not at startup (startup JS budget).
    parts: [defineAsyncComponent(() => import('./InstallPage.vue'))],
    find: ['Auto update', 'Check for updates', 'Restart to update while playing', 'Start with Windows', 'Crash reports', 'Report an issue', 'Discord', 'Setup window', 'Version']
  },
  {
    id: 'performance',
    name: 'Performance',
    group: 'app',
    icon: { fa: 'fas fa-tachometer-alt' },
    description: 'Startup time, CPU and memory, with a report you can copy.',
    parts: [PerfSettings],
    find: ['Performance', 'CPU', 'Memory', 'Copy report'],
    aliases: ['Performance']
  },
  {
    id: 'debug',
    name: 'Troubleshooting',
    group: 'app',
    icon: { fa: 'fas fa-bug' },
    description: "The app's log, and key logging for hotkey problems.",
    parts: [SettingsDebug],
    find: ['Debug', 'Log', 'Log keys'],
    aliases: ['settings.debug']
  },
  {
    id: 'about',
    name: 'About',
    group: 'app',
    icon: { fa: 'fas fa-info-circle' },
    description: 'Version, links and the people who support Awakened PoE Trade.',
    parts: [AboutPage],
    find: ['About', 'Patreon'],
    aliases: ['settings.about']
  },
  {
    id: 'credits',
    name: 'Credits',
    group: 'app',
    icon: { fa: 'fas fa-heart' },
    description: 'The projects this toolkit is built on, uses data from or took ideas from.',
    parts: [defineAsyncComponent(() => import('./CreditsPage.vue'))],
    find: ['Credits', 'License', 'Licence', 'Licence texts', ...CREDIT_NAMES]
  }
])

export const PAGE_BY_ID = shallowReactive(new Map(PAGES.map(p => [p.id, p])))

/** False for a page whose tools the current game doesn't have (Essence scan in PoE 2). */
export const pageInGame = (page: SettingsPage): boolean => !page.modules?.length || page.modules.some(isModuleAllowed)

/** The page's name in this game. */
export const nameOf = (page: SettingsPage, game: Game): string =>
  (game === 'poe2' ? page.poe2Name : undefined) ?? page.name

/** What the page holds, in this game. */
export const descriptionOf = (page: SettingsPage, game: Game): string =>
  (game === 'poe2' ? page.poe2Description : undefined) ?? page.description

/** The setting labels search offers on a page, in this game. */
export const labelsOf = (page: SettingsPage, game: Game): string[] =>
  game === 'poe2' && page.poe1Only ? page.find.filter(l => !page.poe1Only!.includes(l)) : page.find

// Opt-in pages (the stash reader, personal.ts) join when turned on, after `after`.
export function addPage (page: SettingsPage, after?: string) {
  if (PAGE_BY_ID.has(page.id)) return
  const at = after ? PAGES.findIndex(p => p.id === after) : -1
  PAGES.splice(at >= 0 ? at + 1 : PAGES.length, 0, page)
  PAGE_BY_ID.set(page.id, page)
}

export function removePage (id: string) {
  const at = PAGES.findIndex(p => p.id === id)
  if (at >= 0) PAGES.splice(at, 1)
  PAGE_BY_ID.delete(id)
}

export function pageForWidgetType (wmType: string): SettingsPage | undefined {
  return PAGES.find(p => p.widgets?.includes(wmType))
}

export function pageByName (name: string): SettingsPage | undefined {
  return PAGES.find(p => p.id === name || p.name === name || p.aliases?.includes(name))
}
