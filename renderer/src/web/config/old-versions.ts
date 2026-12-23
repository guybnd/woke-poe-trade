// Settings files from before version 18, brought up one version at a time.
// Players still arrive with them: a first start can take over the settings of
// Awakened PoE Trade, whichever version of it they last ran.
/* eslint-disable @typescript-eslint/no-explicit-any */
type Fields = Record<string, any>
export interface OldConfig extends Fields {
  configVersion: number
  widgets: Fields[]
}

/** A new widget of a type, as a fresh install has it. */
type FreshWidget = (wmType: string) => Fields | undefined
type Step = [version: number, change: (config: OldConfig, fresh: FreshWidget) => void]

export const LATEST_VERSION = 18

const all = (config: OldConfig, wmType: string) => config.widgets.filter(w => w.wmType === wmType)

// A file without one of these isn't one we can bring up: the caller starts on
// defaults and leaves the file alone.
function one (config: OldConfig, wmType: string): Fields {
  const widget = config.widgets.find(w => w.wmType === wmType)
  if (!widget) throw new Error(`The settings have no ${wmType} widget`)
  return widget
}

export function nextWidgetId (widgets: ReadonlyArray<{ wmId?: number }>): number {
  return widgets.reduce((highest, w) => Math.max(highest, w.wmId!), 0) + 1
}

function addFresh (config: OldConfig, fresh: FreshWidget, wmType: string, set: Fields = {}, at = config.widgets.length) {
  config.widgets.splice(at, 0, { ...fresh(wmType), ...set, wmId: nextWidgetId(config.widgets) })
}

// How a map mod was rated: three flags, then one word, then a letter for each
// of three profiles.
const RATED_BY_FLAG = [['valueDanger', 'danger'], ['valueWarning', 'warning'], ['valueDesirable', 'desirable']] as const
const RATING_LETTER: Record<string, string> = { danger: 'd', warning: 'w', desirable: 'g' }

const STEPS: Step[] = [
  [3, (config, fresh) => {
    addFresh(config, fresh, 'image-strip', { wmZorder: null })
    addFresh(config, fresh, 'delve-grid', { wmZorder: null })
    one(config, 'menu').alwaysShow = false
  }],
  [4, (config) => {
    one(config, 'price-check').chaosPriceThreshold = 0.05
    for (const stat of one(config, 'map-check').selectedStats) {
      stat.matcher = stat.matchRef
      stat.matchRef = undefined
    }
    for (const strip of all(config, 'image-strip')) {
      strip.images.forEach((image: Fields, i: number) => { image.id = i })
    }
  }],
  [5, (config) => {
    for (const command of config.commands) command.send = true
  }],
  [6, (config) => {
    Object.assign(one(config, 'price-check'), {
      showRateLimitState: config.logLevel === 'debug',
      apiLatencySeconds: 2
    })
  }],
  [7, (config) => {
    // The map check became one part of the item check.
    const check = one(config, 'map-check')
    check.wmType = 'item-check'
    check.maps = { selectedStats: check.selectedStats }
    check.selectedStats = undefined
    config.itemCheckKey = config.mapCheckKey || null
    config.mapCheckKey = undefined
  }],
  [8, (config) => {
    const { maps } = one(config, 'item-check')
    maps.showNewStats = false
    maps.selectedStats = maps.selectedStats.map((stat: Fields) => ({
      matcher: stat.matcher,
      decision: RATED_BY_FLAG.find(([flag]) => stat[flag])?.[1] ?? 'seen'
    }))
  }],
  [9, (config) => {
    Object.assign(one(config, 'price-check'), {
      collapseListings: 'api',
      smartInitialSearch: true,
      lockedInitialSearch: true,
      activateStockFilter: false
    })
  }],
  [10, (config, fresh) => {
    addFresh(config, fresh, 'settings')
    // The price check's own settings moved from the file's top level to its widget.
    const check = one(config, 'price-check')
    check.hotkey = config.priceCheckKey
    check.hotkeyHold = config.priceCheckKeyHold
    check.hotkeyLocked = config.priceCheckLocked
    check.showSeller = config.showSeller
    check.searchStatRange = config.searchStatRange
    check.showCursor = config.priceCheckShowCursor
    if (check.chaosPriceThreshold === 0.05) check.chaosPriceThreshold = 0
  }],
  [11, (config) => {
    one(config, 'price-check').requestPricePrediction = false
  }],
  [12, (config, fresh) => {
    const settingsAt = config.widgets.findIndex(w => w.wmType === 'settings')
    addFresh(config, fresh, 'item-search', { wmWants: 'show' }, settingsAt + 1)
    config.realm = 'pc-ggg'
    if (config.language === 'zh_TW') config.language = 'cmn-Hant'
  }],
  [13, (config) => {
    config.showAttachNotification = true
  }],
  [14, (config) => {
    for (const strip of all(config, 'image-strip')) {
      for (const image of strip.images) image.url = image.url.replace(/^app-file:\/\//, '')
    }
    const check = one(config, 'item-check')
    check.wikiKey = config.wikiKey
    check.craftOfExileKey = config.craftOfExileKey
    check.poedbKey = null
    check.stashSearchKey = null
  }],
  [15, (config) => {
    one(config, 'price-check').builtinBrowser = false
    const { maps } = one(config, 'item-check')
    maps.profile = 1
    for (const stat of maps.selectedStats) stat.decision = `${RATING_LETTER[stat.decision] ?? 's'}--`
  }],
  [16, (config) => {
    one(config, 'delve-grid').toggleKey = config.delveGridKey
    const check = one(config, 'item-check')
    check.hotkey = config.itemCheckKey
    if (check.maps.profile === undefined) {
      check.maps.profile = 1
      check.maps.selectedStats = []
    }
  }],
  [17, (config) => {
    for (const widget of config.widgets) {
      widget.wmFlags = widget.wmFlags.map((flag: string) => flag === 'skip-menu' ? 'menu::skip' : flag)
    }
    one(config, 'item-search').wmTitle = '{icon=fa-search}'
    one(config, 'settings').wmTitle = '{icon=fa-cog}'
    // The menu lists widgets in this order, Settings first.
    const isSettings = (w: Fields) => w.wmType === 'settings'
    config.widgets = [...config.widgets.filter(isSettings), ...config.widgets.filter(w => !isSettings(w))]
  }],
  [18, (config) => {
    config.useIntlSite = config.language === 'cmn-Hant' && config.realm === 'pc-ggg'
  }]
]

/** Changes `config` in place. Throws when it isn't a settings file these steps know. */
export function bringUpToDate (config: OldConfig, fresh: FreshWidget) {
  for (const [version, change] of STEPS) {
    // Written this way round for a file with no version: it's left as it is.
    if (!(config.configVersion < version)) continue
    change(config, fresh)
    config.configVersion = version
  }
  // Settings that were added without a new version.
  config.logKeys ??= false
  const priceCheck = one(config, 'price-check')
  if (priceCheck.merchantOnly === undefined) priceCheck.merchantOnly = true
  if (priceCheck.defaultCurrency === undefined) priceCheck.defaultCurrency = null
}
