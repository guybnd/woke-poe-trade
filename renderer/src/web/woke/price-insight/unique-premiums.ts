// Unique premiums: what each version of a unique is worth against a plain copy
// (no 5 or 6 links, not corrupted, not foil, not Foulborn), as a multiplier:
// "6L ×4.2 · 5L ×1.3 · Corrupted ×0.9 · Foil ×6" (WOKEPOET-901).
//
// Sources:
// - poe.ninja: its unique rows come apart by links ("Varnished Coat, 6L") and
//   Foulborn copies have rows of their own ("Foulborn Carcass Jack"). PoE 1 only:
//   poe.ninja's PoE 2 unique rows are one per unique, uncorrupted, no sockets.
// - Your own searches (unique-reads.ts): a search of the unique by name alone,
//   with just one property asked for (Corrupted, Foil, an extra rune socket),
//   gives that version's price. poe.ninja has no row for those.
// Only what there is data for is shown. Pure: no Vue or IO.

import type { FilterOrGroup, ItemFilters } from '@/web/price-check/filters/interfaces'
import { createTradeRequest, type TradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { lookupsOf } from '@/web/price-check/filters/util'

export type PremiumKey = '6L' | '5L' | 'corrupted' | 'foil' | 'foulborn' | 'sockets'
export type ReadTag = PremiumKey | 'plain'

/** A poe.ninja row as the price list keeps it (Prices.ts). */
export interface NinjaRow { name: string, variant?: string, chaos: number }

/** One of your searches of a unique by name, with the one property it asked for. */
export interface OwnRead {
  /** Made in PoE 2; left out: PoE 1. */
  g?: 'poe2'
  league: string
  name: string
  tag: ReadTag
  /** Sockets asked for (PoE 2 'sockets' only). */
  s?: number
  /** The verdict's fair price, chaos. */
  fair: number
  /** Listings behind it. */
  n: number
  ts: number
}

export interface ItemFacts {
  links: number
  corrupted: boolean
  foil: boolean
  foulborn: boolean
  /** PoE 2: augmentable (rune) sockets. */
  sockets: number
}

export interface Premium {
  key: PremiumKey
  label: string
  /**
   * Multiplier; `high` differs when several rows price the version (Foulborn's mods).
   * null: no plain price to trust, so the chip shows the price alone.
   */
  low: number | null
  high: number | null
  /** The version's own price, chaos; `priceHigh` differs with `high`. */
  price: number
  priceHigh: number
  source: 'ninja' | 'mine'
  /** Sockets of the read (PoE 2 'sockets'). */
  s?: number
  /** The checked item is this version. */
  applies: boolean
  /** One line for the hover. */
  why: string
}

export interface PremiumInput {
  game: 'poe1' | 'poe2'
  /** poe.ninja's plain row for this unique (same base and variant, no links). */
  plain: NinjaRow | null
  l6: NinjaRow | null
  l5: NinjaRow | null
  /** poe.ninja's "Foulborn <name>" rows. */
  foulborn: NinjaRow[]
  /** The item's base variant ("Varnished Coat"), to keep Foulborn rows on the same base. */
  baseVariant?: string
  /** Your reads of this unique in this league and game, any age. */
  reads: OwnRead[]
  item: ItemFacts
  now: number
  /** Chaos per divine: poe.ninja's plain row under MIN_PLAIN_DIV isn't compared against. */
  divine?: number
}

/** poe.ninja's prices under this many divines are too thin to divide by (thin, noisy). */
export const MIN_PLAIN_DIV = 0.01
const TOO_CHEAP = ` (its plain row is under ${MIN_PLAIN_DIV} div, too cheap to compare against)`

export const LABELS: Record<PremiumKey, string> = {
  '6L': '6-link',
  '5L': '5-link',
  'corrupted': 'Corrupted',
  'foil': 'Foil',
  'foulborn': 'Foulborn',
  'sockets': 'Sockets'
}

const ORDER: Record<'poe1' | 'poe2', PremiumKey[]> = {
  poe1: ['6L', '5L', 'corrupted', 'foil', 'foulborn'],
  poe2: ['corrupted', 'sockets']
}

/** A read older than this isn't used. */
export const READ_MAX_AGE_MS = 7 * 24 * 60 * 60 * 1000

const LINKED = /(^|, )[56]L$/

/** "Varnished Coat, 6L" → "Varnished Coat": the variant without links. */
export function unlinkedVariant (variant: string | undefined): string | undefined {
  if (!variant) return undefined
  const v = variant.replace(LINKED, '')
  return v || undefined
}

/** The Foulborn rows on the item's base (the whole variant: "Varnished Coat", "2 Jewels"), without links. */
export function foulbornRows (rows: NinjaRow[], baseVariant: string | undefined): NinjaRow[] {
  const base = baseVariant
  return rows.filter(r => r.chaos > 0 && !LINKED.test(r.variant ?? '') &&
    (!base || r.variant === base || (r.variant ?? '').endsWith(`, ${base}`)))
}

function latest (reads: OwnRead[], tag: ReadTag, now: number): OwnRead | null {
  let best: OwnRead | null = null
  for (const r of reads) {
    if (r.tag !== tag || !(r.fair > 0) || now - r.ts > READ_MAX_AGE_MS) continue
    if (!best || r.ts > best.ts) best = r
  }
  return best
}

function appliesTo (key: PremiumKey, item: ItemFacts, read: OwnRead | null): boolean {
  switch (key) {
    case '6L': return item.links === 6
    case '5L': return item.links === 5
    case 'corrupted': return item.corrupted
    case 'foil': return item.foil
    case 'foulborn': return item.foulborn
    case 'sockets': return read?.s != null && item.sockets >= read.s
  }
}

export function premiumsFor (input: PremiumInput, ago: (ts: number) => string = () => ''): Premium[] {
  const out: Premium[] = []
  const plainRead = latest(input.reads, 'plain', input.now)
  const plain = input.plain && input.plain.chaos > 0 ? input.plain.chaos : null
  // A plain price poe.ninja reads off near-worthless copies: nothing is divided by it.
  const ninjaBase = plain != null && !(input.divine && plain < input.divine * MIN_PLAIN_DIV) ? plain : null
  const ratio = (chaos: number, base: number | null) => base ? chaos / base : null
  for (const key of ORDER[input.game]) {
    let low: number | null = null
    let high: number | null = null
    let price = 0
    let priceHigh = 0
    let source: Premium['source'] = 'ninja'
    let why = ''
    let read: OwnRead | null = null
    const linkedRow = key === '6L' ? input.l6 : key === '5L' ? input.l5 : null
    if (input.game === 'poe1' && linkedRow && plain != null && linkedRow.chaos > 0) {
      low = high = ratio(linkedRow.chaos, ninjaBase)
      price = priceHigh = linkedRow.chaos
      why = `poe.ninja's ${LABELS[key]} row` + (ninjaBase ? ' against its plain row' : TOO_CHEAP)
    } else if (input.game === 'poe1' && key === 'foulborn' && plain != null) {
      const rows = foulbornRows(input.foulborn, input.baseVariant)
      if (rows.length) {
        price = Math.min(...rows.map(r => r.chaos))
        priceHigh = Math.max(...rows.map(r => r.chaos))
        low = ratio(price, ninjaBase)
        high = ratio(priceHigh, ninjaBase)
        why = (rows.length === 1 ? 'poe.ninja\'s Foulborn row' : `poe.ninja's ${rows.length} Foulborn rows (one per Foulborn mod)`) +
          (ninjaBase ? ' against its plain row' : TOO_CHEAP)
      }
    }
    if (!(price > 0)) {
      read = latest(input.reads, key, input.now)
      // Against your own plain search when there is one, else poe.ninja's plain row.
      const base = plainRead?.fair ?? ninjaBase
      if (read) {
        low = high = ratio(read.fair, base)
        price = priceHigh = read.fair
        source = 'mine'
        const what = key === 'sockets' && read.s != null ? `${read.s} sockets` : LABELS[key]
        why = `your search for ${what} copies ${ago(read.ts)} (${read.n} listings)` +
          (plainRead ? ` against your plain search ${ago(plainRead.ts)}` : ninjaBase ? ' against poe.ninja\'s plain row' : ', no plain price to compare against')
      }
    }
    if (!(price > 0) || (low != null && !(low > 0 && Number.isFinite(high)))) continue
    out.push({ key, label: key === 'sockets' && read?.s != null ? `${read.s} sockets` : LABELS[key], low, high, price, priceHigh, ...(key === 'sockets' && read?.s != null ? { s: read.s } : {}), source, applies: appliesTo(key, input.item, read), why })
  }
  return out
}

/** "4.2", "17", "0.9". */
export function multText (m: number): string {
  if (m >= 10) return String(Math.round(m))
  const r = Math.round(m * 10) / 10
  return r === 0 ? '0.1' : String(r)
}

/** "120 c", or "4.3 c–15 c" for a range, in the app's price format. */
export function premiumPrice (p: Premium, format: (chaos: number) => string): string {
  const a = format(p.price)
  const b = format(p.priceHigh)
  return a === b ? a : `${a}–${b}`
}

/** "×4.2", or "×2–9" for a range; empty with no plain price to compare. */
export function premiumText (p: Premium): string {
  if (p.low == null || p.high == null) return ''
  const a = multText(p.low)
  const b = multText(p.high)
  return a === b ? `×${a}` : `×${a}–${b}`
}

// What the built trade request may ask for and still be one version's price:
// the name, listing options, and the one property. Anything else (a mod row,
// socket colours, quality, item level, Sanctified, influences...) narrows the
// search to copies the version's price isn't about.
type Leaf = Record<string, unknown>
const OFF = (v: Leaf) => v.option === 'false'
const ALLOWED: Record<string, Record<string, (v: Leaf, game: 'poe1' | 'poe2') => boolean>> = {
  trade_filters: { price: () => true, collapse: () => true, indexed: () => true },
  type_filters: { category: () => true, rarity: (v) => v.option === 'uniquefoil' },
  misc_filters: {
    corrupted: () => true,
    foulborn_item: () => true,
    vestigial: OFF,
    mirrored: OFF,
    split: OFF,
    gem_imbued: OFF,
    fractured_item: OFF
  },
  socket_filters: { links: (_v, game) => game === 'poe1' },
  equipment_filters: { rune_sockets: (_v, game) => game === 'poe2' }
}

/** The request asks for nothing beyond the name and the allowed properties. */
export function requestIsClean (req: TradeRequest, game: 'poe1' | 'poe2'): boolean {
  for (const g of req.query.stats) {
    if (g.disabled) continue
    if (g.filters.some(f => !f.disabled)) return false
  }
  for (const [group, body] of Object.entries(req.query.filters as Record<string, { filters?: Record<string, Leaf | undefined> } | undefined>)) {
    for (const [key, v] of Object.entries(body?.filters ?? {})) {
      if (v == null || Object.values(v).every(x => x === undefined)) continue
      if (!ALLOWED[group]?.[key]?.(v, game)) return false
    }
  }
  return true
}

/**
 * What a search tells about one version of a unique: searched by name alone
 * (no mod ticked, no other filter) and asking for at most one of the
 * properties, or null when it says nothing clean (several properties, mods or
 * other filters on, "any" corruption, a 5-link search that takes 6-links too).
 */
export function classifySearch (filters: ItemFilters, stats: FilterOrGroup[], game: 'poe1' | 'poe2'): { tag: ReadTag, s?: number } | null {
  let sockets: number | undefined
  for (const row of stats) {
    if (row.group) {
      if (!row.meta.disabled) return null
      continue
    }
    if (row.disabled) continue
    // PoE 2's sockets row: the one row a read may have.
    if (game === 'poe2' && row.tradeId[0] === 'item.rune_sockets' && typeof row.roll?.min === 'number') {
      sockets = row.roll.min
      continue
    }
    return null
  }
  if (filters.addedMods?.length || filters.templateNot?.length) return null
  // Mirrored, vestigial or unidentified copies: not the version's price.
  if (filters.vestigial?.value || filters.mirrored?.disabled === false) return null
  if (filters.unidentified && !filters.unidentified.disabled) return null
  if (filters.searchRelaxed && !filters.searchRelaxed.disabled) return null
  if (filters.searchExact.sub && !filters.searchExact.sub.disabled) return null
  let req: TradeRequest
  try {
    req = createTradeRequest(filters, stats)
  } catch {
    return null
  }
  if (!requestIsClean(req, game)) return null
  const corrupted = filters.corrupted?.search
  if (!corrupted) return null
  // Foulborn and plain copies together.
  if (filters.foulborn?.value && !filters.foulborn.only) return null
  const ls = game === 'poe1' && filters.linkedSockets && !filters.linkedSockets.disabled ? filters.linkedSockets : null
  const links = ls?.value ?? 0
  const tags: Array<{ tag: ReadTag, s?: number }> = []
  if (links >= 6) tags.push({ tag: '6L' })
  else if (links === 5) {
    // 6-links are 5-linked too: only a search capped at 5 is the 5-link price.
    if (ls?.max !== 5) return null
    tags.push({ tag: '5L' })
  } else if (links > 0) return null
  if (corrupted === 'corrupted') tags.push({ tag: 'corrupted' })
  if (game === 'poe1' && filters.foil && !filters.foil.disabled) tags.push({ tag: 'foil' })
  // Foulborn copies only: the Foulborn chip's search (a Foulborn item's own takes plain copies too).
  if (game === 'poe1' && filters.foulborn?.only) tags.push({ tag: 'foulborn' })
  if (sockets != null && sockets > 0) tags.push({ tag: 'sockets', s: sockets })
  if (tags.length > 1) return null
  if (tags.length === 1) {
    // Any corruption mixes corrupted copies into the price.
    if (tags[0].tag !== 'corrupted' && corrupted !== 'not-corrupted') return null
    return tags[0]
  }
  return corrupted === 'not-corrupted' ? { tag: 'plain' } : null
}

// A chip's click: the price check's own filters set to that version alone, as
// the reads above expect (the name and one property), then searched. A second
// click puts the item's own filters back.

type FilterKeys = Exclude<keyof ItemFilters, 'trade'>

/** The item's own filters and rows, as they were before a chip's click. */
export interface VariantSnapshot {
  filters: Partial<Pick<ItemFilters, FilterKeys>>
  keys: FilterKeys[]
  rows: Array<{ disabled: boolean, min?: number | '' }>
}

const socketsRow = (stats: FilterOrGroup[]) =>
  stats.find((r): r is Extract<FilterOrGroup, { tradeId: string[] }> => !r.group && r.tradeId[0] === 'item.rune_sockets') ?? null

const copy = <T>(v: T): T => v == null ? v : JSON.parse(JSON.stringify(v))

export function snapshotVariant (filters: ItemFilters, stats: FilterOrGroup[]): VariantSnapshot {
  const keys = (Object.keys(filters) as Array<keyof ItemFilters>).filter((k): k is FilterKeys => k !== 'trade')
  const own: VariantSnapshot['filters'] = {}
  for (const k of keys) (own as Record<string, unknown>)[k] = copy(filters[k])
  return {
    filters: own,
    keys,
    rows: stats.map(r => r.group ? { disabled: r.meta.disabled } : { disabled: r.disabled, min: r.roll?.min })
  }
}

export function restoreVariant (filters: ItemFilters, stats: FilterOrGroup[], snap: VariantSnapshot) {
  for (const k of Object.keys(filters) as Array<keyof ItemFilters>) {
    if (k !== 'trade' && !snap.keys.includes(k)) Reflect.deleteProperty(filters, k)
  }
  for (const k of snap.keys) (filters as unknown as Record<string, unknown>)[k] = copy(snap.filters[k])
  stats.forEach((r, i) => {
    const s = snap.rows[i]
    if (!s) return
    if (r.group) {
      r.meta.disabled = s.disabled
    } else {
      r.disabled = s.disabled
      if (r.roll && s.min !== undefined) r.roll.min = s.min
    }
  })
}

/** The price check can search this version with the filters it has. */
export function canSearchVariant (p: Pick<Premium, 'key' | 's'>, filters: ItemFilters, stats: FilterOrGroup[]): boolean {
  switch (p.key) {
    case '6L':
    case '5L':
    case 'foil': return true
    case 'corrupted': return filters.corrupted != null
    case 'foulborn': return filters.foulborn != null
    case 'sockets': return p.s != null && socketsRow(stats)?.roll != null
  }
}

const offNumeric = (f: { disabled: boolean } | undefined) => { if (f) f.disabled = true }

/**
 * Sets the filters to search this version alone: the name, its property and
 * uncorrupted otherwise. Mod rows and the other narrowing filters go off, so the
 * chip's search is that version's price, not this copy's rolls.
 */
export function applyVariant (p: Pick<Premium, 'key' | 's'>, filters: ItemFilters, stats: FilterOrGroup[]) {
  const links = p.key === '6L' ? 6 : p.key === '5L' ? 5 : 0
  if (links) filters.linkedSockets = { value: links, ...(links === 5 ? { max: 5 } : {}), disabled: false }
  else offNumeric(filters.linkedSockets)
  if (filters.corrupted) filters.corrupted = { search: p.key === 'corrupted' ? 'corrupted' : 'not-corrupted' }
  if (p.key === 'foil') filters.foil = { disabled: false }
  else offNumeric(filters.foil)
  if (filters.foulborn) filters.foulborn = p.key === 'foulborn' ? { value: true, only: true } : { value: false }
  // Everything else that narrows the search.
  offNumeric(filters.whiteSockets)
  if (filters.socketColours) for (const tile of Object.values(filters.socketColours)) tile.disabled = true
  offNumeric(filters.notCatalysed)
  offNumeric(filters.quality)
  offNumeric(filters.itemLevel)
  offNumeric(filters.sanctified)
  for (const l of lookupsOf(filters)) l.disabled = true
  offNumeric(filters.unidentified)
  offNumeric(filters.veiled)
  if (filters.influences) for (const inf of filters.influences) inf.disabled = true
  if (filters.searchRelaxed) filters.searchRelaxed.disabled = true
  if (filters.searchExact.sub) filters.searchExact.sub.disabled = true
  if (filters.vestigial?.value) filters.vestigial = { value: false }
  if (filters.fractured?.value) filters.fractured = { value: false }
  if (filters.addedMods?.length) filters.addedMods = []
  if (filters.addedGroups?.length) filters.addedGroups = undefined
  if (filters.mirrored) filters.mirrored.disabled = true
  for (const r of stats) {
    if (r.group) {
      r.meta.disabled = true
    } else if (r.tradeId[0] === 'item.rune_sockets') {
      r.disabled = p.key !== 'sockets'
      if (p.key === 'sockets' && r.roll) r.roll.min = p.s
    } else {
      r.disabled = true
    }
  }
}
