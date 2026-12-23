// Module switchboard: which woke modules (and a few APT features) are on.
//
// A module that is off has its widgets kept in config but not mounted, its
// hotkeys left unregistered, and it is hidden from the widget menu. Shared
// services (Client.txt reader, poe.ninja polling) only run while an enabled
// module with a placed widget needs them.
//
// Kept free of Vue component and widget imports: Config.ts imports this file.
import { reactive, shallowReactive } from 'vue'
import type { HintsConfig } from './shared/hints'
import { BOOKMARKS_TARGET } from './item-lookup/lookup'
import { PRICE_PIN_TARGET } from '../price-check/pin'
import type { HarvestSwapConfig } from './harvest-swap/families'
import type { DockConfig } from './dock/dock'
import type { RateTime } from './shared/rate-time'
import type { ShortcutAction } from '@ipc/types'
import type { Game } from './game-profile'

// Session story's art: its tool, dock icon, card and Ctrl+Space answer all
// show it. Session analytics has its own (Chronicle of Atzoatl), so the two
// tools don't look alike.
export const NIGHT_ART = 'Eternal Orb'

export type ModuleGroup = 'economy' | 'mapping' | 'campaign' | 'builds' | 'apt'
// poll: keeps poe.ninja prices refreshing to build history (every 10 min).
// prices: reads the latest saved prices, no extra network.
// log: needs Client.txt lines.
// ocr: reads the screen with the OCR worker.
// account: the account name in Settings, shown as a prompt while it's blank.
export type ModuleNeed = 'poll' | 'prices' | 'log' | 'ocr' | 'hotkeys' | 'network' | 'account'

export interface ModuleDef {
  id: string
  name: string
  description: string
  // Where PoE 2's version does less: shown there instead (game.ts).
  poe2Description?: string
  group: ModuleGroup
  widgetTypes: string[]
  // One icon everywhere (rail, dock, settings): Font Awesome, plus game
  // art when there is some (resolved by moduleIcon in ui/game-icons.ts).
  icon: ModuleIcon
  needs: ModuleNeed[]
  // Listed only while its own switch is on (the stash reader, under
  // Settings > Modules > Economy), and always on while listed: presets and
  // module switches leave it alone.
  optIn?: boolean
  // Works without its window placed (the window is optional): runs while on.
  runsWithoutWidget?: boolean
  // The games it works in. Left out: PoE 1 only (game.ts hides it in PoE 2).
  games?: Game[]
}

export interface ModuleIcon {
  fa: string
  // Game art: a bundled image (heist rewards and quest items the item data
  // lacks, in /images/art), a league mechanic's icon, bundled currency, or an
  // item by name.
  src?: string
  mechanic?: string
  currency?: string
  item?: string
}

export const MODULE_GROUPS: Array<{ id: ModuleGroup, label: string }> = [
  { id: 'economy', label: 'Economy' },
  { id: 'mapping', label: 'Mapping' },
  { id: 'campaign', label: 'Campaign & lab' },
  { id: 'builds', label: 'Builds & trade' },
  { id: 'apt', label: 'Price check (Awakened PoE Trade)' }
]

// Reactive: the stash reader's module joins and leaves at runtime.
export const MODULES: ModuleDef[] = shallowReactive<ModuleDef[]>([
  { id: 'market', name: 'Market', description: 'Every poe.ninja price by category, plus movers and a watchlist', group: 'economy', widgetTypes: ['woke-market-tracker'], icon: { fa: 'fas fa-chart-line', currency: 'divine' }, needs: ['poll'], games: ['poe1', 'poe2'] },
  { id: 'scarab-flip', name: 'Flips', description: 'Vendor recipes and Harvest rerolls worth doing: threads, catalysts, delirium orbs and more', group: 'economy', widgetTypes: ['woke-scarab-flip'], icon: { fa: 'fas fa-recycle', item: 'Harvest Scarab' }, needs: ['poll', 'network'], games: ['poe1', 'poe2'] },
  { id: 'disenchant', name: 'Disenchant', description: 'Uniques with the most Thaumaturgic Dust per chaos, to buy and disenchant', group: 'economy', widgetTypes: ['woke-disenchant'], icon: { fa: 'fas fa-hammer', currency: 'dust' }, needs: ['prices'] },
  { id: 'soul-cores', name: 'Soul cores', description: 'Which skill gems pay most with each Soul Core', group: 'economy', widgetTypes: ['woke-soul-cores'], icon: { fa: 'fas fa-gem', item: 'Soul Core of Instability' }, needs: ['prices', 'network'] },
  { id: 'drop-counter', name: 'Drop counter', description: 'A tally of the drops you choose, and maps run', group: 'economy', widgetTypes: ['woke-drop-counter'], icon: { fa: 'fas fa-hashtag', item: 'Expedition Logbook' }, needs: ['log', 'prices', 'hotkeys'], games: ['poe1', 'poe2'] },
  { id: 'stacked-decks', name: 'Stacked decks', description: 'Cards from the Stacked Decks you open: profit, big hits and luck', group: 'economy', widgetTypes: ['woke-stacked-decks'], icon: { fa: 'fas fa-layer-group', item: 'Stacked Deck' }, needs: ['log', 'prices'] },
  { id: 'session-analytics', name: 'Session analytics', description: 'Profit per map, strategy and hour over time', group: 'economy', widgetTypes: ['woke-session-analytics'], icon: { fa: 'fas fa-chart-bar', item: 'Chronicle of Atzoatl' }, needs: ['prices'], games: ['poe1', 'poe2'] },
  // 3.30 Covens of Umbra only: remove this entry and wickerman/ when the league ends.
  { id: 'wickerman', name: 'Wickerman (3.30)', description: 'Viscera versions and drop sources: price check, Ctrl+Space, and a dock icon where a boss drops one', group: 'economy', widgetTypes: ['woke-wickerman'], runsWithoutWidget: true, icon: { fa: 'fas fa-bone' }, needs: ['log'] },
  { id: 'scrying', name: 'Scrying', description: 'Which map to scry: the divination cards a Scrying Orb adds per map, against what the orb costs', group: 'economy', widgetTypes: ['woke-scrying'], icon: { fa: 'fas fa-eye', item: 'Scrying Orb' }, needs: ['prices'] },
  { id: 'boss-runs', name: 'Boss runs', description: 'Profit per boss kill', group: 'economy', widgetTypes: ['woke-boss-runs'], icon: { fa: 'fas fa-skull', mechanic: 'maven' }, needs: ['log', 'prices'], games: ['poe1', 'poe2'] },

  { id: 'map-mods', name: 'Map mods', description: 'Danger strip on price check, map regex, and map scan (reads hovered maps on screen)', poe2Description: 'Danger strip on price check, and map regex', group: 'mapping', widgetTypes: ['woke-map-mods'], icon: { fa: 'fas fa-map', item: 'Nightmare Map' }, needs: ['hotkeys', 'ocr'], games: ['poe1', 'poe2'] },
  { id: 'session-story', name: 'Session story', description: 'A summary card when you log off, a per map run toast, and your map history', group: 'mapping', widgetTypes: ['woke-session-story'], icon: { fa: 'fas fa-moon', item: NIGHT_ART }, needs: ['log'], games: ['poe1', 'poe2'] },
  { id: 'death-recap', name: 'Death recap', description: 'Where you died, and the mods of maps you checked', group: 'mapping', widgetTypes: ['woke-death-recap'], icon: { fa: 'fas fa-skull', item: 'Portal Scroll' }, needs: ['log'], games: ['poe1', 'poe2'] },
  { id: 'runeshape-scan', name: 'Expedition Solver', description: 'PoE 2: marks the gilded runes worth carrying, prices the rewards and rates Island Rumours', group: 'mapping', widgetTypes: ['woke-runeshape-scan'], icon: { fa: 'fas fa-gem', mechanic: 'runeshape' }, needs: ['ocr', 'hotkeys', 'prices'], games: ['poe2'] },
  { id: 'essence-scan', name: 'Essence scan', description: 'Reads essence monoliths and flags MEDS', group: 'mapping', widgetTypes: ['woke-essence-scan'], icon: { fa: 'fas fa-flask', mechanic: 'essence' }, needs: ['ocr', 'hotkeys', 'prices', 'log'] },
  { id: 'loot-filter', name: 'Loot filter editor', description: 'Your own filter priced daily; Alt+F on a drop opens its rule', group: 'mapping', widgetTypes: ['woke-loot-filter'], icon: { fa: 'fas fa-filter', item: 'Orb of Scouring' }, needs: ['log', 'hotkeys'], games: ['poe1', 'poe2'] },
  { id: 'atlas', name: 'Atlas strategies', description: 'Atlas tree, Threads and regex per strategy', group: 'mapping', widgetTypes: ['woke-atlas-strategies'], icon: { fa: 'fas fa-globe', src: '/images/art/atlas-maps-wheel.png' }, needs: ['network', 'prices'] },
  { id: 'mechanics', name: 'League mechanics', description: 'Prices and picks for each league mechanic', group: 'mapping', widgetTypes: ['woke-mechanics'], icon: { fa: 'fas fa-puzzle-piece', mechanic: 'incursion' }, needs: ['log', 'prices'], games: ['poe1', 'poe2'] },

  { id: 'campaign', name: 'Campaign', description: 'Next steps for the act you are in', group: 'campaign', widgetTypes: ['woke-campaign'], icon: { fa: 'fas fa-route', src: '/images/art/admiral-darnaws-papers.png' }, needs: ['log'], games: ['poe1', 'poe2'] },
  { id: 'run-timer', name: 'Run timer', description: 'Act splits and personal bests', group: 'campaign', widgetTypes: ['woke-run-timer'], icon: { fa: 'fas fa-stopwatch' }, needs: ['log'], games: ['poe1', 'poe2'] },
  { id: 'lab', name: 'Lab layouts', description: "Today's poelab layout and reset countdown", group: 'campaign', widgetTypes: ['woke-lab'], icon: { fa: 'fas fa-dungeon', mechanic: 'lab' }, needs: ['hotkeys'] },
  { id: 'lab-gems', name: 'Lab gems', description: 'Divine Font gem values by colour', group: 'campaign', widgetTypes: ['woke-lab-gems'], icon: { fa: 'fas fa-gem', item: "Gemcutter's Prism" }, needs: ['poll'] },
  { id: 'challenges', name: 'Challenge guide', description: 'League challenge guide with your progress', group: 'campaign', widgetTypes: ['woke-challenges'], icon: { fa: 'fas fa-trophy', src: '/images/art/ez-myrae-tome.png' }, needs: ['hotkeys', 'network', 'account'] },

  { id: 'pob-builds', name: 'PoB builds', description: 'Your Path of Building folder', group: 'builds', widgetTypes: ['woke-pob-builds'], icon: { fa: 'fas fa-diagram-project', item: 'Enlighten Support' }, needs: [], games: ['poe1', 'poe2'] },
  { id: 'trade-searches', name: 'Trade searches', description: 'Saved trade site searches', group: 'builds', widgetTypes: ['woke-trade-searches'], icon: { fa: 'fas fa-search-dollar', currency: 'exalted' }, needs: ['hotkeys'], games: ['poe1', 'poe2'] },
  { id: 'trade', name: 'Trades', description: 'Trade whispers, quick replies and a sales log', group: 'builds', widgetTypes: ['woke-trade'], icon: { fa: 'fas fa-handshake', src: '/images/art/bust-of-emperor-caspiro.png' }, needs: ['log', 'hotkeys', 'prices'], games: ['poe1', 'poe2'] },
  { id: 'megalo', name: 'Jewel searcher', description: 'Trade searches for jewels that roll notables or Affinities: Megalomaniac, Forbidden Flame and Flesh, Pale Sovereign\'s Demand', group: 'builds', widgetTypes: ['woke-megalo'], icon: { fa: 'fas fa-circle-nodes', item: 'Medium Cluster Jewel' }, needs: [], games: ['poe1', 'poe2'] },
  { id: 'craft', name: 'Craft', description: 'Hover an item and press Alt + C: its tiers, free slots, and what each currency, essence and omen can add, with chances', group: 'builds', widgetTypes: ['woke-craft'], icon: { fa: 'fas fa-hammer', item: 'Exalted Orb' }, needs: ['hotkeys'], games: ['poe1', 'poe2'] },
  { id: 'watchers-eye', name: "Watcher's Eye finder", description: "Every Watcher's Eye mod for the auras you run, picked and priced in one search", group: 'builds', widgetTypes: ['woke-watchers-eye'], icon: { fa: 'fas fa-eye', item: "Watcher's Eye" }, needs: [] },
  { id: 'regex-library', name: 'Regex library', description: 'Saved stash search strings', group: 'builds', widgetTypes: ['woke-regex-library'], icon: { fa: 'fas fa-search', mechanic: 'stash' }, needs: ['hotkeys'], games: ['poe1', 'poe2'] },

  // APT features: only their hotkeys can be switched off.
  { id: 'apt-price-check', name: 'Price check hotkeys', description: 'Check an item under the cursor', group: 'apt', widgetTypes: [], icon: { fa: 'fas fa-coins', currency: 'chaos' }, needs: ['hotkeys'], games: ['poe1', 'poe2'] },
  { id: 'apt-item-info', name: 'Item info hotkeys', description: 'Item info, wiki, poedb, Craft of Exile, similar items', group: 'apt', widgetTypes: [], icon: { fa: 'fas fa-info-circle', item: 'Scroll of Wisdom' }, needs: ['hotkeys'], games: ['poe1', 'poe2'] }
])

// Retired for now (Guy, Nov 2026): kept off every list (launcher, dock,
// Ctrl+Space, Settings, presets) with their code and saved data left alone.
// Their placed windows stay in config but are never mounted, so their hotkeys
// stay unregistered. To bring one back, move its entry into MODULES and drop
// its widget type from removedTypes below.
export const RETIRED_MODULES: ModuleDef[] = [
  // Folded into Map mods (WOKEPOET-458): its keys moved there (Config.ts
  // foldMapScan), so it isn't coming back as its own tool.
  { id: 'map-scan', name: 'Map scan', description: 'Reads map tooltips on screen', group: 'mapping', widgetTypes: ['woke-map-scan'], icon: { fa: 'fas fa-crosshairs', mechanic: 'map' }, needs: ['ocr', 'hotkeys'] }
]
// Tools deleted for good (Guy 2026-11-26): Farming, League investments and the
// Wealthy Exile window. Their placed windows and saved data stay in config, never mounted.
// The Forbidden pair finder (Dec 2026) is the Jewel searcher's Forbidden tab
// now: its window is never mounted, and its config keeps that tab's state
// (forbidden/open.ts forbiddenConfig).
const DELETED_TYPES = ['woke-farming', 'woke-league-invest', 'woke-wealthy-exile', 'woke-forbidden']
const retiredTypes = new Set([...RETIRED_MODULES.flatMap(m => m.widgetTypes), ...DELETED_TYPES])
export function isRetiredWidgetType (wmType: string): boolean {
  return retiredTypes.has(wmType)
}

export interface Preset {
  id: string
  label: string
  // Woke modules switched on; APT features are left as they are.
  on: string[] | 'all'
  // The games it's offered in (none = PoE 1 only, as ModuleDef.games). In
  // PoE 2 a list keeps only the tools PoE 2 has (MODULES is that game's), so
  // a tool joins PoE 2's Mapper, Leveling or Trader once it's ported.
  games?: Game[]
}

export const PRESETS: Preset[] = [
  { id: 'everything', label: 'Everything', on: 'all', games: ['poe1', 'poe2'] },
  { id: 'mapper', label: 'Mapper', on: ['market', 'stacked-decks', 'session-analytics', 'boss-runs', 'map-mods', 'death-recap', 'session-story', 'essence-scan', 'loot-filter', 'atlas', 'mechanics', 'wickerman', 'trade-searches', 'trade', 'regex-library', 'megalo', 'watchers-eye', 'scrying'], games: ['poe1', 'poe2'] },
  { id: 'leveling', label: 'Leveling', on: ['campaign', 'run-timer', 'lab', 'challenges', 'pob-builds', 'regex-library', 'wickerman', 'megalo'], games: ['poe1', 'poe2'] },
  { id: 'trader', label: 'Trader', on: ['market', 'lab-gems', 'scarab-flip', 'disenchant', 'soul-cores', 'stacked-decks', 'trade-searches', 'trade', 'regex-library', 'megalo', 'watchers-eye'], games: ['poe1', 'poe2'] },
  { id: 'price-check-only', label: 'Price check only', on: [], games: ['poe1', 'poe2'] }
]

// Stored in config.json as `woke`.
// Woke's own config version, kept apart from APT's configVersion (that one
// stays upstream's numbering). Raise it with a fix-up in Config.ts that
// mustn't run twice.
export const WOKE_CONFIG_VERSION = 5

export interface WokeModulesConfig {
  setupDone: boolean
  // WOKE_CONFIG_VERSION this config was last upgraded to; unset before 1.
  version?: number
  off: string[]
  // Hides (and shows again) every toolkit panel at once.
  hideAllHotkey?: string | null
  // The loot filter editor has been put on the overlay once (Config.ts).
  lootFilterSeeded?: boolean
  // The Loot tab has been switched on once for every filter profile, when
  // NeverSink's tab was retired (Config.ts, loot-filter/widget.ts lootOnForAll).
  lootOnByDefault?: boolean
  // Every loot filter has been moved onto our own base once (Config.ts).
  ownBaseByDefault?: boolean
  // The essence scan widget has been put on the overlay once (Config.ts).
  essenceScanSeeded?: boolean
  // The same for Runeshape scan.
  runeshapeScanSeeded?: boolean
  // Icon dock position and switches (dock/dock.ts).
  dock?: DockConfig
  // Price check: dust per chaos and a "disenchant it" verdict for uniques,
  // at `line` dust per chaos or more. Off unless switched on.
  disenchantVerdict?: { on: boolean, line: number }
  // Price check: swappable-mod families switched on or off, and the highlight limit (harvest-swap/).
  harvestSwap?: HarvestSwapConfig
  // The league list from the last launch that read it, and every league seen,
  // so a failed read keeps a league and a new one can be offered (Leagues.ts).
  leagues?: { list: string[], known: string[] }
  // PoE 2's own league pick and lists (background/Leagues.ts), apart from PoE 1's.
  // clientLog/gameConfig: PoE 2's hand-picked paths (game-paths.ts).
  // defaultCurrency: PoE 2's default listing currency (price-check/trade/poe2-currency.ts).
  poe2?: { leagueId?: string, leagues?: { list: string[], known: string[] }, clientLog?: string | null, gameConfig?: string | null, defaultCurrency?: string | null, smallUnit?: 'ex' | 'chaos' }
  // The unit prices read in, per game (ui/price-unit.ts). Unset: PoE 1 chaos, PoE 2 poe2.smallUnit or exalts.
  priceUnit?: { poe1?: 'chaos' | 'div', poe2?: 'ex' | 'chaos' | 'div' }
  // First-run help in the overlay (tab-bar/welcome.ts). Set when the setup
  // window finishes for the first time; older configs never get it.
  welcome?: WelcomeState
  // What's new lines (tab-bar/news.ts) the player has pointed at.
  seenNews?: string[]
  // What's new switched off: no dock icon, no NEW seals, no count (tab-bar/news.ts).
  newsOff?: boolean
  // The What's new group last opened in the dock card.
  newsOpen?: string
  // What time every per hour counts (shared/rate-time.ts); unset: carried over.
  rateTime?: RateTime
  // Net worth's per hour and today count price moves on what you hold too
  // (net-worth/inflation.ts); unset: loot only.
  inflation?: boolean
  // Tips for hidden gestures: shown, retired, switched off (shared/hints.ts).
  hints?: HintsConfig
}

export interface WelcomeState {
  // The welcome card still shows on the next overlay open.
  due: boolean
  // Overlay opens left that name the rail's buttons beside them.
  labelOpens: number
}

interface ConfigLike {
  woke?: WokeModulesConfig
  widgets: Array<{ wmType: string }>
}

const moduleByWidget = shallowReactive(new Map<string, ModuleDef>())
for (const m of MODULES) for (const t of m.widgetTypes) moduleByWidget.set(t, m)
// Widget types of a module that was removed: their placed widgets stay in
// config but count as off (not mounted, no hotkeys).
// Opt-in widget types start out removed, so a widget placed while the stash
// reader was on stays off after a restart with it off (addModule clears it).
// woke-market: a dev build's separate Market window, folded into Market's tabs.
// Retired modules (RETIRED_MODULES) count as removed for good.
const removedTypes = reactive(new Set<string>(['woke-net-worth', 'woke-market', ...retiredTypes]))
const optInIds = reactive(new Set<string>())

// Opt-in modules (the stash reader, personal.ts) join the list when turned on,
// and only then.
// Modules the current game has (game.ts). Others are taken off every list,
// opt-in ones that join later included.
// They count as off everywhere (hotkeys, price check strips, Ctrl+Space),
// and presets still decide them for the other game (hiddenByGame).
let moduleAllowed: (def: ModuleDef) => boolean = () => true
// The ids moduleAllowed let in, for checks by id (null: every id).
let allowedIds: Set<string> | null = null
let gameLimited = false
// A woke tool this game doesn't have: not offered at all, not even as a
// switched-off row (All tools listed PoE 1's tools as Off in PoE 2). Opt-in
// tools not turned on count too, which is right while PoE 2 has none.
export function isHiddenByGame (wmType: string): boolean {
  return hiddenTypes.has(wmType) || (gameLimited && wmType.startsWith('woke-') && !moduleByWidget.has(wmType))
}
const hiddenByGame: ModuleDef[] = []
// Windows of the tools taken off, by type.
const hiddenTypes = new Set<string>()
// `whole`: false in PoE 1, which takes off only its few PoE 2-only tools and
// leaves opt-in tools as they are.
export function limitModules (allowed: (def: ModuleDef) => boolean, whole = true) {
  moduleAllowed = allowed
  allowedIds = new Set(MODULES.filter(allowed).map(m => m.id))
  if (whole) gameLimited = true
  for (const m of MODULES.filter(m => !allowed(m))) {
    if (!m.optIn) hiddenByGame.push(m)
    for (const t of m.widgetTypes) hiddenTypes.add(t)
    removeModule(m.id)
  }
}

// False for a tool the current game doesn't have (game.ts).
export function isModuleAllowed (id: string): boolean { return !allowedIds || allowedIds.has(id) }

export function addModule (def: ModuleDef, after?: string) {
  if (MODULES.some(m => m.id === def.id) || !moduleAllowed(def)) return
  allowedIds?.add(def.id)
  const at = after ? MODULES.findIndex(m => m.id === after) : -1
  MODULES.splice(at >= 0 ? at + 1 : MODULES.length, 0, def)
  if (def.optIn) optInIds.add(def.id)
  for (const t of def.widgetTypes) {
    moduleByWidget.set(t, def)
    removedTypes.delete(t)
  }
}

export function removeModule (id: string) {
  const at = MODULES.findIndex(m => m.id === id)
  if (at < 0) return
  const [def] = MODULES.splice(at, 1)
  optInIds.delete(def.id)
  for (const t of def.widgetTypes) {
    moduleByWidget.delete(t)
    removedTypes.add(t)
  }
}

export function isModuleOn (config: ConfigLike, id: string): boolean {
  if (allowedIds && !allowedIds.has(id)) return false
  if (optInIds.has(id)) return true
  return !config.woke?.off.includes(id)
}

// Core APT widgets (no module) are always on.
export function isWidgetTypeOn (config: ConfigLike, wmType: string): boolean {
  if (removedTypes.has(wmType)) return false
  const m = moduleByWidget.get(wmType)
  return !m || isModuleOn(config, m.id)
}

export function widgetCount (config: ConfigLike, m: ModuleDef): number {
  return config.widgets.filter(w => m.widgetTypes.includes(w.wmType)).length
}

// A module "runs" when it is on and at least one of its widgets is placed.
// One with no widgets (APT features, additions to other tools) runs while on.
export function isModuleRunning (config: ConfigLike, m: ModuleDef): boolean {
  if (!isModuleOn(config, m.id)) return false
  return m.group === 'apt' || m.widgetTypes.length === 0 || !!m.runsWithoutWidget || widgetCount(config, m) > 0
}

export function modulesNeeding (config: ConfigLike, need: ModuleNeed): ModuleDef[] {
  return MODULES.filter(m => m.needs.includes(need) && isModuleRunning(config, m))
}

// The woke modules a preset leaves off.
function presetOff (preset: Preset): string[] {
  return preset.on === 'all'
    ? []
    : [...MODULES, ...hiddenByGame].filter(m => m.group !== 'apt' && !m.optIn && !(preset.on as string[]).includes(m.id)).map(m => m.id)
}

// The preset whose tools are the ones switched on, if any. A list also names
// tools this game doesn't have (Mapper's Atlas strategies in PoE 2): those
// don't count.
export function activePreset (off: readonly string[], presets: readonly Preset[]): Preset | undefined {
  const listed = MODULES.filter(m => m.group !== 'apt' && !m.optIn).map(m => m.id)
  return presets.find(p => listed.every(id => (p.on === 'all' || p.on.includes(id)) === !off.includes(id)))
}

export function applyPreset (config: ConfigLike & { woke: WokeModulesConfig }, preset: Preset) {
  // Kept as they are: APT features, and modules not listed in this game
  // (game.ts), so a preset picked in PoE 2 leaves PoE 1's tools alone.
  const kept = config.woke.off.filter(id => id.startsWith('apt-') || !MODULES.some(m => m.id === id))
  config.woke.off = [...kept, ...presetOff(preset)]
}

// A fresh config starts on this preset (Guy, 2026-12-23; Mapper before): setup's "Which tools do you want?" opens on it, and so does
// anyone who skips setup. Configs that already have a module choice keep it.
export const FIRST_PRESET = 'everything'

export function setModuleOn (config: ConfigLike & { woke: WokeModulesConfig }, id: string, on: boolean) {
  const off = config.woke.off.filter(x => x !== id)
  if (!on) off.push(id)
  config.woke.off = off
}

// Default titles that saved configs may still hold. A title you typed stays.
const OLD_DEFAULT_TITLES: Record<string, string> = {
  'woke-market-tracker|Market tracker': 'Market',
  'woke-map-mods|Map mod checker': 'Map mods',
  'woke-campaign|Campaign tracker': 'Campaign',
  'woke-run-timer|Campaign run timer': 'Run timer',
  'woke-runeshape-scan|Runeshape scan': 'Expedition Solver'
}

export function renameOldDefaultTitles (widgets: Array<{ wmType: string, wmTitle?: string }>) {
  for (const w of widgets) {
    const title = OLD_DEFAULT_TITLES[`${w.wmType}|${w.wmTitle}`]
    if (title) w.wmTitle = title
  }
}

export function ensureWokeConfig<T extends ConfigLike> (config: T): T & { woke: WokeModulesConfig } {
  // A new config needs none of Config.ts's one-time upgrades.
  config.woke ??= { setupDone: false, version: WOKE_CONFIG_VERSION, off: presetOff(PRESETS.find(p => p.id === FIRST_PRESET)!) }
  return config as T & { woke: WokeModulesConfig }
}

// Drops hotkeys of APT features that are switched off.
export function filterAptShortcuts (config: ConfigLike, actions: ShortcutAction[]): ShortcutAction[] {
  const priceCheck = isModuleOn(config, 'apt-price-check')
  const itemInfo = isModuleOn(config, 'apt-item-info')
  const ITEM_INFO_TARGETS = ['item-check', 'open-wiki', 'open-craft-of-exile', 'open-poedb', 'search-similar']
  return actions.filter(({ action }) => {
    if (action.type === 'copy-item' && action.target === 'price-check') return priceCheck
    if (action.type === 'trigger-event' && action.target === PRICE_PIN_TARGET) return priceCheck
    if (action.type === 'copy-item' && ITEM_INFO_TARGETS.includes(action.target)) return itemInfo
    if (action.type === 'trigger-event' && action.target === BOOKMARKS_TARGET) return itemInfo
    return true
  })
}

// Whether main should tail Client.txt. Before setup is done every module counts as on.
export function needsGameLog (config: ConfigLike): boolean {
  return modulesNeeding(config, 'log').length > 0
}
