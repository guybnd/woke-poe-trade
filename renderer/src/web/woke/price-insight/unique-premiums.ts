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
  /** Multiplier; `high` differs when several rows price the version (Foulborn's mods). */
  low: number
  high: number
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
}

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

/** The Foulborn rows on the item's base, without links. */
export function foulbornRows (rows: NinjaRow[], baseVariant: string | undefined): NinjaRow[] {
  const base = baseVariant?.split(', ').at(-1)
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
  for (const key of ORDER[input.game]) {
    let low = 0
    let high = 0
    let price = 0
    let priceHigh = 0
    let source: Premium['source'] = 'ninja'
    let why = ''
    let read: OwnRead | null = null
    const linkedRow = key === '6L' ? input.l6 : key === '5L' ? input.l5 : null
    if (input.game === 'poe1' && linkedRow && input.plain && input.plain.chaos > 0 && linkedRow.chaos > 0) {
      low = high = linkedRow.chaos / input.plain.chaos
      price = priceHigh = linkedRow.chaos
      why = `poe.ninja's ${LABELS[key]} row against its plain row`
    } else if (input.game === 'poe1' && key === 'foulborn' && input.plain && input.plain.chaos > 0) {
      const rows = foulbornRows(input.foulborn, input.baseVariant)
      if (rows.length) {
        const mults = rows.map(r => r.chaos / input.plain!.chaos)
        low = Math.min(...mults)
        high = Math.max(...mults)
        price = Math.min(...rows.map(r => r.chaos))
        priceHigh = Math.max(...rows.map(r => r.chaos))
        why = rows.length === 1
          ? 'poe.ninja\'s Foulborn row against its plain row'
          : `poe.ninja's ${rows.length} Foulborn rows (one per Foulborn mod) against its plain row`
      }
    }
    if (!(low > 0)) {
      read = latest(input.reads, key, input.now)
      // Against your own plain search when there is one, else poe.ninja's plain row.
      const base = plainRead?.fair ?? input.plain?.chaos
      if (read && base && base > 0) {
        low = high = read.fair / base
        price = priceHigh = read.fair
        source = 'mine'
        const what = key === 'sockets' && read.s != null ? `${read.s} sockets` : LABELS[key]
        why = `your search for ${what} copies ${ago(read.ts)} (${read.n} listings) against ${plainRead ? `your plain search ${ago(plainRead.ts)}` : 'poe.ninja\'s plain row'}`
      }
    }
    if (!(low > 0) || !Number.isFinite(high)) continue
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

/** "×4.2", or "×2–9" for a range. */
export function premiumText (p: Premium): string {
  const a = multText(p.low)
  const b = multText(p.high)
  return a === b ? `×${a}` : `×${a}–${b}`
}

/**
 * What a search tells about one version of a unique: searched by name alone
 * (no mod ticked) and asking for at most one of the properties, or null when it
 * says nothing clean (several properties, mods ticked, "any" corruption).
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
  if (filters.addedMods?.length || filters.vestigial?.value || filters.mirrored?.disabled === false) return null
  if (filters.unidentified && !filters.unidentified.disabled) return null
  const corrupted = filters.corrupted?.search
  if (!corrupted) return null
  // Foulborn and plain copies together.
  if (filters.foulborn?.value && !filters.foulborn.only) return null
  const links = game === 'poe1' && filters.linkedSockets && !filters.linkedSockets.disabled ? filters.linkedSockets.value ?? 0 : 0
  const tags: Array<{ tag: ReadTag, s?: number }> = []
  if (links >= 5) tags.push({ tag: links >= 6 ? '6L' : '5L' })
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

// A chip's click: the price check's own filters set to that version, as the
// reads above expect (one property asked for), then searched. A second click
// puts the item's own filters back.

/** The filters a version chip changes, as the item had them. */
export interface VariantSnapshot {
  linkedSockets: ItemFilters['linkedSockets']
  corrupted: ItemFilters['corrupted']
  foil: ItemFilters['foil']
  foulborn: ItemFilters['foulborn']
  sockets: { disabled: boolean, min: number | '' | undefined } | null
}

const socketsRow = (stats: FilterOrGroup[]) =>
  stats.find((r): r is Extract<FilterOrGroup, { tradeId: string[] }> => !r.group && r.tradeId[0] === 'item.rune_sockets') ?? null

const copy = <T>(v: T): T => v == null ? v : JSON.parse(JSON.stringify(v))

export function snapshotVariant (filters: ItemFilters, stats: FilterOrGroup[]): VariantSnapshot {
  const row = socketsRow(stats)
  return {
    linkedSockets: copy(filters.linkedSockets),
    corrupted: copy(filters.corrupted),
    foil: copy(filters.foil),
    foulborn: copy(filters.foulborn),
    sockets: row ? { disabled: row.disabled, min: row.roll?.min } : null
  }
}

export function restoreVariant (filters: ItemFilters, stats: FilterOrGroup[], snap: VariantSnapshot) {
  filters.linkedSockets = copy(snap.linkedSockets)
  filters.corrupted = copy(snap.corrupted)
  filters.foil = copy(snap.foil)
  filters.foulborn = copy(snap.foulborn)
  const row = socketsRow(stats)
  if (row && snap.sockets) {
    row.disabled = snap.sockets.disabled
    if (row.roll) row.roll.min = snap.sockets.min
  }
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

/** Sets the filters to search this version alone: its property, uncorrupted otherwise. */
export function applyVariant (p: Pick<Premium, 'key' | 's'>, filters: ItemFilters, stats: FilterOrGroup[]) {
  const links = p.key === '6L' ? 6 : p.key === '5L' ? 5 : 0
  if (links) filters.linkedSockets = { value: links, disabled: false }
  else if (filters.linkedSockets) filters.linkedSockets.disabled = true
  if (filters.corrupted) filters.corrupted = { search: p.key === 'corrupted' ? 'corrupted' : 'not-corrupted' }
  if (p.key === 'foil') filters.foil = { disabled: false }
  else if (filters.foil) filters.foil.disabled = true
  if (filters.foulborn) filters.foulborn = p.key === 'foulborn' ? { value: true, only: true } : { value: false }
  const row = socketsRow(stats)
  if (row) {
    row.disabled = p.key !== 'sockets'
    if (p.key === 'sockets' && row.roll) row.roll.min = p.s
  }
}
