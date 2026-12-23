import { reactive as deepReactive, shallowRef, toRaw, watch } from 'vue'
import { configForDisk } from './woke/shared/config-disk'
import { applyConfig } from './woke/shared/apply-config'
import { Host } from '@/web/background/IPC'
import { isPoe2Data } from '@/assets/data'
import { gamePath } from './woke/game-paths'
import { HostConfig, ShortcutAction } from '@ipc/types'
import type * as widget from './overlay/widgets'
import { wokeGlobalShortcuts, wokeShortcutsFor } from './woke/shortcuts'
import { LOOT_FILTER_TYPE, lootOnForAll, seedLootFilterWidget } from './woke/loot-filter/widget'
import { addEssenceScanWidget } from './woke/essence-scan/widget'
import { addRuneshapeScanWidget, moveRuneshapeKeys } from './woke/runeshape/widget'
import type { RuneshapeScanWidget } from './woke/runeshape/widget'
import { ensureWokeConfig, renameOldDefaultTitles, filterAptShortcuts, isModuleOn, needsGameLog, WOKE_CONFIG_VERSION } from './woke/modules'
import { MAP_CHECK_TYPE, initMapCheckWidget } from './woke/map-mods/map-check'
import { DEATH_RECAP_TYPE, initDeathRecapWidget } from './woke/death-recap/widget'
import { SESSION_STORY_TYPE, initSessionStoryWidget } from './woke/session-story/widget'
import { STACKED_DECKS_TYPE, initStackedDecksWidget } from './woke/stacked-decks/deck'
import { POE_RE_TYPE, initPoeReWidget } from './woke/regex-library/poe-re-widget'
import { MEGALO_TYPE, initMegaloWidget } from './woke/megalo/widget'
import { FORBIDDEN_TYPE, initForbiddenWidget } from './woke/forbidden/widget'
import { SCRYING_TYPE, initScryingWidget } from './woke/scrying/widget'
import { WATCHERS_EYE_TYPE, initWatchersEyeWidget } from './woke/watchers-eye/widget'
import { CRAFT_TYPE, initCraftWidget, moveCraftKey } from './woke/craft/widget'
import type { CraftWidget } from './woke/craft/widget'
import { keysTakenOutsideScans, moveToScanKey } from './woke/shared/scan-key'
import { SEARCH_TYPE, initSearchWidget, moveSearchKey } from './woke/search/widget'
import type { SearchWidget } from './woke/search/widget'
import { moveStashSearchToLibrary } from './woke/regex-library/apt-import'
import { renameQuantityStarter } from './woke/regex-library/widget'
import type { RegexEntry } from './woke/regex-library/widget'
import { carryRewordedRatings } from './woke/map-mods/rules'
import type { ModRating } from './woke/map-mods/rules'
import { movePopupsToNewSpot } from './woke/ui/window-anchor'
import { foldMarketWindow } from './woke/market/widget'
import { foldMapScan } from './woke/map-mods/scan'
import type { WokeModulesConfig } from './woke/modules'
import type { ItemCheckWidget } from './item-check/widget'
import { BOOKMARKS_TARGET } from './woke/item-lookup/lookup'
import { registry as widgetRegistry } from './overlay/widget-registry.js'
import { keepZorderUnderCap } from './overlay/zorder'
import { PRICE_PIN_TARGET } from './price-check/pin'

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
  if (rawConfig.widgets.some(w => w.wmZorder === 'exclusive' && w.wmWants === 'show')) {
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
  Host.sendEvent({ name: 'CLIENT->MAIN::save-config', payload })
}

// woke: for a window that can't close to save (Settings), and for quitting. The
// page isn't told, since that would swap its config and close Settings.
export function saveConfigQuietly () {
  sendSave({ contents: configForDisk(AppConfig()), isTemporary: false, quiet: true })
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
      // Settings changes the size in place; the echo was what applied it.
      applyFontSize()
      return
    }
    // Another page's save replaces what we hold, our own sent changes too.
    // Our echoes after it bring them back, so apply those as before.
    _ownSavesInFlight.length = 0
    _lastSavedText = e.contents
    updateConfig(JSON.parse(e.contents))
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

  const contents = await Host.getConfig()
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

export function poeWebApi (poe2 = isPoe2Data()) {
  const { language, useIntlSite } = AppConfig()
  // woke: PoE 2's trade site and its English-only data (WOKEPOET-732).
  if (useIntlSite || poe2) {
    return 'www.pathofexile.com'
  }
  switch (language) {
    case 'en': return 'www.pathofexile.com'
    case 'ru': return 'ru.pathofexile.com'
    case 'cmn-Hant': return 'pathofexile.tw'
    case 'ko': return 'poe.kakaogames.com'
  }
}

export interface Config {
  configVersion: number
  leagueId?: string
  overlayKey: string
  overlayBackground: string
  overlayBackgroundClose: boolean
  restoreClipboard: boolean
  commands: Array<{
    text: string
    hotkey: string | null
    send: boolean
  }>
  clientLog: string | null
  gameConfig: string | null
  windowTitle: string
  logKeys: boolean
  accountName: string
  stashScroll: boolean
  language: 'en' | 'ru' | 'cmn-Hant' | 'ko'
  realm: 'pc-ggg' | 'pc-garena'
  useIntlSite: boolean
  widgets: widget.Widget[]
  fontSize: number
  showAttachNotification: boolean
  woke?: WokeModulesConfig
  // woke: id from woke/ui/app-icon.ts; unset means the default.
  appIcon?: string
}

export const defaultConfig = (): Config => ({
  configVersion: 18,
  overlayKey: 'Shift + Space',
  overlayBackground: 'rgba(129, 139, 149, 0.15)',
  overlayBackgroundClose: true,
  restoreClipboard: false,
  showAttachNotification: true,
  commands: [{
    text: '/hideout',
    hotkey: 'F5',
    send: true
  }, {
    text: '/exit',
    hotkey: 'F9',
    send: true
  }, {
    text: '@last ty',
    hotkey: null,
    send: true
  }, {
    text: '/invite @last',
    hotkey: null,
    send: true
  }, {
    text: '/tradewith @last',
    hotkey: null,
    send: true
  }, {
    text: '/hideout @last',
    hotkey: null,
    send: true
  }],
  clientLog: null,
  gameConfig: null,
  windowTitle: 'Path of Exile',
  logKeys: false,
  accountName: '',
  stashScroll: true,
  language: 'en',
  realm: 'pc-ggg',
  useIntlSite: false,
  fontSize: 16,
  widgets: widgetRegistry.widgets.reduce<widget.Widget[]>((widgets, { widget }) => {
    const res: widget.Widget[] = []
    if (widget.instances === 'single') {
      res.push(widget.initInstance!())
    } else if (widget.instances === 'multi' && widget.defaultInstances != null) {
      res.push(...widget.defaultInstances())
    }
    for (const config of res) {
      // woke: the Regex library replaces APT's Stash search.
      if (config.wmType === 'stash-search') continue
      config.wmId = widgets.length + 1
      widgets.push(config)
    }
    return widgets
  }, [])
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

function upgradeConfig (_config: Config): Config {
  /* eslint-disable @typescript-eslint/no-explicit-any */
  const config = _config as Omit<Config, 'widgets'> & { widgets: Array<Record<string, any>> }

  if (config.configVersion < 3) {
    config.widgets.push({
      ...defaultConfig().widgets.find(w => w.wmType === 'image-strip')!,
      wmId: Math.max(0, ...config.widgets.map(_ => _.wmId)) + 1,
      wmZorder: null
    })

    config.widgets.push({
      ...defaultConfig().widgets.find(w => w.wmType === 'delve-grid')!,
      wmId: Math.max(0, ...config.widgets.map(_ => _.wmId)) + 1,
      wmZorder: null
    })

    config.widgets.find(w => w.wmType === 'menu')!
      .alwaysShow = false

    config.configVersion = 3
  }

  if (config.configVersion < 4) {
    config.widgets.find(w => w.wmType === 'price-check')!
      .chaosPriceThreshold = 0.05

    const mapCheck = config.widgets.find(w => w.wmType === 'map-check')!
    ;(mapCheck as any).selectedStats.forEach((e: any) => {
      e.matcher = e.matchRef
      e.matchRef = undefined
    })

    {
      const widgets = config.widgets.filter(w => w.wmType === 'image-strip')!
      widgets.forEach((imgStrip: any) => {
        imgStrip.images.forEach((e: any, idx: number) => {
          e.id = idx
        })
      })
    }

    config.configVersion = 4
  }

  if (config.configVersion < 5) {
    config.commands.forEach(cmd => {
      cmd.send = true
    })

    config.configVersion = 5
  }

  if (config.configVersion < 6) {
    config.widgets.find(w => w.wmType === 'price-check')!
      .showRateLimitState = ((config as any).logLevel === 'debug')
    config.widgets.find(w => w.wmType === 'price-check')!
      .apiLatencySeconds = 2

    config.configVersion = 6
  }

  if (config.configVersion < 7) {
    const mapCheck = config.widgets.find(w => w.wmType === 'map-check')!
    mapCheck.wmType = 'item-check'
    mapCheck.maps = { selectedStats: mapCheck.selectedStats }
    mapCheck.selectedStats = undefined

    ;(config as any).itemCheckKey = (config as any).mapCheckKey || null
    ;(config as any).mapCheckKey = undefined

    config.configVersion = 7
  }

  if (config.configVersion < 8) {
    const itemCheck = config.widgets.find(w => w.wmType === 'item-check')!
    ;(itemCheck as ItemCheckWidget).maps.showNewStats = false
    itemCheck.maps.selectedStats = (itemCheck as ItemCheckWidget).maps.selectedStats.map(entry => ({
      matcher: entry.matcher,
      decision:
        (entry as any).valueDanger ? 'danger'
          : (entry as any).valueWarning ? 'warning'
              : (entry as any).valueDesirable ? 'desirable'
                  : 'seen'
    }))

    config.configVersion = 8
  }

  if (config.configVersion < 9) {
    config.widgets.find(w => w.wmType === 'price-check')!
      .collapseListings = 'api'

    config.widgets.find(w => w.wmType === 'price-check')!
      .smartInitialSearch = true
    config.widgets.find(w => w.wmType === 'price-check')!
      .lockedInitialSearch = true

    config.widgets.find(w => w.wmType === 'price-check')!
      .activateStockFilter = false

    config.configVersion = 9
  }

  if (config.configVersion < 10) {
    config.widgets.push({
      ...defaultConfig().widgets.find(w => w.wmType === 'settings')!,
      wmId: Math.max(0, ...config.widgets.map(_ => _.wmId)) + 1
    })

    const priceCheck = config.widgets.find(w => w.wmType === 'price-check')!
    priceCheck.hotkey = (config as any).priceCheckKey
    priceCheck.hotkeyHold = (config as any).priceCheckKeyHold
    priceCheck.hotkeyLocked = (config as any).priceCheckLocked
    priceCheck.showSeller = (config as any).showSeller
    priceCheck.searchStatRange = (config as any).searchStatRange
    priceCheck.showCursor = (config as any).priceCheckShowCursor

    if (priceCheck.chaosPriceThreshold === 0.05) {
      priceCheck.chaosPriceThreshold = 0
    }

    config.configVersion = 10
  }

  if (config.configVersion < 11) {
    config.widgets.find(w => w.wmType === 'price-check')!
      .requestPricePrediction = false

    config.configVersion = 11
  }

  if (config.configVersion < 12) {
    const afterSettings = config.widgets.findIndex(w => w.wmType === 'settings')
    config.widgets.splice(afterSettings + 1, 0, {
      ...defaultConfig().widgets.find(w => w.wmType === 'item-search')!,
      wmWants: 'show',
      wmId: Math.max(0, ...config.widgets.map(_ => _.wmId)) + 1
    })

    config.realm = 'pc-ggg'
    if (config.language === 'zh_TW' as string) {
      config.language = 'cmn-Hant'
    }

    config.configVersion = 12
  }

  if (config.configVersion < 13) {
    config.showAttachNotification = true

    config.configVersion = 13
  }

  if (config.configVersion < 14) {
    const imgWidgets = config.widgets.filter(w => w.wmType === 'image-strip') as widget.ImageStripWidget[]
    imgWidgets.forEach((imgStrip) => {
      imgStrip.images.forEach((e) => {
        e.url = e.url.startsWith('app-file://')
          ? e.url.slice('app-file://'.length)
          : e.url
      })
    })

    const itemCheck = config.widgets.find(w => w.wmType === 'item-check') as ItemCheckWidget
    itemCheck.wikiKey = (config as any).wikiKey
    itemCheck.poedbKey = null
    itemCheck.craftOfExileKey = (config as any).craftOfExileKey
    itemCheck.stashSearchKey = null

    config.configVersion = 14
  }

  if (config.configVersion < 15) {
    const priceCheck = config.widgets.find(w => w.wmType === 'price-check') as widget.PriceCheckWidget
    priceCheck.builtinBrowser = false

    const itemCheck = config.widgets.find(w => w.wmType === 'item-check') as ItemCheckWidget
    itemCheck.maps.profile = 1
    for (const stat of itemCheck.maps.selectedStats) {
      const p1decision =
        (stat.decision === 'danger') ? 'd'
          : (stat.decision === 'warning') ? 'w'
              : (stat.decision === 'desirable') ? 'g' : 's'

      stat.decision = `${p1decision}--`
    }

    config.configVersion = 15
  }

  if (config.configVersion < 16) {
    const delve = config.widgets.find(w => w.wmType === 'delve-grid') as widget.DelveGridWidget
    delve.toggleKey = (config as any).delveGridKey

    const itemCheck = config.widgets.find(w => w.wmType === 'item-check') as ItemCheckWidget
    itemCheck.hotkey = (config as any).itemCheckKey

    if (itemCheck.maps.profile === undefined) {
      itemCheck.maps.profile = 1
      itemCheck.maps.selectedStats = []
    }

    config.configVersion = 16
  }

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

  if (config.configVersion < 17) {
    for (const widget of config.widgets) {
      for (let i = 0; i < widget.wmFlags.length; ++i) {
        if (widget.wmFlags[i] === 'skip-menu') {
          widget.wmFlags[i] = 'menu::skip'
        }
      }
    }

    const itemSearch = config.widgets.find(w => w.wmType === 'item-search') as widget.Widget
    itemSearch.wmTitle = '{icon=fa-search}'
    const settings = config.widgets.find(w => w.wmType === 'settings') as widget.Widget
    settings.wmTitle = '{icon=fa-cog}'

    // make sure icon for settings comes first in the widget menu
    config.widgets.sort((a, b) => {
      if (a.wmType === 'settings') return -1
      if (b.wmType === 'settings') return 1
      return 0
    })

    config.configVersion = 17
  }

  if (config.configVersion < 18) {
    config.useIntlSite = (config.language === 'cmn-Hant' && config.realm === 'pc-ggg')

    config.configVersion = 18
  }
  // woke: item lookup bookmarks.
  {
    const itemCheck = config.widgets.find(w => w.wmType === 'item-check') as ItemCheckWidget
    itemCheck.bookmarksKey ??= null
    itemCheck.bookmarks ??= []
  }
  // woke: single-instance windows are only created on a fresh config. One new
  // to this config stays off for anyone who has the module it follows off,
  // like "Price check only" (death recap: even before any module choice).
  {
    const woke = config as unknown as { woke?: WokeModulesConfig, widgets: Array<{ wmType: string }> }
    const singles: Array<[string, (wmId: number) => unknown, string?, string?, boolean?]> = [
      [MAP_CHECK_TYPE, initMapCheckWidget],
      [DEATH_RECAP_TYPE, initDeathRecapWidget, 'death-recap', 'map-mods', true],
      [SESSION_STORY_TYPE, initSessionStoryWidget, 'session-story', 'farming'],
      [STACKED_DECKS_TYPE, initStackedDecksWidget, 'stacked-decks', 'farming'],
      [POE_RE_TYPE, initPoeReWidget],
      [MEGALO_TYPE, initMegaloWidget],
      [FORBIDDEN_TYPE, initForbiddenWidget],
      [SCRYING_TYPE, initScryingWidget, 'scrying', 'boss-runs'],
      [WATCHERS_EYE_TYPE, initWatchersEyeWidget, 'watchers-eye', 'megalo'],
      [CRAFT_TYPE, initCraftWidget]
    ]
    for (const [type, init, module, follows, always] of singles) {
      if (config.widgets.some(w => w.wmType === type)) continue
      config.widgets.push(init(Math.max(0, ...config.widgets.map(w => w.wmId)) + 1) as typeof config.widgets[number])
      if (module && follows && (always || woke.woke) && !isModuleOn(woke, follows)) ensureWokeConfig(woke).woke.off.push(module)
    }
  }
  for (const w of config.widgets) {
    if (w.wmType === MEGALO_TYPE && w.wmFlags.includes('menu::skip')) w.wmFlags = w.wmFlags.filter((f: string) => f !== 'menu::skip')
  }
  // woke: the search hotkey. A key you already use elsewhere isn't taken over.
  {
    const taken = [...JSON.stringify(config).matchAll(/"((?:[A-Z][a-z]+ \+ )+\w+)"/g)].map(m => m[1])
    taken.push(`${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`)
    const search = config.widgets.find(w => w.wmType === SEARCH_TYPE)
    if (search) moveSearchKey(search as unknown as SearchWidget, taken)
    else config.widgets.push(initSearchWidget(Math.max(0, ...config.widgets.map(w => w.wmId)) + 1, taken))
  }
  // woke: the filter rule hotkey works without adding the editor first.
  // Once only, so one you removed stays removed.
  const modules = config as unknown as { woke?: WokeModulesConfig, widgets: Array<{ wmType: string }> }
  if (!modules.woke?.lootFilterSeeded && isModuleOn(modules, 'loot-filter')) {
    if (!config.widgets.some(w => w.wmType === LOOT_FILTER_TYPE)) {
      const taken = [...JSON.stringify(config).matchAll(/"((?:[A-Z][a-z]+ \+ )+\w+)"/g)].map(m => m[1])
      taken.push(`${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`)
      config.widgets.push(seedLootFilterWidget(Math.max(0, ...config.widgets.map(w => w.wmId)) + 1, taken))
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
  // woke: NeverSink retired (Guy's full cut, 2026-11-28): every loot filter
  // moves onto our own base once. Picking a filter file switches it back off.
  if (!modules.woke?.ownBaseByDefault && (lootWidgets.length || modules.woke)) {
    for (const w of lootWidgets) {
      const lw = w as unknown as { ownBase?: boolean, ownBaseSavePending?: boolean, sourceName?: string, neversink?: { on?: boolean }, profiles?: Array<{ data?: { ownBase?: boolean } }> }
      // A filter nobody set up stays as it is: it goes onto our base when first opened.
      if (!lw.sourceName && !lw.neversink?.on) continue
      lw.ownBase = true
      lw.ownBaseSavePending = true
      for (const p of Array.isArray(lw.profiles) ? lw.profiles : []) if (p?.data && typeof p.data === 'object') p.data.ownBase = true
    }
    ensureWokeConfig(modules).woke.ownBaseByDefault = true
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
  // woke: Alt + C is the crafter, Alt + V the screen scans (Guy, 2026-12-17).
  // Old default keys move once; a key you set yourself stays.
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
    const takenByOthers = keysTakenOutsideScans(config, [priceKey])
    for (const w of config.widgets) {
      if (w.wmType === 'woke-essence-scan') moveToScanKey(w as unknown as { hotkey: string | null, keysCV?: boolean }, 'Alt + E', takenByOthers)
      // Expedition Solver: Alt + Q reads the screen once.
      else if (w.wmType === 'woke-runeshape-scan') moveRuneshapeKeys(w as unknown as RuneshapeScanWidget, takenByOthers)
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
  // woke: Market is one window with Prices, Movers and Watchlist tabs, opening on Prices.
  if ((modules.woke?.version ?? 0) < 3) {
    foldMarketWindow(config.widgets as unknown as Array<Record<string, unknown> & { wmId: number, wmType: string }>)
  }
  // woke: Map scan is part of Map mods; its keys move there once.
  // A config with no woke block (APT's own) has never had a Map scan window.
  if (modules.woke && (modules.woke.version ?? 0) < 4) {
    foldMapScan(config as unknown as Parameters<typeof foldMapScan>[0])
  }
  // woke: the Forbidden pair finder is the Jewel searcher's Forbidden tab now
  // (the Megalomaniac searcher grew tabs). Someone who had the Megalomaniac
  // searcher off but the Forbidden finder on keeps the finder: the Jewel
  // searcher comes on, once.
  if (modules.woke && (modules.woke.version ?? 0) < 5 && modules.woke.off.includes('megalo') && !modules.woke.off.includes('forbidden')) {
    modules.woke.off = modules.woke.off.filter(id => id !== 'megalo')
  }
  // woke: each tool has one name now.
  renameOldDefaultTitles(config.widgets as Array<{ wmType: string, wmTitle?: string }>)
  // woke: panels still on their old default spot open in the new one.
  movePopupsToNewSpot(config.widgets as Array<Record<string, any> & { wmType: string }>)
  // woke: panels whose z-order grew past the item tooltip's come back under it.
  keepZorderUnderCap(config.widgets as Array<{ wmZorder: number | 'exclusive' | null }>)
  // woke: the fix-ups above are safe to rerun. One that isn't checks
  // `(modules.woke.version ?? 0) < N`, runs once, and WOKE_CONFIG_VERSION goes to N.
  if (modules.woke) modules.woke.version = Math.max(modules.woke.version ?? 0, WOKE_CONFIG_VERSION)
  /* eslint-enable */

  return config as unknown as Config
}

export function getConfigForHost (): HostConfig {
  const actions: ShortcutAction[] = []

  const config = AppConfig()
  const priceCheck = AppConfig('price-check') as widget.PriceCheckWidget
  if (priceCheck.hotkey) {
    actions.push({
      shortcut: `${priceCheck.hotkeyHold} + ${priceCheck.hotkey}`,
      action: { type: 'copy-item', target: 'price-check', focusOverlay: false },
      keepModKeys: true
    })
  }
  if (priceCheck.hotkeyLocked) {
    actions.push({
      shortcut: priceCheck.hotkeyLocked,
      action: { type: 'copy-item', target: 'price-check', focusOverlay: true },
      // woke: Ctrl let go for the player here made a second D, with Ctrl still
      // held, reach the game as a plain D. Main lets go of it once the overlay
      // takes over. Only for a plain Ctrl key: the copy must not see a held Shift.
      keepModKeys: /^Ctrl \+ [^+]+$/.test(priceCheck.hotkeyLocked) || undefined
    })
  }
  // woke: pin the price check open (price-check/pin.ts).
  if (priceCheck.wokePinKey) {
    actions.push({
      shortcut: priceCheck.wokePinKey,
      action: { type: 'trigger-event', target: PRICE_PIN_TARGET }
    })
  }
  actions.push({
    shortcut: config.overlayKey,
    action: { type: 'toggle-overlay' },
    keepModKeys: true
  })
  const itemCheck = AppConfig('item-check') as ItemCheckWidget
  if (itemCheck.wikiKey) {
    actions.push({
      shortcut: itemCheck.wikiKey,
      action: { type: 'copy-item', target: 'open-wiki', focusOverlay: true }
    })
  }
  if (itemCheck.craftOfExileKey) {
    actions.push({
      shortcut: itemCheck.craftOfExileKey,
      action: { type: 'copy-item', target: 'open-craft-of-exile', focusOverlay: true }
    })
  }
  if (itemCheck.poedbKey) {
    actions.push({
      shortcut: itemCheck.poedbKey,
      action: { type: 'copy-item', target: 'open-poedb', focusOverlay: true }
    })
  }
  if (itemCheck.bookmarksKey) {
    actions.push({
      shortcut: itemCheck.bookmarksKey,
      action: { type: 'trigger-event', target: BOOKMARKS_TARGET, focusOverlay: true }
    })
  }
  if (itemCheck.stashSearchKey) {
    actions.push({
      shortcut: itemCheck.stashSearchKey,
      action: { type: 'copy-item', target: 'search-similar' }
    })
  }
  if (itemCheck.hotkey) {
    actions.push({
      shortcut: itemCheck.hotkey,
      action: { type: 'copy-item', target: 'item-check', focusOverlay: true }
    })
  }
  const delveGrid = AppConfig('delve-grid') as widget.DelveGridWidget
  if (delveGrid.toggleKey) {
    actions.push({
      shortcut: delveGrid.toggleKey,
      action: { type: 'trigger-event', target: 'delve-grid' },
      keepModKeys: true
    })
  }
  for (const command of config.commands) {
    if (command.hotkey) {
      actions.push({
        shortcut: command.hotkey,
        action: { type: 'paste-in-chat', text: command.text, send: command.send }
      })
    }
  }
  actions.push(...wokeGlobalShortcuts(config))
  for (const widget of config.widgets) {
    actions.push(...wokeShortcutsFor(widget, config))
    // (APT's Stash search widgets are moved into the Regex library on load.)
    if (widget.wmType === 'timer') {
      const stopwatch = widget as widget.StopwatchWidget
      if (stopwatch.toggleKey) {
        actions.push({
          shortcut: stopwatch.toggleKey,
          keepModKeys: true,
          action: {
            type: 'trigger-event',
            target: `stopwatch-start-stop:${widget.wmId}`
          }
        })
      }
      if (stopwatch.resetKey) {
        actions.push({
          shortcut: stopwatch.resetKey,
          keepModKeys: true,
          action: {
            type: 'trigger-event',
            target: `stopwatch-reset:${widget.wmId}`
          }
        })
      }
    }
  }

  return {
    shortcuts: filterAptShortcuts(config, actions),
    restoreClipboard: config.restoreClipboard,
    // woke: PoE 2's own picks (woke/game-paths.ts).
    clientLog: gamePath(config, 'clientLog', isPoe2Data() ? 'poe2' : 'poe1'),
    gameConfig: gamePath(config, 'gameConfig', isPoe2Data() ? 'poe2' : 'poe1'),
    stashScroll: config.stashScroll,
    overlayKey: config.overlayKey,
    logKeys: config.logKeys,
    windowTitle: config.windowTitle,
    language: config.language,
    wokeGameLog: needsGameLog(config),
    appIcon: config.appIcon
  }
}
