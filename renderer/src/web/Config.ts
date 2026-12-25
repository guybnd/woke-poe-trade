import { reactive as deepReactive, shallowRef, toRaw, watch } from 'vue'
import { configForDisk } from './woke/shared/config-disk'
import { hostConfigOf } from './config/host'
import { applyConfig } from './woke/shared/apply-config'
import { inNativeApp, windowIsNative } from './woke/shared/native'
import { Host } from '@/web/background/IPC'
import type { HostConfig } from '@ipc/types'
import { mergeSettingsText } from '@ipc/merge-settings'
import type * as widget from './overlay/widgets'
import { nextWidgetId } from './overlay/next-id'
import { LOOT_FILTER_TYPE, lootOnForAll, seedLootFilterWidget } from './woke/loot-filter/widget'
import { addEssenceScanWidget } from './woke/essence-scan/widget'
import { addRuneshapeScanWidget } from './woke/runeshape/widget'
import { ensureWokeConfig, isModuleOn, isRetiredWidgetType, WOKE_CONFIG_VERSION } from './woke/modules'
import { MAP_CHECK_TYPE, initMapCheckWidget } from './woke/map-mods/map-check'
import { foldIntoSessions, initAnalyticsWidget } from './woke/analytics/widget'
import { ANALYTICS_TYPE } from './woke/analytics/types'
import { STACKED_DECKS_TYPE, initStackedDecksWidget } from './woke/stacked-decks/deck'
import { POE_RE_TYPE, initPoeReWidget } from './woke/regex-library/poe-re-widget'
import { MEGALO_TYPE, initMegaloWidget } from './woke/megalo/widget'
import { FORBIDDEN_TYPE, initForbiddenWidget } from './woke/forbidden/widget'
import { SCRYING_TYPE, initScryingWidget } from './woke/scrying/widget'
import { WATCHERS_EYE_TYPE, initWatchersEyeWidget } from './woke/watchers-eye/widget'
import { CRAFT_TYPE, initCraftWidget, moveCraftKey } from './woke/craft/widget'
import type { CraftWidget } from './woke/craft/widget'
import { SEARCH_TYPE, initSearchWidget } from './woke/search/widget'
import { moveStashSearchToLibrary } from './woke/regex-library/apt-import'
import { renameQuantityStarter } from './woke/regex-library/widget'
import type { RegexEntry } from './woke/regex-library/widget'
import { carryRewordedRatings } from './woke/map-mods/rules'
import type { ModRating } from './woke/map-mods/rules'
import { dropSellFor } from './woke/scarab-flip/widget'
import type { WokeModulesConfig } from './woke/modules'
import type { ItemCheckWidget } from './item-check/widget'
import { registry as widgetRegistry } from './overlay/widget-registry.js'
import { keepZorderUnderCap } from './overlay/zorder'

const _config = shallowRef<Config | null>(null)
// woke: dev server only (Vite drops it from the packaged build). Twice on
// 22 Dec 2026 a fresh dev start loaded this module a second time, as
// Config.ts?t=..., without reloading the page: panels loaded after that read
// the new copy's empty settings and the overlay stayed blank ("reading
// 'widgets'"). A second copy in the same page now reloads it, and the fresh
// page starts with one copy again. At most once in 30 s, so a page that loads
// two copies on every start can't reload forever.
if (import.meta.hot) {
  const page = window as unknown as { __wokeConfigUrl?: string }
  if (page.__wokeConfigUrl && page.__wokeConfigUrl !== import.meta.url) {
    const KEY = 'woke-config-copy-reload'
    const last = Number(sessionStorage.getItem(KEY) ?? 0)
    if (Date.now() - last > 30_000) {
      sessionStorage.setItem(KEY, String(Date.now()))
      console.warn(`[config] second copy of Config.ts (${import.meta.url}), reloading the page`)
      location.reload()
    } else {
      console.error(`[config] second copy of Config.ts again (${import.meta.url}) right after a reload: not reloading again`)
    }
  }
  page.__wokeConfigUrl ??= import.meta.url
}
// The settings as last saved for every page, as JSON: comparing text is far
// cheaper than a deep compare of the ~1 MB object. Null when a quiet save has
// put something else in the file since.
let _lastSavedText: string | null = null
// woke: main echoes every save to every page, this one included. Our own echo
// is older than what we hold (a panel mounting after the save has set itself
// up since), so taking it would undo that.
const _ownSavesInFlight: string[] = []
// The settings this page's copy was made from: as it last loaded, saved or was
// sent them. What it holds beyond that is its own change.
let _had: string | null = null
// The same as this page held it before anyone changed something, when that's
// another text: brought to today's shape, with the defaults its tools fill in.
let _from: string | null = null
// The newest that main is known to have: what it sent. And `_from` of that.
let _told: string | null = null
let _toldFrom: string | null = null
function heard (contents: string | null) {
  _told = contents
  _toldFrom = null
}
export function setConfigHad (contents: string | null, from: string | null = null) {
  _had = contents
  _from = from
}
let _touched = false
/** The page has just started: nothing in its settings is a change yet. */
export function configStarted () {
  for (const e of ['pointerdown', 'keydown']) window.addEventListener(e, () => { _touched = true }, { capture: true, once: true })
  configFilledIn()
}
/** The start's tools have filled in what the file didn't have (an update, a
 *  game's first start). No change of this page's either, unless someone was quicker. */
export function configFilledIn () {
  if (_had == null || _touched) return
  const text = JSON.stringify(toRaw(_config.value))
  _from = text === _had ? null : text
  _toldFrom = _from
}
/** Settings text of another page the way this one holds it, with this start's game on top. */
export function configHeard (): Config {
  const config = JSON.parse(_had!) as Config
  for (const fn of _onConfigTaken) fn(config)
  return config
}

export function AppConfig (): Config
export function AppConfig<T extends widget.Widget> (type: string): T | undefined
export function AppConfig (type?: string) {
  if (!type) {
    return _config.value!
  } else {
    return _config.value!.widgets.find(w => w.wmType === type)
  }
}

export function updateConfig (updates: Config) {
  const next = JSON.parse(JSON.stringify(updates)) as Config
  for (const fn of _onConfigTaken) fn(next)
  // In place, so what a mounted window holds of it stays the live config.
  if (_config.value) applyConfig(_config.value, next)
  else _config.value = deepReactive(next)
  applyFontSize()
}

// woke: runs on every config taken in (the load, another window's save,
// Settings), before it is this page's, and once now: per-game parts follow
// this start's game (game.ts).
const _onConfigTaken: Array<(config: Config) => void> = []
export function onConfigTaken (fn: (config: Config) => void) {
  _onConfigTaken.push(fn)
  if (_config.value) fn(_config.value)
}

// The root font size sizes the price check, map check and settings window
// (they are in rem): Settings > Look > Price check window size.
export function rootFontPx (): number {
  return _config.value?.fontSize ?? 16
}

function applyFontSize () {
  if (!_config.value || typeof document === 'undefined') return
  document.documentElement.style.fontSize = `${rootFontPx()}px`
  // The same as a factor, for the text in those windows (theme.css
  // [data-w-window-sized]) and the tooltips they open (tooltip.ts tipZoom).
  document.documentElement.style.setProperty('--w-window-size', String(rootFontPx() / 16))
}
// Also when the price check's palette changes the size: the save (and its
// echo) waits until the price check closes.
watch(() => _config.value?.fontSize, applyFontSize)

export function saveConfig (opts?: { isTemporary: boolean }) {
  const rawConfig = toRaw(_config.value!)
  if (rawConfig.widgets.some(w => w.wmZorder === 'exclusive' && w.wmWants === 'show' && !windowIsNative(w.wmType))) {
    return
  }

  // One pass over the raw object: the config is about 1 MB with the loot
  // filter's history, and going through the reactive proxies costs ~10x more.
  const contents = JSON.stringify(rawConfig)
  if (contents !== _lastSavedText) {
    _ownSavesInFlight.push(contents)
    sendSave({ contents, isTemporary: opts?.isTemporary ?? false })
  }
}

// Every save goes out here, a quiet one too, so the next knows if it's needed.
function sendSave (payload: { contents: string, isTemporary: boolean, quiet?: boolean }) {
  if (!payload.quiet) _lastSavedText = payload.contents
  // The other pages weren't told of this one: the next save has to go out,
  // also when it's back to what they were told last.
  else if (payload.contents !== _lastSavedText) _lastSavedText = null
  Host.sendEvent({ name: 'CLIENT->MAIN::save-config', payload: { ...payload, ...(inNativeApp() ? { had: null } : { had: _had, ...(_from != null && { from: _from }) }) } })
  setConfigHad(payload.contents)
}

// woke: for a window that can't close to save (Settings), and for quitting. The
// page isn't told, since that would swap its config and close Settings.
export function saveConfigQuietly () {
  sendSave({ contents: configForDisk(AppConfig(), inNativeApp()), isTemporary: false, quiet: true })
}

// Runs just before the save on quit: a window with edits still on a timer.
export const beforeQuitSave = new Set<() => void>()

export function pushHostConfig () {
  Host.sendEvent({
    name: 'CLIENT->MAIN::update-host-config',
    payload: getConfigForHost()
  })
}

// Runs when another page's save has replaced the config this page holds. Not on
// the echo of our own save: nothing changes then.
export const configReplaced = new Set<() => void>()

export async function initConfig () {
  Host.onEvent('MAIN->CLIENT::config-changed', (e) => {
    const own = _ownSavesInFlight.indexOf(e.contents)
    if (own !== -1) {
      // Echoes come back in order, so earlier ones were lost or already seen.
      _ownSavesInFlight.splice(0, own + 1)
      heard(e.contents)
      // Settings changes the size in place; the echo was what applied it.
      applyFontSize()
      return
    }
    // Another page's save replaces what we hold, our own sent changes too.
    // Our echoes after it bring them back, so apply those as before.
    _ownSavesInFlight.length = 0
    _lastSavedText = e.contents
    // What changed here and isn't saved yet stays: the next save has it.
    // In the native app's own windows its page script has done that (unsaved.js).
    const next = _had == null || inNativeApp() ? e.contents : mergeSettingsText(_from ?? _had, JSON.stringify(toRaw(_config.value)), e.contents)
    setConfigHad(e.contents)
    heard(e.contents)
    updateConfig(JSON.parse(next))
    for (const run of configReplaced) run()
  })

  // The setup window and browser tabs don't hold the newest settings.
  if (Host.isElectron && window.location.hash !== '#setup') {
    Host.onEvent('MAIN->CLIENT::config-flush', () => {
      for (const run of beforeQuitSave) run()
      saveConfigQuietly()
      Host.sendEvent({ name: 'CLIENT->MAIN::config-flushed', payload: undefined })
    })
  }

  // A save may not have got there, nor what others saved to here: this one has
  // all that changed since main was last heard.
  Host.onLineBack = () => {
    if (!_config.value) return
    setConfigHad(_told, _toldFrom)
    saveConfigQuietly()
  }

  const contents = await Host.getConfig()
  setConfigHad(contents)
  heard(contents)
  if (!contents) {
    updateConfig(defaultConfig())
    return
  }

  let config: Config
  try {
    config = JSON.parse(contents)
  } catch {
    updateConfig(defaultConfig())
    saveConfig({ isTemporary: true })
    return
  }

  // woke: a file from a newer version, or one the upgrade can't handle, stays
  // untouched: this run works on defaults or a best effort, saved elsewhere.
  const isNewer = config.configVersion > defaultConfig().configVersion
  try {
    updateConfig(upgradeConfig(config))
  } catch (e) {
    console.warn('[config] upgrade failed', e)
    updateConfig(defaultConfig())
    Host.configNotice.value = 'upgrade-failed'
    saveConfig({ isTemporary: true })
    return
  }
  if (isNewer) {
    Host.configNotice.value = 'newer'
    saveConfig({ isTemporary: true })
  }
}

/** The trade site and league list to ask, without the protocol. */
export const poeWebApi = () => 'www.pathofexile.com'

/** Everything the app saves. Main keeps it as text and reads only HostConfig. */
export interface Config {
  configVersion: number
  // The widgets on the overlay, each with its own settings.
  widgets: widget.Widget[]
  woke?: WokeModulesConfig

  // Always these: the app reads the English game only. 1.330.47 and older had
  // other languages and need them saved, so going back to one still works.
  language: 'en'
  realm: 'pc-ggg'
  useIntlSite: false

  // The game, and where its files are when they aren't in the usual place.
  leagueId?: string
  accountName: string
  windowTitle: string
  clientLog: string | null
  gameConfig: string | null

  // The overlay.
  overlayKey: string
  overlayBackground: string
  overlayBackgroundClose: boolean
  showAttachNotification: boolean
  fontSize: number
  // Fades and other motion; unset means on.
  animations?: boolean
  // An id from woke/ui/app-icon.ts; unset means the default.
  appIcon?: string

  // Hotkeys and the clipboard.
  commands: Array<{ text: string, hotkey: string | null, send: boolean }>
  restoreClipboard: boolean
  stashScroll: boolean
  logKeys: boolean
}

const command = (text: string, hotkey: string | null = null) => ({ text, hotkey, send: true })

// The Delve grid is gone, but its entry stays: 1.330.47 and older register no
// hotkeys at all when it's missing, so going back to one must find it.
const delveEntry = (wmId: number) =>
  ({ wmId, wmType: 'delve-grid', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['hide-on-focus', 'menu::skip'], toggleKey: null }) as widget.Widget

function defaultWidgets (): widget.Widget[] {
  const widgets = widgetRegistry.widgets.flatMap(({ widget: spec }) => {
    if (spec.instances === 'single') return [spec.initInstance!()]
    return spec.instances === 'multi' ? spec.defaultInstances?.() ?? [] : []
  // The Regex library took over the old stash search.
  }).filter(w => w.wmType !== 'stash-search')
  // Made in this version, so its key is already the one moveCraftKey gives.
  for (const w of widgets) if (w.wmType === CRAFT_TYPE) (w as CraftWidget).keysCV = true
  widgets.push(delveEntry(0))
  widgets.forEach((w, i) => { w.wmId = i + 1 })
  return widgets
}

export const defaultConfig = (): Config => ({
  configVersion: 18,
  widgets: defaultWidgets(),
  language: 'en',
  realm: 'pc-ggg',
  useIntlSite: false,
  accountName: '',
  windowTitle: 'Path of Exile',
  clientLog: null,
  gameConfig: null,
  overlayKey: 'Shift + Space',
  overlayBackground: 'rgba(129, 139, 149, 0.15)',
  overlayBackgroundClose: true,
  showAttachNotification: true,
  fontSize: 16,
  commands: [
    command('/hideout', 'F5'),
    command('/exit', 'F9'),
    command('@last ty'),
    command('/invite @last'),
    command('/tradewith @last'),
    command('/hideout @last')
  ],
  restoreClipboard: false,
  stashScroll: true,
  logKeys: false
})

// woke: settings text from the file in today's shape, as this page would load
// it; null when it can't be read or upgraded (the setup window merges into it).
export function upgradedConfig (contents: string | null): Config | null {
  if (!contents) return null
  try {
    const config = JSON.parse(contents) as Config
    if (!config || !Array.isArray(config.widgets) || config.configVersion > defaultConfig().configVersion) return null
    return upgradeConfig(config)
  } catch {
    return null
  }
}

// woke: APT's Stopwatch, Image strip and Delve grid are gone, however many
// copies there were, with what the rail keeps by their number: a number left
// free goes to the next window added. The pictures stay on disk.
const REMOVED_WIDGETS = ['timer', 'image-strip', 'delve-grid']
// eslint-disable-next-line @typescript-eslint/no-explicit-any
function dropRemovedWidgets (config: { widgets: Array<Record<string, any>> }) {
  // Kept without its key (delveEntry).
  let delve = config.widgets.find(w => w.wmType === 'delve-grid')
  if (delve) delve.toggleKey = null
  else config.widgets.push(delve = delveEntry(nextWidgetId(config.widgets as Array<{ wmId: number }>)))
  const gone = new Set(config.widgets.filter(w => REMOVED_WIDGETS.includes(w.wmType)).map(w => w.wmId as number))
  config.widgets = config.widgets.filter(w => w === delve || !gone.has(w.wmId))
  const rail = config.widgets.find(w => w.wmType === 'menu') as { pinned?: number[], labels?: Record<number, string> } | undefined
  if (rail?.pinned) rail.pinned = rail.pinned.filter(id => !gone.has(id))
  for (const id of gone) delete rail?.labels?.[id]
}

function upgradeConfig (_config: Config): Config {
  /* eslint-disable @typescript-eslint/no-explicit-any */
  const config = _config as Omit<Config, 'widgets'> & { widgets: Array<Record<string, any>> }

  // Every release of this app wrote version 18. The caller falls back to
  // defaults and leaves an older file as it is.
  if (config.configVersion < 18) throw new Error(`Settings version ${config.configVersion} is too old`)

  dropRemovedWidgets(config)

  // woke: Russian, Korean and Chinese are gone, with their trade sites.
  Object.assign(config, { language: 'en', realm: 'pc-ggg', useIntlSite: false } satisfies Partial<Config>)

  if (config.logKeys === undefined) {
    config.logKeys = false
  }

  const priceCheck = config.widgets.find(w => w.wmType === 'price-check') as widget.PriceCheckWidget
  if (priceCheck.merchantOnly === undefined) {
    priceCheck.merchantOnly = true
  }
  if (priceCheck.defaultCurrency === undefined) {
    priceCheck.defaultCurrency = null
  }

  // woke: the keys of tools that are gone would still count as taken below.
  for (const w of config.widgets) {
    if (isRetiredWidgetType(w.wmType)) for (const k of Object.keys(w)) if (/hotkey|key$/i.test(k)) w[k] = undefined
    // Map scan's, on Map mods.
    if (w.wmType === 'woke-map-mods') { delete w.scanHotkey; delete w.scanRollHotkey; delete w.scanAlertOnPass }
    // The stash outlines', on Flips.
    if (w.wmType === 'woke-scarab-flip') { delete w.stashHotkey; delete w.stashTotals }
  }
  // woke: item lookup bookmarks.
  {
    const itemCheck = config.widgets.find(w => w.wmType === 'item-check') as ItemCheckWidget
    itemCheck.bookmarksKey ??= null
    itemCheck.bookmarks ??= []
  }
  // woke: Session story and Death recap became part of Sessions.
  foldIntoSessions(config as unknown as Parameters<typeof foldIntoSessions>[0])
  // woke: single-instance windows are only created on a fresh config. One new
  // to this config stays off for anyone who has the module it follows off,
  // like "Price check only".
  {
    const woke = config as unknown as { woke?: WokeModulesConfig, widgets: Array<{ wmType: string }> }
    const singles: Array<[string, (wmId: number) => unknown, string?, string?]> = [
      [MAP_CHECK_TYPE, initMapCheckWidget],
      [ANALYTICS_TYPE, initAnalyticsWidget],
      [STACKED_DECKS_TYPE, initStackedDecksWidget, 'stacked-decks', 'farming'],
      [POE_RE_TYPE, initPoeReWidget],
      [MEGALO_TYPE, initMegaloWidget],
      [FORBIDDEN_TYPE, initForbiddenWidget],
      [SCRYING_TYPE, initScryingWidget, 'scrying', 'boss-runs'],
      [WATCHERS_EYE_TYPE, initWatchersEyeWidget, 'watchers-eye', 'megalo'],
      [CRAFT_TYPE, initCraftWidget]
    ]
    for (const [type, init, module, follows] of singles) {
      if (config.widgets.some(w => w.wmType === type)) continue
      config.widgets.push(init(nextWidgetId(config.widgets)) as typeof config.widgets[number])
      if (module && follows && woke.woke && !isModuleOn(woke, follows)) ensureWokeConfig(woke).woke.off.push(module)
    }
  }
  for (const w of config.widgets) {
    if (w.wmType === MEGALO_TYPE && w.wmFlags.includes('menu::skip')) w.wmFlags = w.wmFlags.filter((f: string) => f !== 'menu::skip')
  }
  // woke: Net worth's key to add the hovered item to a run is gone. It would
  // still count as taken when a tool below looks for a free one.
  for (const w of config.widgets) if (w.wmType === 'woke-net-worth') delete w.runHotkey
  // woke: the search hotkey. A key you already use elsewhere isn't taken over.
  if (!config.widgets.some(w => w.wmType === SEARCH_TYPE)) {
    const taken = [...JSON.stringify(config).matchAll(/"((?:[A-Z][a-z]+ \+ )+\w+)"/g)].map(m => m[1])
    taken.push(`${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`)
    config.widgets.push(initSearchWidget(nextWidgetId(config.widgets), taken))
  }
  // woke: the filter rule hotkey works without adding the editor first.
  // Once only, so one you removed stays removed.
  const modules = config as unknown as { woke?: WokeModulesConfig, widgets: Array<{ wmType: string }> }
  if (!modules.woke?.lootFilterSeeded && isModuleOn(modules, 'loot-filter')) {
    if (!config.widgets.some(w => w.wmType === LOOT_FILTER_TYPE)) {
      const taken = [...JSON.stringify(config).matchAll(/"((?:[A-Z][a-z]+ \+ )+\w+)"/g)].map(m => m[1])
      taken.push(`${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`)
      config.widgets.push(seedLootFilterWidget(nextWidgetId(config.widgets), taken))
    }
    ensureWokeConfig(modules).woke.lootFilterSeeded = true
  }
  // woke: the Loot tab is on for everyone once NeverSink's tab is gone.
  // Once only, so one you switch off stays off.
  const lootWidgets = config.widgets.filter(w => w.wmType === LOOT_FILTER_TYPE)
  if (!modules.woke?.lootOnByDefault && (lootWidgets.length || modules.woke)) {
    for (const w of lootWidgets) lootOnForAll(w as unknown as Parameters<typeof lootOnForAll>[0])
    ensureWokeConfig(modules).woke.lootOnByDefault = true
  }
  // woke: essence scan's on/off hotkey works once the module is on, without
  // adding the panel first. Once only, so one you removed stays removed.
  if (!modules.woke?.essenceScanSeeded && isModuleOn(modules, 'essence-scan')) {
    addEssenceScanWidget(config, `${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`)
    ensureWokeConfig(modules).woke.essenceScanSeeded = true
  }
  // woke: the same for Runeshape scan (PoE 2).
  if (!modules.woke?.runeshapeScanSeeded && isModuleOn(modules, 'runeshape-scan')) {
    addRuneshapeScanWidget(config, `${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`)
    ensureWokeConfig(modules).woke.runeshapeScanSeeded = true
  }
  // woke: Alt + C is the crafter: a Craft just added takes it from Craft of Exile.
  {
    const priceKey = `${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`
    const craft = config.widgets.find(w => w.wmType === CRAFT_TYPE) as unknown as CraftWidget | undefined
    const itemCheck = config.widgets.find(w => w.wmType === 'item-check') as unknown as { craftOfExileKey: string | null }
    if (craft && itemCheck) {
      const others = { ...config, widgets: config.widgets.filter(w => w !== craft as unknown) }
      const taken = [...JSON.stringify(others).matchAll(/"((?:[A-Z][a-z]+ \+ )+\w+)"/g)].map(m => m[1])
      taken.push(priceKey)
      moveCraftKey(craft, itemCheck, taken)
    }
  }
  // woke: map mod ratings follow mods the game has reworded.
  for (const w of config.widgets as Array<{ wmType: string, profiles?: Array<{ ratings?: Record<string, ModRating> }> }>) {
    if (w.wmType !== 'woke-map-mods') continue
    for (const p of w.profiles ?? []) if (p.ratings) carryRewordedRatings(p.ratings)
  }
  // woke: Stash search strings move into the Regex library.
  moveStashSearchToLibrary(config.widgets as Array<Record<string, any> & { wmId: number, wmType: string }>)
  // woke: the map quantity starter string reads 3.30's Atlas Drops line.
  renameQuantityStarter(config.widgets as Array<{ wmType: string, entries?: RegexEntry[] }>)
  dropSellFor(config.widgets as Array<{ wmType: string }>)
  // woke: the Forbidden pair finder is the Jewel searcher's Forbidden tab now.
  // Someone who had that searcher off but the finder on keeps the finder: the
  // Jewel searcher comes on, once.
  if (modules.woke && (modules.woke.version ?? 0) < 5 && modules.woke.off.includes('megalo') && !modules.woke.off.includes('forbidden')) {
    modules.woke.off = modules.woke.off.filter(id => id !== 'megalo')
  }
  // woke: panels whose z-order grew past the item tooltip's come back under it.
  keepZorderUnderCap(config.widgets as Array<{ wmZorder: number | 'exclusive' | null }>)
  // woke: the fix-ups above are safe to rerun. One that isn't checks
  // `(modules.woke.version ?? 0) < N`, runs once, and WOKE_CONFIG_VERSION goes to N.
  if (modules.woke) modules.woke.version = Math.max(modules.woke.version ?? 0, WOKE_CONFIG_VERSION)
  /* eslint-enable */

  return config as unknown as Config
}

export function getConfigForHost (): HostConfig {
  return hostConfigOf(AppConfig())
}
