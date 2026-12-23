// What one Loot page is built from: its priced items, the settings in force
// and each item's row, kept between visits. The page is built again each time
// it opens, and working all this out again cost 20 to 35 ms with nothing
// changed. A computed nothing reads doesn't run and still knows whether the
// filter, the prices, a held step or a setting moved, so the next visit gets
// the same rows or fresh ones.
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { onSharedDataChange } from '../app/live-data'
import { cardFacts, loadCardFacts } from './card-facts'
import { clusterPricesFor } from './cluster-ninja'
import { CSTEP_NAMES, CURRENCY_TYPE, currencyItems, faintOn, fixedOf, forcedHidden, kindOf, offSteps, pileSteps, scaled, sectionMode, stacksFor, startCapped, stepOfPile, withEdit } from './currency-weights'
import type { CStep, CurrencyItem, CurrencySettings, ItemEdit, LootKind } from './currency-weights'
import { gemLinesOf } from './gem-classes'
import { isPlaceholderName } from './item-search'
import { loadOwnTables, ownTables } from './own-lists'
import { pinnable, pinnedOf, rowState, withoutOff } from './row-pin'
import { grouped, segWidths, stackSegs } from './stack-bar'
import { withHold } from './step-hold'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'

type PageStore = Pick<LootFilterStore, 'doc' | 'prices' | 'stepHold' | 'liveCurrency'>
type PageConfig = Pick<LootFilterWidget, 'presets'>
interface Pill { step: CStep, text: string }

// The items as the filter lists them, with prices before any of yours; while
// off, read from the filter as it is.
function baseItemsOf (store: PageStore, kind: LootKind, onlyCat?: string): CurrencyItem[] {
  const doc = store.doc.value
  const lookup = store.prices.lootLookup.value
  if (!doc || !lookup) return []
  const blocks = doc.blocks.filter(b => b.type !== CURRENCY_TYPE)
  const gems = kind === 'gems' ? gemLinesOf(store.prices.items.value) : null
  const clusters = kind === 'jewels' ? clusterPricesFor(store.prices.currentLeague.value) : null
  return withHold(currencyItems({ ...doc, blocks }, lookup, {}, cardFacts.value, gems, ownTables.value, clusters), store.stepHold.value, store.prices.doubt)
    // Names the game keeps but never drops ("[DNT] Not Shown To Players").
    .filter(it => !isPlaceholderName(it.name) && (onlyCat ? it.cat === onlyCat : kindOf(it.cat) === kind))
}

function pillsOf (stacks: Array<number | null>, edit: ItemEdit | undefined, it: CurrencyItem, off: number[], c: CurrencySettings, faintActive: boolean): Pill[] {
  const under = forcedHidden(it, c) || !faintActive ? 'Hidden' : 'Faint'
  if (stacks.every(k => k == null)) return [{ step: 0, text: edit?.step === 0 ? 'Hidden, set by you' : sectionMode(c, it.cat) === 'off' && under === 'Hidden' ? 'Hidden, section off' : `${under} at any stack` }]
  if (edit?.step != null) return [{ step: edit.step, text: `${CSTEP_NAMES[edit.step]} at any stack, set by you` }]
  const fx = fixedOf(it, edit, sectionMode(c, it.cat))
  if (fx != null) return [{ step: fx, text: CSTEP_NAMES[fx] }]
  const out: Pill[] = []
  if (stacks[0] != null && stacks[0] > 1) out.push({ step: 0, text: stacks[0] === 2 ? `${under} at 1` : `${under} 1–${stacks[0] - 1}` })
  stacks.forEach((k, i) => {
    if (k == null) return
    const next = stacks.slice(i + 1).find(v => v != null)
    if (next === k) return
    const from = k === 1 ? 'any' : `${grouped(k)}+`
    // A step turned off: those piles hide.
    if (off.includes(i + 1)) out.push({ step: 0, text: `Hidden ${from} (${CSTEP_NAMES[i + 1]} off)` })
    else out.push({ step: (i + 1) as CStep, text: `${CSTEP_NAMES[i + 1]} ${from}` })
  })
  return out
}

// An item's own Price bias as the Alt+F card words it ("+25%"), or ''.
function biasText (m: number | undefined) {
  const p = m == null ? 100 : Math.round(m * 100)
  return p === 100 ? '' : `${p}%`
}

function rowOf (it: CurrencyItem, c: CurrencySettings, eff: CurrencySettings, faintActive: boolean) {
  const stacks = stacksFor(it, eff)
  const edit = c.items[it.name]
  const off = offSteps(it, eff)
  const pills = pillsOf(stacks, edit, it, off, c, faintActive)
  // The stack bar (Guy's C3): gold keeps its size chips; a step or Off set
  // by hand keeps its words beside the bar.
  const segs = it.type === 'gold' ? null : stackSegs(stacks, off, it.full)
  // Words beside the bar when a rule, not the price, decides: a step or
  // Off set by hand, a section off, a row's set step (jewels, special gear).
  const ruled = stacks.every(k => k == null) && /set by you|section off/.test(pills[0]?.text ?? '')
  const hand = edit?.step != null || ruled || fixedOf(it, edit, sectionMode(c, it.cat)) != null
  const faint = faintActive && !forcedHidden(it, c)
  const shows = pileSteps(stacks, off).some(([, , hidden]) => !hidden)
  return { it, one: stepOfPile(stacks, 1, off), shows, never: !shows && !faint && !pinnedOf(edit), pinned: pinnedOf(edit), state: rowState(edit), onlyPin: pinnedOf(edit) && Object.keys(edit ?? {}).length === 1, pinnable: pinnable(edit, { gold: it.type === 'gold', fixed: fixedOf(it, withoutOff(edit), sectionMode(c, it.cat)) != null }), under: faint ? 'Faint' : 'hidden', why: ruled ? pills[0].text : '', pills, segs, widths: segs ? segWidths(segs) : null, note: hand ? pills[0].text : '', edited: edit != null, bias: biasText(edit?.mult) }
}
export type LootRow = ReturnType<typeof rowOf>

export interface LootPage {
  base: ComputedRef<CurrencyItem[]>
  // With your own prices on top.
  items: ComputedRef<CurrencyItem[]>
  // The settings in force: League start mode's cap on, Strictness worked in.
  eff: ComputedRef<CurrencySettings>
  // Faint (Guy's T1): on below a Strictness you choose.
  faintActive: ComputedRef<boolean>
  // Priciest first.
  rows: ComputedRef<LootRow[]>
}

function buildPage (store: PageStore, config: PageConfig, kind: LootKind, onlyCat?: string): LootPage {
  const c = () => config.presets.currency
  const strictness = () => store.doc.value?.strictness ?? null
  const base = computed(() => baseItemsOf(store, kind, onlyCat))
  const items = computed(() => base.value.map(it => withEdit(it, c().items[it.name])))
  const eff = computed(() => scaled(store.liveCurrency.value, strictness()))
  const faintActive = computed(() => faintOn(startCapped(store.liveCurrency.value, strictness()), strictness()))
  const rows = computed(() => items.value
    .map(it => rowOf(it, c(), eff.value, faintActive.value))
    .sort((x, y) => y.it.chaos - x.it.chaos || x.it.name.localeCompare(y.it.name)))
  return { base, items, eff, faintActive, rows }
}

// One page per store, the last one opened, so memory doesn't grow with every
// page visited.
let kept = new WeakMap<object, { config: PageConfig, kind: LootKind, page: LootPage }>()
// Stack sizes and unique sizes come from the game data, which a download can
// replace without a ref changing.
onSharedDataChange(() => { kept = new WeakMap() })

// `onlyCat`: one section (the Always on page), never kept.
export function lootPage (store: PageStore, config: PageConfig, kind: LootKind, onlyCat?: string): LootPage {
  // Asked on every visit: a load that failed is tried again.
  if (kind === 'cards') loadCardFacts()
  loadOwnTables()
  if (onlyCat) return buildPage(store, config, kind, onlyCat)
  const last = kept.get(store)
  if (last?.kind === kind && last.config === config) return last.page
  const page = buildPage(store, config, kind)
  kept.set(store, { config, kind, page })
  return page
}
