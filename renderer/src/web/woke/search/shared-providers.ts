// The Ctrl+Space cards PoE 1 and PoE 2 both have, word for word: sums and
// currency, your saved items, your hotkeys.
import { computed } from 'vue'
import { AppConfig } from '@/web/Config'
import type { PriceItem } from '../market/types'
import { hotkeyFields } from '../settings/hotkey-fields'
import { REGEX_LIBRARY_TYPE } from '../regex-library/widget'
import type { RegexLibraryWidget } from '../regex-library/widget'
import { gameListRead as regexListRead } from '../regex-library/game-list'
import { TRADE_SEARCHES_TYPE } from '../trade-searches/widget'
import type { TradeSearchesWidget } from '../trade-searches/widget'
import { gameListRead } from '../trade-searches/game-list'
import { POB_BUILDS_TYPE, lastBuildList, pobApi } from '../pob-builds/widget'
import type { PobBuildsWidget } from '../pob-builds/widget'
import { ATLAS_TYPE } from '../atlas/strategies'
import type { AtlasWidget } from '../atlas/strategies'
import { currencyLookup, currencyNamer } from './lookups/answers'
import { calcLookup } from './lookups/calc'
import { keysLookup } from './lookups/keys'
import { savedItems, savedLookup } from './lookups/saved'
import { madeOnce } from './provider'
import type { SearchProvider } from './provider'
import { toolOn } from './tool-on'

const currencyIn = madeOnce((items: readonly PriceItem[]) => {
  const names = [...new Set(items.filter(i => i.type === 'Currency').map(i => i.name))]
  const named = currencyNamer(names)
  // The calculator takes only whole currency words: "50d / 7", never "50 har".
  return { sums: calcLookup(word => named(word, true)), worth: currencyLookup(names) }
})
export const calc: SearchProvider = { id: 'calc', lookup: () => (q, ctx) => currencyIn(ctx.items).sums(q, ctx) }
export const currency: SearchProvider = { id: 'currency', lookup: () => (q, ctx) => currencyIn(ctx.items).worth(q, ctx) }

// Your saved items, from the tools that are on: this game's regexes and trade
// searches. PoB builds are files: the list the PoB window last read, or read
// here at most every 5 minutes.
const BUILD_LIST_MAX_AGE = 5 * 60_000
let buildsLoading = false
function loadBuildList () {
  const w = toolOn<PobBuildsWidget>(POB_BUILDS_TYPE)
  const last = lastBuildList.value
  if (!w || buildsLoading || (last && Date.now() - last.at < BUILD_LIST_MAX_AGE)) return
  buildsLoading = true
  const asked = Date.now()
  pobApi.list(w)
    // The PoB window may have read a newer list meanwhile.
    .then(res => { if ((lastBuildList.value?.at ?? 0) < asked) lastBuildList.value = { at: Date.now(), builds: res.builds } })
    .catch(() => {})
    .finally(() => { buildsLoading = false })
}
const mine = computed(() => {
  const regex = toolOn<RegexLibraryWidget>(REGEX_LIBRARY_TYPE)
  const trade = toolOn<TradeSearchesWidget>(TRADE_SEARCHES_TYPE)
  return savedLookup(savedItems({
    regex: regex && regexListRead(regex).entries,
    trade: trade && gameListRead(trade).entries,
    builds: toolOn(POB_BUILDS_TYPE) ? lastBuildList.value?.builds : undefined,
    atlas: toolOn<AtlasWidget>(ATLAS_TYPE)?.strategies
  }))
})
export const saved: SearchProvider = { id: 'saved', lookup: () => mine.value, open: loadBuildList }

// "keys": the hotkeys you have set, as the Hotkeys page lists them.
export const keys: SearchProvider = {
  id: 'keys',
  lookup: () => keysLookup(() => hotkeyFields(AppConfig()).filter(f => !f.off && f.get()).map(f => ({
    label: f.label,
    group: f.group,
    keys: f.hold ? `${f.hold.get()} + ${f.get()!}` : f.get()!
  })))
}
