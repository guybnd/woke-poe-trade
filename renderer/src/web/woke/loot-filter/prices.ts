// Prices for the loot filter: the latest poe.ninja snapshot of the selected
// league as a PriceLookup, plus which uniques use which base.
import { computed, getCurrentScope, onScopeDispose, shallowRef, watch } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { usePriceIndex } from '../market/price-index'
import { dropLookup, priceBreakdown, priceLookup, safetyLookup } from './economy'
import type { PriceLookup } from './economy'
import type { PriceItem } from '../market/types'

import { uniqueBases, uniquesOnBase } from '../shared/uniques-on-base'
import { loadTipDrops, loadTipDropTiers } from '../ui/tooltip/item-tip'
import { onSharedDataChange } from '../app/live-data'
import { bossDrop, randomDropsOnBase } from './random-drops'
import type { TipPack } from '../ui/tooltip/tip-content'
import { divineRate } from '../shared/price-row'
import { loadDay1, withDay1 } from './day1-prices'
import type { Day1Table } from './day1-prices'
import { isPoe2Loot, lootDivine, lootUnitChaos } from './loot-game'
import { lookups2 } from './prices2'
import { ownTables } from './own-lists'
import type { Prices2 } from './poe2/safety2'
import type { FilterDoc } from './parse'
import type { NetList } from './safety'
import type { Lists2 } from './item-lists2'
import { itemDoubt } from './price-review'
import { lootNinjaFind } from './ninja-find'
import { chanceBases } from './chancing'
import type { ChanceBase } from './chancing'

export { uniquesOnBase, randomDropsOnBase }

export function useFilterPrices (notAvg: () => string[] = () => [], bossIn: () => string[] = () => []) {
  if (isPoe2Loot()) return useFilterPrices2(notAvg, bossIn)
  const index = usePriceIndex()
  const ninja = usePoeninja()
  const leagues = useLeagues()
  const currentLeague = leagues.selectedId
  // The wiki drop data. The prices wait for it, so the filter isn't written
  // once with every unique and again without; a failed load counts every one.
  const drops = shallowRef<TipPack['drops'] | null>(null)
  const dropsReady = shallowRef(false)
  function loadDrops () {
    loadTipDrops().catch(() => null).then(d => {
      drops.value = d
      dropsReady.value = true
    })
  }
  loadDrops()
  // How often each unique drops (the wiki's drop tiers), for the Loot tab's
  // average-drop prices. Until it loads every unique counts the same.
  const dropTiers = shallowRef<Record<string, number> | null>(null)
  loadTipDropTiers().then(t => { dropTiers.value = t ?? null }).catch(() => {})
  // New data from GitHub, or a load that failed: try again.
  onSharedDataChange(loadDrops)
  const randomOnBase = computed(() => randomDropsOnBase(drops.value))
  const isBossDrop = computed(() => bossDrop(drops.value))
  // Day-1 prices fill in what the live prices lack (a new league's first
  // days). Live prices still have to be there: without them NeverSink decides.
  const day1 = shallowRef<Day1Table | null>(null)
  watch([() => index.snapshot.value?.league, leagues.startedAt], ([league, startedAt]) => {
    if (league && !day1.value) loadDay1(league, startedAt).then(t => { day1.value = t })
  }, { immediate: true })
  const liveItems = computed(() => withDay1(index.snapshot.value?.items ?? [], day1.value))
  const lookup = computed<PriceLookup | null>(() => {
    const snap = index.snapshot.value
    if (!snap?.items.length || !dropsReady.value) return null
    return priceLookup(liveItems.value, randomOnBase.value)
  })
  // One divine rate in every window: live poe.ninja's, else the saved prices'.
  const divine = computed(() => divineRate(ninja.xchgRate.value, index.snapshot.value?.divine))
  // The Loot tab's rules: a unique base is worth its average drop, a T0
  // unique on it is a chase (dropLookup). The Prices tab's
  // "cheapest unique" setting never applies here.
  const lootLookup = computed<PriceLookup | null>(() => {
    if (!index.snapshot.value?.items.length || !dropsReady.value) return null
    return dropLookup(liveItems.value, randomOnBase.value, dropTiers.value, new Set(notAvg()), uniquesOnBase, isBossDrop.value, new Set(bossIn()))
  })
  // What this snapshot has at all: a type it lacks isn't priced at zero.
  const pricedTypes = computed(() => new Set((index.snapshot.value?.items ?? []).map(i => i.type)))
  // Never follows the "cheapest unique" setting: see safetyLookup.
  const safety = computed<PriceLookup | null>(() => {
    const snap = index.snapshot.value
    if (!snap?.items.length || !dropsReady.value) return null
    return safetyLookup(liveItems.value, randomOnBase.value)
  })
  // Every unique on the base, for lists that show them all (Alt+F, tooltips).
  const breakdown = computed(() => priceBreakdown(index.snapshot.value?.items ?? [], uniquesOnBase))
  const items = computed(() => index.snapshot.value?.items ?? [])
  const updatedAt = computed(() => index.snapshot.value?.ts ?? null)
  const league = computed(() => index.snapshot.value?.league ?? null)
  // poe.ninja is only downloaded while something wants prices.
  function wantPrices () {
    try { ninja.queuePricesFetch() } catch {}
  }
  // Chancing bases (chancing.ts): every unique base's worth, from the Loot
  // tab's lookup, whether or not the Loot tab's prices are on.
  const chance = computed<ChanceBase[] | null>(() => lootLookup.value ? chanceBases(lootLookup.value, uniqueBases().keys()) : null)
  return { lookup, lootLookup, safety, net2: computed(() => null as ((doc: FilterDoc) => NetList) | null), pricedTypes, currentLeague, startedAt: leagues.startedAt, breakdown, items, updatedAt, league, divine, chance, chanceDivine: divine, wantPrices, doubt: doubtOf(ninja) }
}

// PoE 2: poe.ninja's PoE 2 lines (prices2.ts), in exalts, and the safety
// net's input (poe2/safety2.ts). No price moves yet (those read PoE 1's
// poe.ninja pages).
// Under Prices.ts's 20 min interest span, so the 31 min refresh still runs.
export const PRICES_KEEPALIVE_MS = 10 * 60 * 1000

function useFilterPrices2 (notAvg: () => string[], bossIn: () => string[]) {
  const ninja = usePoeninja()
  const leagues = useLeagues()
  // The wiki's drop data: a unique that only a boss, Trial or league mechanic
  // drops ("restricted"), never drops, or is out of the game is no world
  // drop, so a Chance Orb can't make it (notWorldDrop). The prices wait for
  // it, so the filter isn't written once with boss bases as world drops; a
  // failed load counts every one.
  const restricted = shallowRef<((name: string) => boolean) | null>(null)
  const noDrop = shallowRef<((name: string) => boolean) | null>(null)
  const known = shallowRef<((name: string) => boolean) | null>(null)
  const restrictedReady = shallowRef(false)
  import('@/assets/data/poe2/wiki')
    .then(m => m.loadPoe2Uniques().then(u => {
      restricted.value = (name: string) => Boolean(u.get(name)?.restricted)
      noDrop.value = (name: string) => m.neverDrops(u.get(name))
      known.value = (name: string) => u.get(name) != null
    }))
    .catch(() => {})
    .finally(() => { restrictedReady.value = true })
  const both = computed(() => {
    // The loot unit in chaos: 1 (loot-game.ts).
    const exalt = lootUnitChaos()
    const t = ownTables.value
    if (ninja.updatedAt.value == null || !exalt || !t || !restrictedReady.value) return null
    const bases = t.bases?.() ?? new Map<string, string[]>()
    const chaos = (x: { chaos: number } | null | undefined) => x && x.chaos > 0 ? x.chaos : null
    return lookups2({
      exalt,
      item: name => chaos(ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })),
      unique: (name, base) => chaos(ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: base }) ?? ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: undefined })),
      uniquesOn: base => bases.get(base) ?? [],
      restricted: restricted.value ?? undefined,
      noDrop: noDrop.value ?? undefined,
      known: known.value ?? undefined,
      notAvg: new Set(notAvg()),
      bossIn: new Set(bossIn())
    })
  })
  const lookup = computed<PriceLookup | null>(() => both.value?.lookup ?? null)
  // The safety net's lists (PoE 2's item data, read once) and its prices:
  // live poe.ninja chaos only, never the first days' stand-ins.
  const lists = shallowRef<Lists2 | null>(null)
  const net = shallowRef<typeof import('./poe2/safety2') | null>(null)
  function loadLists () {
    Promise.all([import('./item-lists2'), import('./poe2/safety2')])
      .then(([m, s]) => { net.value = s; lists.value = m.readLists() })
      .catch(() => {})
  }
  loadLists()
  onSharedDataChange(loadLists)
  // The item data wasn't in yet: try again with each price download.
  watch(() => ninja.updatedAt.value, () => { if (!lists.value) loadLists() })
  const net2 = computed<((doc: FilterDoc) => NetList) | null>(() => {
    const divine = ninja.xchgRate.value
    const s = net.value
    const l = lists.value
    if (ninja.updatedAt.value == null || !divine || !l || !s) return null
    const real = (p: { chaos: number, est?: string } | null | undefined) => p && !p.est && p.chaos > 0 ? p.chaos : null
    const prices: Prices2 = {
      divine,
      item: name => real(ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })),
      unique: (name, base) => real(ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: base }) ?? ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: undefined }) ?? ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: 'Relic' }))
    }
    // A tenth of a divine, as the old PoE 2 editor's net.
    return (doc: FilterDoc) => s.safetyNet2(doc, { lists: l, prices, line: { on: true, minDiv: s.DEFAULT_SAFETY2.minDiv } })
  })
  const lootLookup = computed<PriceLookup | null>(() => both.value?.loot ?? null)
  const none = computed<PriceLookup | null>(() => null)
  const divine = computed(() => ninja.xchgRate.value ?? null)
  const league = computed(() => ninja.updatedAt.value != null ? leagues.selectedId.value ?? null : null)
  // Chancing bases (chancing.ts), in exalts like the lookup, with a divine
  // in exalts beside them.
  const chance = computed<ChanceBase[] | null>(() => {
    const loot = lootLookup.value
    const bases = ownTables.value?.bases?.()
    return loot && bases ? chanceBases(loot, bases.keys()) : null
  })
  const chanceDivine = computed(() => lootDivine(divine.value))
  function wantPrices () {
    try { ninja.queuePricesFetch() } catch {}
  }
  // PoE 1's filter reads the price history, which the Market collector keeps
  // fresh. PoE 2 has none: poe.ninja only downloads while something asks
  // (Prices.ts, 20 min of interest), so the filter keeps asking while it's up.
  const keepalive = setInterval(wantPrices, PRICES_KEEPALIVE_MS)
  if (getCurrentScope()) onScopeDispose(() => { clearInterval(keepalive) })
  return {
    doubt: doubtOf(ninja),
    lookup,
    lootLookup,
    safety: none,
    net2,
    pricedTypes: computed(() => null as Set<string> | null),
    currentLeague: leagues.selectedId,
    startedAt: leagues.startedAt,
    // Every unique on a base with its price (prices2.ts).
    breakdown: computed(() => both.value?.breakdown ?? priceBreakdown([], uniquesOnBase)),
    items: computed(() => [] as PriceItem[]),
    updatedAt: computed(() => ninja.updatedAt.value ?? null),
    league,
    divine,
    chance,
    chanceDivine,
    wantPrices
  }
}

// Needs a second look: poe.ninja's row behind an item's price, for the
// sticky steps to hold a move on few listings or a fake-price sign. Read
// when the filter builds, so a price refresh is seen.
function doubtOf (ninja: ReturnType<typeof usePoeninja>) {
  return itemDoubt(lootNinjaFind(ninja))
}
