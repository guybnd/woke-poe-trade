// What Ctrl+Space's right side shows for the picked row besides its prices: a
// unique's mods and kinds, a base's uniques, a beast's recipes, where a card
// drops, unidentified copies on trade, and the Market window's extra range.
import { computed, onScopeDispose, shallowRef, watch } from 'vue'
import type { Ref } from 'vue'
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import { poeWebApi } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { savedPriceSeries } from '../market/db'
import { rangeInfo } from '../market/ranges'
import type { PriceItem } from '../market/types'
import type { MarketTrackerWidget } from '../market/widget'
import { VARIABLE_ITEMS, useTradePrices } from '../shared/unid-prices'
import { uniquesOnBase } from '../shared/uniques-on-base'
import { toast } from '../ui'
import { loadTipBases, loadTipDrops, loadTipUniques, loadTipVestigial } from '../ui/tooltip/item-tip'
import { dropOf } from '../ui/tooltip/tip-content'
import type { TipPack } from '../ui/tooltip/tip-content'
import { onBaseEntry, uniqueOf } from './entries'
import type { Entry } from './entries'
import { BLOOD_ALTAR, denOf, recipesMaking, recipesWith } from './lookups/bestiary'
import { bestiaryData } from './lookups/bestiary-load'
import type { SearchPrices } from './prices'
import { searchPrices, uniquePrices } from './search'
import type { PriceGroup } from './search'
import { uniqueDetails, uniqueFacts } from './unique-details'

const orNull = <T>(p: Promise<T>): Promise<T | null> => p.catch(() => null)
// The tooltip files a unique's details read, loaded the first time one is picked.
const pack = shallowRef<Pick<TipPack, 'uniques' | 'vestigial' | 'bases' | 'drops'> | null>(null)
let loading = false
let generation = 0
onSharedDataChange(() => {
  pack.value = null
  loading = false
  generation++
})
function loadPack () {
  // woke: unique details are PoE 1's.
  if (pack.value || loading || isPoe2Data()) return
  loading = true
  // A read started before a data update is dropped.
  const mine = generation
  Promise.all([orNull(loadTipUniques()), orNull(loadTipVestigial()), orNull(loadTipBases()), orNull(loadTipDrops())])
    .then(([uniques, vestigial, bases, drops]) => {
      // Without the unique file there's nothing to show: the next pick tries again.
      if (mine !== generation || !uniques) return
      pack.value = { uniques, vestigial: vestigial ?? undefined, bases: bases ?? undefined, drops: drops ?? undefined }
    })
    .finally(() => { if (mine === generation) loading = false })
}

// poe.ninja adds the base to some variants: "4 Flasks, Heavy Belt" is our "4 Flasks".
export const isVariantRow = (v: { variant?: string }, name: string) => v.variant === name || Boolean(v.variant?.startsWith(`${name}, `))

export function useSearchDetail (selected: Ref<Entry | null>, prices: SearchPrices, tracker: Ref<MarketTrackerWidget | undefined>) {
  const leagues = useLeagues()
  const tradePrices = useTradePrices()

  // The div card shown, for where it drops.
  const cardDropName = computed(() => {
    const e = selected.value
    if (e?.kind === 'price') return e.group.type === 'DivinationCard' ? e.group.name : null
    if (e?.kind === 'item') return e.info.namespace === 'DIVINATION_CARD' ? e.info.refName : null
    return null
  })

  // Rolled uniques (jewels and the like) drop unidentified. poe.ninja's row is
  // their price; a click checks the middle of the cheapest unidentified listings
  // on trade, kept for a week (shared with every window). Never searched by itself.
  const unidName = computed(() => {
    const e = selected.value
    const name = e?.kind === 'price' ? e.group.name : e?.kind === 'lookup' && e.card.id.startsWith('drop:') ? e.card.id.slice(5) : null
    return name && VARIABLE_ITEMS.has(name) ? name : null
  })
  const unidQuote = computed(() => {
    const league = leagues.selectedId.value
    return unidName.value && league ? tradePrices.get(league, unidName.value) : null
  })
  const unidPending = computed(() => !!unidName.value && tradePrices.pending(unidName.value))
  const unidTitle = computed(() => unidQuote.value
    ? `Middle of the cheapest 10 of ${unidQuote.value.listings} unidentified instant buyouts on trade.`
    : 'One trade search for unidentified copies.')
  function lookUpUnid () {
    const league = leagues.selectedId.value
    // The queries use English names, which the regional trade sites won't match.
    if (poeWebApi() !== 'www.pathofexile.com') { toast('Needs the international trade site'); return }
    if (!unidName.value || !league || !prices.divine.value) return
    tradePrices.ask(league, prices.divine.value, unidName.value)
  }

  // woke: a PoE 2 item card's poe.ninja rows (a unique's one per base), for its
  // price block: the same rows PoE 1's price list shows.
  const cardGroup = computed<PriceGroup | null>(() => {
    const e = selected.value
    const item = e?.kind === 'lookup' && isPoe2Data() ? e.card.item : undefined
    if (!item) return null
    const unique = item.namespace === 'UNIQUE'
    const rows = prices.items.value.filter(i => i.name === item.name && /^Unique/.test(i.type) === unique)
    return searchPrices(rows, item.name, { limit: 1 })[0] ?? null
  })

  // Every unique on a selected base, priced ones priciest first, then the rest by name.
  // A base with no price, or one poe.ninja prices as a base type (Spine Bow).
  const baseUniques = computed(() => {
    const e = selected.value
    const base = e?.kind === 'item' && e.info.namespace === 'ITEM'
      ? e.info.refName
      : e?.kind === 'price' && e.group.type === 'BaseType' ? e.group.name : null
    const names = base ? uniquesOnBase(base) : undefined
    if (!names?.length) return null
    const items = prices.items.value
    const shown = new Set([base!])
    const priced = uniquePrices(items, new Set(names), { limit: 100, corrupted: prices.corrupted.value }).map(g => onBaseEntry(g, shown))
    // Only names with no price at all, Foulborn rows aside, say so.
    const has = new Set(uniquePrices(items, new Set(names), { limit: 1000 }).map(g => g.name))
    const unpriced = names.filter(n => !has.has(n))
      .map(n => {
        const info = ITEM_BY_REF('UNIQUE', n)?.[0]
        return { name: info?.name ?? n, refName: n, icon: info?.icon }
      })
      .sort((a, b) => a.name.localeCompare(b.name))
    return { priced, unpriced }
  })

  // A unique's mods, Foulborn kinds, Vestigial mod and base facts under its prices.
  const pickedVariant = shallowRef<string | null>(null)
  const pickedFoul = shallowRef<string | null>(null)
  const unique = computed(() => uniqueOf(selected.value))
  watch(unique, (name) => {
    pickedVariant.value = null
    pickedFoul.value = null
    if (name) loadPack()
  })
  // After the files above are dropped: read again for the one shown.
  onScopeDispose(onSharedDataChange(() => { if (unique.value) loadPack() }))
  const found = computed(() => unique.value && pack.value ? uniqueDetails(unique.value, pack.value.uniques, pack.value.vestigial) : null)
  // The variant the details show, when the unique has several: its price row lights up.
  const shownVariant = computed(() => {
    const list = found.value?.variants ?? []
    if (list.length < 2) return null
    return list.find(v => v.name === pickedVariant.value)?.name ?? list[0].name ?? null
  })
  const details = computed(() => {
    const name = unique.value
    const files = pack.value
    const d = found.value
    if (!name || !files || !d) return null
    const tip = files.uniques?.[name]
    const row = tip?.v.find(r => r.n === shownVariant.value) ?? tip?.v[0]
    const info = ITEM_BY_REF('UNIQUE', name)?.[0]?.unique
    const base = tip?.b ?? info?.base
    const foulGroup = d.foulborn.length
      ? uniquePrices(prices.items.value, new Set([name]), { limit: 10, corrupted: prices.corrupted.value }).find(g => g.name === `Foulborn ${name}`) ?? null
      : null
    const sel = selected.value
    return {
      details: d,
      foulGroup,
      facts: base ? uniqueFacts(base, files.bases?.[base], row?.l, info?.disenchantValue) : [],
      drop: dropOf(files.drops, name),
      // Only a unique poe.ninja prices by variant can be missing the shown one.
      priced: shownVariant.value == null || sel?.kind !== 'price' ||
        !sel.group.variants.some(v => v.variant) ||
        sel.group.variants.some(v => isVariantRow(v, shownVariant.value!))
    }
  })

  // A beast's recipes, or for a spirit boss's unique the portal to its den.
  const beastBox = computed(() => {
    const e = selected.value
    const data = bestiaryData.value
    if (!data) return null
    if (e?.kind === 'price' && e.group.type === 'Beast') {
      const recipes = recipesWith(data, e.group.name)
      if (!recipes.length) return null
      return {
        recipes,
        me: e.group.name,
        heading: `${BLOOD_ALTAR} · ${recipes.length} recipe${recipes.length > 1 ? 's' : ''}`,
        note: 'Since 3.30 a recipe needs only the beasts it names.'
      }
    }
    const recipes = unique.value ? recipesMaking(data, unique.value) : []
    const den = recipes.length ? denOf(data, recipes[0]) : null
    if (!den) return null
    return { recipes, me: null, heading: 'From the Bestiary', note: `${den.boss} drops it in ${recipes[0].r.replace(/^to /, '')}, opened at the ${BLOOD_ALTAR}.` }
  })

  // The Market Prices tab's range, as two more columns, when it's one this table
  // doesn't already show (24h and 7d) and the app saved prices for it.
  const extraRange = computed(() => {
    const r = rangeInfo(tracker.value?.priceRange)
    // woke: the saved series are PoE 1's (market/price-index.ts).
    return r.local && r.id !== '24h' && !isPoe2Data() ? r : null
  })
  const extraTitle = computed(() => extraRange.value ? `${extraRange.value.long}, from the prices this app saves about every 30 minutes (the Market window's range)` : undefined)
  const extraPrices = shallowRef<Record<string, number>>({})
  let extraSeq = 0
  watch([() => selected.value?.kind === 'price' ? selected.value.group : null, extraRange, () => prices.snapshot.value?.ts, leagues.selectedId], async ([group, r]) => {
    const mine = ++extraSeq
    const league = leagues.selectedId.value
    if (!group || !r || !league) { extraPrices.value = {}; return }
    try {
      const got = await savedPriceSeries(league, group.type, r.ms, [group.name])
      if (mine !== extraSeq) return
      const out: Record<string, number> = {}
      for (const [k, line] of Object.entries(got.rows)) if (line[0] != null && line[0] > 0) out[k] = line[0]
      extraPrices.value = out
    } catch {
      if (mine === extraSeq) extraPrices.value = {}
    }
  }, { immediate: true })
  const extraThen = (v: PriceItem): number | null => extraPrices.value[`${v.name}\u0000${v.variant}`] ?? null

  return {
    cardDropName,
    unidName,
    unidQuote,
    unidPending,
    unidTitle,
    lookUpUnid,
    cardGroup,
    baseUniques,
    pickedVariant,
    pickedFoul,
    // The unique picked, by its English name.
    unique,
    shownVariant,
    details,
    beastBox,
    extraRange,
    extraTitle,
    extraThen
  }
}
