// PoE 2's item answers, a Ctrl+Space provider (registry.ts): reads PoE 2's item
// data, poe.ninja's PoE 2 prices and the trade site's league.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { liveJson } from '@/web/woke/app/live-json'
import { shallowRef } from 'vue'
import { ITEMS_ITERATOR, ITEM_BY_REF } from '@/assets/data'
import type { BaseType } from '@/assets/data'
import { canPriceCheck } from '@/web/woke/ui/tooltip/item-price-check'
import { refForNamespace } from '@/web/woke/ui/tooltip/item-menu-logic'
import { loadPoe2BaseDrops, loadPoe2BaseReqs, loadPoe2ItemText, loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import { loadPoe2ModTiers } from '@/assets/data/poe2/mod-tiers'
import { usePoeninja } from '@/web/background/Prices'
import { withoutRunicBases } from '@/web/woke/shared/price-row'
import { useLeagues } from '@/web/background/Leagues'
import { poeWebApi } from '@/web/Config'
import { tradeSearchUrl } from '@/web/woke/shared/trade-url'
import { buildPoe2Index, poe2Lookup } from './cards'
import type { Poe2Deps, Poe2GemLevels, Poe2Index, Poe2Item } from './cards'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

let index: Poe2Index | null = null
onSharedDataChange(() => { index = null })
export function readIndex (): Poe2Index | null {
  if (!index) {
    const built = buildPoe2Index(ITEMS_ITERATOR('"namespace":"') as Iterable<Poe2Item>)
    // The data isn't loaded yet: try again on the next search.
    if (built.entries.length) index = built
  }
  return index
}

// poe2wiki's unique mods and item text: none until both files are in. A
// failed load is tried again a minute later.
const wiki = shallowRef<Poe2Deps['wiki'] | null>(null)
let wikiAskedAt = 0
onSharedDataChange(() => { wiki.value = null; wikiAskedAt = 0 })
function askForWiki () {
  if (wiki.value || Date.now() - wikiAskedAt < 60_000) return
  const mine = wikiAskedAt = Date.now()
  Promise.all([loadPoe2Uniques(), loadPoe2ItemText()])
    .then(([uniques, text]) => {
      // The data changed, or it was asked again, while this one loaded.
      if (wikiAskedAt !== mine) return
      wiki.value = { unique: n => uniques.get(n), gem: n => text.gem(n), stackable: n => text.stackable(n) }
    })
    .catch(e => { console.warn('[search] PoE 2 wiki data', e) })
}

// The game files' mod tiers (data/poe2/mod-tiers.json), for what a base can roll. Tried again a minute after a
// failed load.
const baseMods = shallowRef<Poe2Deps['baseMods'] | null>(null)
let tiersAskedAt = 0
onSharedDataChange(() => { baseMods.value = null; tiersAskedAt = 0 })
function askForTiers () {
  if (baseMods.value || Date.now() - tiersAskedAt < 60_000) return
  const mine = tiersAskedAt = Date.now()
  loadPoe2ModTiers()
    .then(tiers => {
      if (tiersAskedAt !== mine) return
      baseMods.value = (base) => {
        const kind = tiers.kindOf({ name: base.name, category: base.craftable?.category ?? '', tags: base.tags })
        return kind ? tiers.mods(kind) : []
      }
    })
    .catch(e => { console.warn('[search] PoE 2 mod tiers', e) })
}

// Gear bases' drop levels and implicits (scripts/build-poe2-base-drops.mjs). Tried again a
// minute after a failed load.
const dropLevel = shallowRef<Poe2Deps['dropLevel'] | null>(null)
const implicits = shallowRef<Poe2Deps['implicits'] | null>(null)
let dropsAskedAt = 0
onSharedDataChange(() => { dropLevel.value = null; implicits.value = null; dropsAskedAt = 0 })
function askForDrops () {
  if (dropLevel.value || Date.now() - dropsAskedAt < 60_000) return
  const mine = dropsAskedAt = Date.now()
  // The same load as the base tooltip's (wiki.ts), so the file is fetched once.
  Promise.all([loadPoe2BaseDrops(), loadPoe2BaseReqs()])
    .then(([drops, reqs]) => {
      if (dropsAskedAt !== mine) return
      dropLevel.value = drops
      implicits.value = reqs.implicits
    })
    .catch(e => { console.warn('[search] PoE 2 base drop levels', e) })
}

// Gems' numbers by level
// (scripts/build-poe2-gem-levels.mjs). Tried again a minute after a failed load.
const gemLevels = shallowRef<Poe2Deps['gemLevels'] | null>(null)
let gemsAskedAt = 0
const gemFile = liveJson<{ gems: Record<string, Poe2GemLevels>, requires?: number[] }>('poe2/gem-levels.json', undefined, {
  orNull: true,
  use: f => {
    // A gem the file lists without its own level requirements uses the shared table.
    gemLevels.value = (name) => {
      const g = Object.prototype.hasOwnProperty.call(f.gems, name) ? f.gems[name] : undefined
      return g && !g.requires && f.requires ? { ...g, requires: f.requires } : g
    }
  },
  failed: e => { console.warn('[search] PoE 2 gem levels', e) },
  changed: () => { gemLevels.value = null; gemsAskedAt = 0 }
})
function askForGemLevels () {
  if (gemLevels.value || Date.now() - gemsAskedAt < 60_000) return
  gemsAskedAt = Date.now()
  gemFile.load().catch(() => {})
}

// Asks for prices at most once a minute; Prices.ts holds off repeats itself too.
let askedAt = 0
function askForPrices (ask: () => void) {
  if (Date.now() - askedAt < 60_000) return
  askedAt = Date.now()
  // Not while the palette's results are being worked out.
  setTimeout(ask, 0)
}

function makeLookup (): Lookup {
  const ninja = usePoeninja()
  const leagues = useLeagues()
  askForPrices(ninja.queuePricesFetch)
  askForWiki()
  askForTiers()
  askForDrops()
  askForGemLevels()
  // Read here, so the results follow new prices and a league switch.
  const prices = ninja.updatedAt.value != null ? 'loaded' : ninja.isLoading.value ? 'loading' : 'none'
  const divine = ninja.xchgRate.value ?? null
  const league = leagues.selectedId.value
  const data = readIndex()
  if (!data) return () => []
  // A unique's rows are by base (background/poe2/ninja.ts): its cheapest on
  // its own base, never a Runeforged or Runemastered copy's (those can be
  // cheaper or dearer), as Net worth counts it. Other rows have no variant. One look per name for this lookup:
  // it's made again when prices change.
  const seen = new Map<string, number | null>()
  const priceIn = (ns: string, name: string) => {
    const key = `${ns}|${name}`
    let chaos = seen.get(key)
    if (chaos === undefined) {
      // A unique flask's row has no base, so no variant.
      const byBase = ns === 'UNIQUE'
        ? withoutRunicBases(ninja.findPricesByName(ns, name)).reduce<number | null>((m, r) => r.chaos > 0 && (m == null || r.chaos < m) ? r.chaos : m, null)
        : null
      chaos = byBase ?? ninja.findPriceByQuery({ ns, name, variant: undefined })?.chaos ?? null
      seen.set(key, chaos)
    }
    return chaos
  }
  return poe2Lookup(data, {
    price: (name, ns) => name === 'Chaos Orb' ? 1 : priceIn(ns, name) ?? (ns !== 'ITEM' ? priceIn('ITEM', name) : null),
    divine,
    prices,
    canPrice: (name, ns) => canPriceCheck(refForNamespace(name, ns), ITEM_BY_REF(ns as BaseType['namespace'], name)?.[0]),
    wiki: wiki.value ?? undefined,
    baseMods: baseMods.value ?? undefined,
    dropLevel: dropLevel.value ?? undefined,
    implicits: implicits.value ?? undefined,
    gemLevels: gemLevels.value ?? undefined,
    tradeUrl: (query) => {
      if (!league) return null
      const q = { query: { status: { option: 'online' }, ...query }, sort: { price: 'asc' } }
      return tradeSearchUrl(league, q, { host: poeWebApi(), poe2: true })
    }
  })
}

export const provider: Poe2SearchProvider = { id: 'items', order: 10, lists: 'items', lookup: makeLookup }
