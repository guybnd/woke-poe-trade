import { VARIABLE_ITEMS } from '../shared/unid-prices'
import type { TradeQuote } from '../shared/trade-quotes'
import { ESTIMATED_RATES } from './estimates'
import { formatClock } from '../ui/format'
import type { Boss, BossDrop } from './bosses'
import { isThin } from '../market/types'
import type { PriceItem } from '../market/types'
import { pickRow } from '../shared/price-row'

export interface KillDrop {
  name: string
  variant?: string
  qty: number
}

export interface KillRecord {
  ts: number
  drops: KillDrop[]
  // League the kill was logged in (missing on kills logged before it was kept).
  league?: string
}

// Player settings the calculation depends on.
export interface BossPrefs {
  runSeconds: Record<string, number>
  // Typed-in chances (0..1) by boss id and drop name; win over everything.
  rates: Record<string, Record<string, number>>
  // Drops the player added to a boss (e.g. ones missing from the list).
  extraDrops: Record<string, Array<{ name: string, variant?: string }>>
  kills: Record<string, KillRecord[]>
  // Count the entry as free (fragments you already own).
  ownEntry: boolean
  // How many runs you plan to do. Drops rarer than 1 in this many runs are
  // left out of the loot (you probably will not see one); 0 keeps every drop.
  plannedRuns: number
  // Manual include (true) / exclude (false) by boss id and drop name,
  // overriding the planned-runs rule.
  dropToggles: Record<string, Record<string, boolean>>
  // How to price items whose poe.ninja variants differ a lot (unidentified
  // jewels etc.), by item name. Default 'median' for those items.
  priceModes: Record<string, PriceMode>
  // Typed-in price in chaos (e.g. what unidentified copies sell for), by item name.
  customPrices: Record<string, number>
  // A drop whose poe.ninja row is a thin market counts as 0, so loot and
  // profit are a floor (unset: off). Entry costs are never touched.
  skipThin?: boolean
  // Uber fragments a Nightmare (T17) boss drops a kill (unset: 2).
  nightmareFrags?: number
}

// 'unid' = unidentified trade listings; 'median' is the poe.ninja price.
export type PriceMode = 'unid' | 'min' | 'median' | 'custom'
// Where the price on a row came from.
// 'thin': poe.ninja's row is a thin market and Skip low confidence counts it as 0.
// 'varies': a rolled unique with no unidentified trade price yet. It counts
// as 0 rather than at poe.ninja's one misleading price (Guy's pick C1).
export type PriceSource = 'trade' | 'ninja' | 'custom' | 'thin' | 'varies'

// Price found on official trade, for drops poe.ninja can't price properly.
export type { TradeQuote }
export { tradeQuery, unidentifiedTradeUrl } from '../shared/unid-prices'

export interface VariantStats {
  min: number
  median: number
  max: number
  count: number
}

export interface Prices {
  price: (name: string, variant?: string) => number | null
  // The row price() reads, when it's a thin market.
  thin: (name: string, variant?: string) => PriceItem | null
  // skipThin: leave thin-market rows out of the spread.
  variants: (name: string, skipThin?: boolean) => VariantStats | null
  // Every poe.ninja row for this name is a thin market.
  allThin: (name: string) => boolean
  trade: (name: string) => TradeQuote | null
}

export type RateSource = 'custom' | 'community' | 'mine' | 'estimate' | 'none'

export interface DropRow {
  name: string
  variant?: string
  chance: number | null
  rateSource: RateSource
  qty: number
  price: number | null
  // chance x qty x price; 0 when either is unknown or the drop is left out.
  value: number
  included: boolean
  // Left out by the planned-runs rule (not by hand).
  tooRare: boolean
  // Variant spread on poe.ninja, for items priced by mode.
  spread: VariantStats | null
  priceMode: PriceMode | null
  priceSource: PriceSource | null
  // Trade listings behind the price, when it came from trade.
  listings: number | null
}

export interface BossResult {
  boss: Boss
  entry: number
  entryMissing: string[]
  loot: number
  profit: number
  perHour: number
  runSeconds: number
  drops: DropRow[]
  // Drops with a chance but no price, or a price but no chance.
  unpriced: number
  // Counted rolled uniques with no unidentified trade price yet (left out).
  varies: string[]
  unrated: number
  // Drops using an estimated chance rather than a measured one.
  estimated: number
  hasRates: boolean
  // Has rates and a known entry cost, so the profit means something.
  ready: boolean
  kills: number
  // Average actual loot over the player's logged kills.
  myLoot: number | null
  // Drops left out of the loot (rare or switched off).
  excluded: number
}

// Prices by item name. Gems and some uniques have several variants
// (level/quality, links); take the requested one, else the plain one,
// else the cheapest, so values lean conservative.
export function priceResolver (items: PriceItem[], trade: (name: string) => TradeQuote | null = () => null): Prices {
  const byName = new Map<string, PriceItem[]>()
  for (const item of items) {
    const list = byName.get(item.name)
    if (list) list.push(item)
    else byName.set(item.name, [item])
  }
  const variants = (name: string, skipThin = false): VariantStats | null => {
    const list = byName.get(name)?.filter(i => !skipThin || !isThin(i))
    if (!list?.length) return null
    const values = list.map(i => i.chaos).sort((a, b) => a - b)
    const mid = Math.floor(values.length / 2)
    const median = values.length % 2 ? values[mid] : (values[mid - 1] + values[mid]) / 2
    return { min: values[0], median, max: values[values.length - 1], count: values.length }
  }
  const row = (name: string, variant?: string): PriceItem | null =>
    pickRow(byName.get(name) ?? [], variant, { fallback: true })
  const price = (name: string, variant?: string): number | null => row(name, variant)?.chaos ?? null
  const thin = (name: string, variant?: string): PriceItem | null => {
    const r = row(name, variant)
    return r && isThin(r) ? r : null
  }
  const allThin = (name: string): boolean => {
    const list = byName.get(name)
    return !!list?.length && list.every(isThin)
  }
  return { price, variants, trade, thin, allThin }
}

export interface DropPrice {
  price: number | null
  spread: VariantStats | null
  mode: PriceMode | null
  source: PriceSource | null
  listings: number | null
}

// Price for a drop, honouring the player's choice for roll-dependent items.
// Trade fills in until poe.ninja has a row. An unidentified rolled unique has
// no price until its trade price is known: poe.ninja's one row for it is a
// guess at a roll nobody has seen.
export function dropPrice (d: BossDrop, prices: Prices, prefs: BossPrefs): DropPrice {
  const custom = prefs.customPrices[d.name]
  const chosen = prefs.priceModes[d.name]
  const mode: PriceMode | null = chosen ?? (d.variable ? 'unid' : null)
  const quote = prices.trade(d.name)
  if (mode == null) {
    // Your price, set from the drop's line (any drop, not only rolled ones).
    if (custom != null) return { price: custom, spread: null, mode, source: 'custom', listings: null }
    const ninja = prices.price(d.name, d.variant)
    if (ninja != null && prefs.skipThin && prices.thin(d.name, d.variant)) return { price: 0, spread: null, mode, source: 'thin', listings: null }
    if (ninja != null) return { price: ninja, spread: null, mode, source: 'ninja', listings: null }
    if (quote) return { price: quote.chaos, spread: null, mode, source: 'trade', listings: quote.listings }
    return { price: null, spread: null, mode, source: null, listings: null }
  }
  const spread = prices.variants(d.name, prefs.skipThin)
  if (mode === 'custom' && custom != null) return { price: custom, spread, mode, source: 'custom', listings: null }
  if (mode === 'unid' && quote) return { price: quote.chaos, spread, mode, source: 'trade', listings: quote.listings }
  if (mode === 'unid') return { price: null, spread, mode, source: 'varies', listings: null }
  const ninja = spread ? (mode === 'min' ? spread.min : spread.median) : null
  // Every variant thin, with Skip low confidence on: counts as 0 like any thin row.
  if (ninja == null && prefs.skipThin && prices.allThin(d.name)) return { price: 0, spread: null, mode, source: 'thin', listings: null }
  return { price: ninja, spread, mode, source: ninja == null ? null : 'ninja', listings: null }
}

// Whether a drop needs a trade lookup at these settings.
export function needsTrade (d: Pick<BossDrop, 'name' | 'variant'>, prices: Prices, prefs: BossPrefs): boolean {
  const chosen = prefs.priceModes[d.name]
  if (chosen && chosen !== 'unid') return false
  return chosen === 'unid' || VARIABLE_ITEMS.has(d.name) || prices.price(d.name, d.variant) == null
}

// Names to look up on trade: the opened boss first, then the rest, so the
// ranking fills in over time.
export function tradeWanted (bosses: Boss[], selectedId: string | null, prefs: BossPrefs, prices: Prices): string[] {
  const ordered = [...bosses].sort((a, b) => Number(b.id === selectedId) - Number(a.id === selectedId))
  const names = new Set<string>()
  for (const boss of ordered) {
    for (const d of dropList(boss, prefs)) {
      if (needsTrade(d, prices, prefs)) names.add(d.name)
    }
  }
  return [...names]
}

// Average copies of each drop a kill, for bosses that drop several of one
// item (Nightmare fragments). Can pass 1.
export function observedCopies (kills: KillRecord[]): Map<string, number> {
  const total = new Map<string, number>()
  for (const kill of kills) {
    for (const d of kill.drops) total.set(d.name, (total.get(d.name) ?? 0) + d.qty)
  }
  const out = new Map<string, number>()
  for (const [name, n] of total) out.set(name, n / kills.length)
  return out
}

export function observedRates (kills: KillRecord[]): Map<string, number> {
  const seen = new Map<string, number>()
  for (const kill of kills) {
    const names = new Set(kill.drops.map(d => d.name))
    for (const name of names) seen.set(name, (seen.get(name) ?? 0) + 1)
  }
  const out = new Map<string, number>()
  for (const [name, n] of seen) out.set(name, n / kills.length)
  return out
}

// A logged drop, priced the same way as its row in the drop list.
export function killDropPrice (d: { name: string, variant?: string }, prices: Prices, prefs: BossPrefs): number | null {
  return dropPrice({ name: d.name, chance: null, variant: d.variant, variable: VARIABLE_ITEMS.has(d.name) }, prices, prefs).price
}

// The log doesn't name the tier of a shared arena, but its level does: uber
// fights are level 85, normal ones 83 or 84 (real Client.txt logs).
export function bossesAtLevel<T extends { tier: Boss['tier'] }> (bosses: T[], level: number | null): T[] {
  if (level == null) return bosses
  const tier = level >= 85 ? 'uber' : 'pinnacle'
  const match = bosses.filter(b => b.tier === tier)
  return match.length ? match : bosses
}

// For the icon's card: the most valuable first, so an expensive drop with no
// known chance isn't hidden behind cheap ones that have one.
export function cardDrops (drops: DropRow[], n: number): DropRow[] {
  return [...drops].sort((a, b) => (b.price ?? -1) - (a.price ?? -1)).slice(0, n)
}

function dropList (boss: Boss, prefs: BossPrefs): BossDrop[] {
  const list: BossDrop[] = [...boss.drops]
  const known = new Set(list.map(d => d.name))
  const add = (name: string, variant?: string) => {
    if (known.has(name)) return
    known.add(name)
    list.push({ name, chance: null, variant, variable: VARIABLE_ITEMS.has(name) })
  }
  for (const d of prefs.extraDrops[boss.id] ?? []) add(d.name, d.variant)
  for (const kill of prefs.kills[boss.id] ?? []) {
    for (const d of kill.drops) add(d.name, d.variant)
  }
  return list
}

// With this many logged kills, your own drop rates replace the community
// ones (rates are per patch and community samples age quickly).
export const OWN_RATE_KILLS = 20
// What entryMissing names for a boss whose entry isn't known (Boss.entryUnknown).
export const UNKNOWN_ENTRY = 'its entry (not known yet)'
// A boss with no other rates uses yours from this many kills: one kill would
// make every drop read 100% or 0%.
export const OWN_RATE_MIN_KILLS = 5

export function evaluateBoss (
  boss: Boss,
  prefs: BossPrefs,
  prices: Prices
): BossResult {
  const price = prices.price
  const toggles = prefs.dropToggles[boss.id] ?? {}
  const minChance = prefs.plannedRuns > 0 ? 1 / prefs.plannedRuns : 0
  const kills = prefs.kills[boss.id] ?? []
  const copies = boss.tier === 'nightmare'
  const mine = copies ? observedCopies(kills) : observedRates(kills)
  const custom = prefs.rates[boss.id] ?? {}
  const estimates = boss.estimates ?? ESTIMATED_RATES[boss.id] ?? {}

  let entry = 0
  const entryMissing: string[] = []
  for (const e of boss.entry) {
    const p = price(e.name)
    if (p == null) entryMissing.push(e.name)
    else entry += p * e.qty
  }
  if (boss.entryUnknown) entryMissing.push(UNKNOWN_ENTRY)
  if (prefs.ownEntry) { entry = 0; entryMissing.length = 0 }

  let unpriced = 0
  let unrated = 0
  const varies: string[] = []
  const drops: DropRow[] = dropList(boss, prefs).map(d => {
    let chance: number | null = null
    let rateSource: RateSource = 'none'
    if (custom[d.name] != null) {
      chance = custom[d.name]; rateSource = 'custom'
    } else if (kills.length >= OWN_RATE_KILLS) {
      chance = mine.get(d.name) ?? 0; rateSource = 'mine'
    } else if (d.chance != null) {
      chance = d.chance; rateSource = 'community'
    } else if (kills.length >= OWN_RATE_MIN_KILLS) {
      chance = mine.get(d.name) ?? 0; rateSource = 'mine'
    } else if (estimates[d.name] != null) {
      chance = estimates[d.name] / 100; rateSource = 'estimate'
    }
    let qty = d.estimateQty && rateSource !== 'estimate' ? 1 : d.qty ?? 1
    // Copies a kill past one (your Nightmare kill log): the rest goes in qty.
    if (copies && rateSource === 'mine' && chance != null && chance > 1) { qty = chance; chance = 1 }
    const { price: p, spread, mode, source, listings } = dropPrice(d, prices, prefs)
    const tooRare = chance != null && chance > 0 && chance < minChance
    const included = toggles[d.name] ?? !tooRare
    if (chance == null) unrated++
    else if (source === 'varies' && chance > 0 && included) varies.push(d.name)
    else if (p == null && chance > 0 && included) unpriced++
    const value = included && chance != null && p != null ? chance * qty * p : 0
    return { name: d.name, variant: d.variant, chance, rateSource, qty, price: p, value, included, tooRare, spread, priceMode: mode, priceSource: source, listings }
  })
  drops.sort((a, b) => b.value - a.value || (b.price ?? 0) - (a.price ?? 0))

  const loot = drops.reduce((n, d) => n + d.value, 0)
  const hasRates = drops.some(d => d.chance != null && d.chance > 0)
  const excluded = drops.filter(d => !d.included).length
  const estimated = drops.filter(d => d.rateSource === 'estimate').length
  const runSeconds = prefs.runSeconds[boss.id] ?? boss.runSeconds
  const profit = loot - entry
  const perHour = runSeconds > 0 ? profit * 3600 / runSeconds : 0

  let myLoot: number | null = null
  if (kills.length) {
    let total = 0
    for (const kill of kills) {
      for (const d of kill.drops) total += (killDropPrice(d, prices, prefs) ?? 0) * d.qty
    }
    myLoot = total / kills.length
  }

  return { boss, entry, entryMissing, loot, profit, perHour, runSeconds, drops, unpriced, varies, unrated, estimated, hasRates, ready: hasRates && !entryMissing.length, kills: kills.length, myLoot, excluded }
}

export interface Luck {
  // Share of runs whose loot is worth more than the entry.
  beatEntry: number
  medianProfit: number
  // Share of expected loot that comes from the single most valuable drop.
  topShare: number
  topName: string | null
  // Runs it takes on average to see the top drop once.
  runsForTop: number | null
  // Expected profit with the top drop taken out.
  profitWithoutTop: number
}

// Small seeded PRNG so the luck numbers do not jitter between renders.
function mulberry32 (seed: number) {
  return () => {
    seed |= 0; seed = seed + 0x6D2B79F5 | 0
    let t = Math.imul(seed ^ seed >>> 15, 1 | seed)
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t
    return ((t ^ t >>> 14) >>> 0) / 4294967296
  }
}

// Simulates runs treating each drop as independent. Real pinnacle drops are
// not fully independent (a boss drops a fixed number of uniques), so this
// is a rough guide to how swingy a boss is, not an exact distribution.
export function luck (r: BossResult, runs = 4000): Luck {
  const rated = r.drops.filter(d => d.included && d.chance != null && d.chance > 0 && d.price != null)
  const top = rated[0] ?? null
  const rand = mulberry32(0x5eed)
  const profits: number[] = []
  let wins = 0
  for (let i = 0; i < runs; i++) {
    let loot = 0
    for (const d of rated) {
      if (rand() < d.chance!) loot += d.price! * d.qty
    }
    if (loot > r.entry) wins++
    profits.push(loot - r.entry)
  }
  profits.sort((a, b) => a - b)
  return {
    beatEntry: runs ? wins / runs : 0,
    medianProfit: profits.length ? profits[Math.floor(profits.length / 2)] : -r.entry,
    topShare: top && r.loot > 0 ? top.value / r.loot : 0,
    topName: top?.name ?? null,
    runsForTop: top?.chance ? 1 / top.chance : null,
    profitWithoutTop: r.profit - (top?.value ?? 0)
  }
}

export function formatRunTime (seconds: number): string {
  return formatClock(Math.round(seconds) * 1000)
}

// Accepts "4:30", "4.5" (minutes) or "270s".
export function parseRunTime (text: string): number | null {
  const t = text.trim()
  let m = /^(\d+):(\d{1,2})$/.exec(t)
  if (m) return Number(m[1]) * 60 + Number(m[2])
  m = /^(\d+)s$/.exec(t)
  if (m) return Number(m[1])
  const n = Number(t)
  return Number.isFinite(n) && n > 0 ? Math.round(n * 60) : null
}
