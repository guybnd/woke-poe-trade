// Set a new price on a Faustus listing from the price check (Guy's R1,
// 2026-11-24). The app never changes the game: the price you save is a to-do
// on the Listed row until a read sees the listing at that price.
// Pure: no Vue, no IO.
import type { Listing } from './faustus'

export interface TargetPrice { amount: number, currency: TradeCurrency, at: number }

// What the price check knows of its item, from the copied text.
export interface CheckedNames {
  // The line under "Rarity:": a unique's or rare's own name, else its type.
  name: string
  // A rare or unique's base: the line after its name.
  base?: string
  rarity?: string
  mapTier?: number
  gemLevel?: number
}

// The name lines of an item's game text.
export function namesOfText (rawText: string): { name: string, base?: string } | null {
  const lines = rawText.split(/\r?\n/).map(l => l.trim())
  const at = lines.findIndex(l => l.startsWith('Rarity:'))
  if (at < 0 || !lines[at + 1] || lines[at + 1].startsWith('--')) return null
  const base = lines[at + 2] && !lines[at + 2].startsWith('--') ? lines[at + 2] : undefined
  return { name: lines[at + 1], ...(base ? { base } : {}) }
}

// A copy's prefixes the listing's name doesn't carry (Foulborn it does).
const strip = (s: string) => s.replace(/^(Superior|Synthesised|Fated) /, '')

// Your listings of the checked item. A unique or rare by its own name (and
// base); anything else by its type, a map by its tier too, a gem by its level.
export function listingsFor (c: CheckedNames, listings: readonly Listing[]): Listing[] {
  const name = strip(c.name)
  return listings.filter(l => {
    if (c.mapTier != null && l.mapTier != null && c.mapTier !== l.mapTier) return false
    if (c.gemLevel != null && l.gemLevel != null && c.gemLevel !== l.gemLevel) return false
    if (l.name && (c.rarity === 'Unique' || c.rarity === 'Rare')) {
      return l.name === name && (!c.base || strip(c.base) === l.baseType || strip(c.base) === l.typeLine)
    }
    return !l.name && (l.typeLine === name || l.baseType === name)
  })
}

// The currencies a price is set in: PoE 2 prices under a divine in exalts.
export type TradeCurrency = 'chaos' | 'divine' | 'exalted'
type TradePrice = { amount: number, currency: TradeCurrency }

// A price as the trade site takes it: divines from 1 div up, else chaos (or,
// given `exalt`, PoE 2's exalt rate in chaos, exalts).
export function asTradePrice (chaos: number, divine: number | null, exalt?: number | null): TradePrice {
  if (divine && chaos >= divine) {
    const d = chaos / divine
    return { amount: d >= 10 ? Math.round(d) : Math.round(d * 10) / 10, currency: 'divine' }
  }
  if (exalt) return { amount: Math.max(1, Math.round(chaos / exalt)), currency: 'exalted' }
  return { amount: Math.max(1, Math.round(chaos)), currency: 'chaos' }
}

// One step under a price: 1c (1 ex), 0.1 div, or 1 div from 10 div up.
export function stepUnder (p: TradePrice, divine: number | null, exalt?: number | null): TradePrice {
  if (p.currency === 'chaos' || p.currency === 'exalted') return { amount: Math.max(1, p.amount - 1), currency: p.currency }
  const step = p.amount > 10 ? 1 : 0.1
  const amount = Math.round((p.amount - step) * 10) / 10
  if (amount >= 1 || !divine) return { amount: Math.max(0.1, amount), currency: 'divine' }
  return asTradePrice(amount * divine, divine, exalt)
}

// The two suggestions from the cheapest other ask (chaos, for your whole
// stack): one step under it, and matching it.
// `asListed`: the cheapest ask as its seller priced it; when it's for the same
// stack size as yours, the suggestion copies it (20c stays 20c).
// `exalt`: PoE 2's exalt rate (chaos): the small unit is exalts.
export function suggestions (cheapestChaos: number | null, divine: number | null, asListed?: { amount: number, currency: string, stack: number } | null, stack = 1, exalt?: number | null) {
  if (cheapestChaos == null || !(cheapestChaos > 0)) return null
  const small = exalt ? 'exalted' : 'chaos'
  // A fraction of a chaos isn't copied (a step under it would be above it).
  const same = asListed && asListed.stack === Math.max(1, stack) &&
    ((asListed.currency === small && asListed.amount >= 1) || asListed.currency === 'divine')
  const match = same ? { amount: asListed.amount, currency: asListed.currency as TradeCurrency } : asTradePrice(cheapestChaos, divine, exalt)
  return { under: stepUnder(match, divine, exalt), match }
}

// The to-do still stands: the listing doesn't ask that price yet.
export function targetOpen (t: TargetPrice | undefined, l: Listing): t is TargetPrice {
  return t != null && !(l.price.amount === t.amount && l.price.currency === t.currency)
}

// `unit`: how another currency reads (PoE 2's tags, "ex" for exalted:
// sales-store saleUnit). PoE 1 keeps the tag ("5 exalted").
export function priceLabel (p: { amount: number, currency: string }, unit: (currency: string) => string = c => c): string {
  return p.currency === 'divine' ? `${p.amount} div` : p.currency === 'chaos' ? `${p.amount}c` : `${p.amount} ${unit(p.currency)}`
}

// A listing's explicit mods (its tooltip data) all on the checked copy: the
// same rolls, so this is the very item, not another copy of the name
// (Guy, 2026-12-02: a Watcher's Eye showed every Watcher's Eye listed).
// null: the listing has no mods to tell by.
export function sameMods (rawText: string, tip: Record<string, unknown> | undefined): boolean | null {
  const mods = tip?.explicitMods
  if (!Array.isArray(mods) || !mods.length) return null
  const lines = new Set(rawText.split(/\r?\n/).map(modLine))
  return mods.every(m => {
    const d = typeof m === 'string' ? m : (m as { description?: unknown })?.description
    return typeof d === 'string' && d.split('\n').every(l => lines.has(modLine(l)))
  })
}

// A mod line as the trade site words it: no roll range (Ctrl+Alt+C's
// "6(4-6)%") and no "(implicit)"-style tag.
function modLine (l: string): string {
  return l.trim()
    .replace(/ — Unscalable Value$/, '')
    .replace(/(\d)\(-?[\d.]+(?:--?[\d.]+)?\)/g, '$1')
    .replace(/ \((?:implicit|fractured|crafted|enchant|scourge|crucible|desecrated|rune)\)$/, '')
}

// Your listings that are this very copy, when its mods tell; else all of them.
export function sameCopies (rawText: string, matches: Listing[]): Listing[] {
  if (matches.length < 2) return matches
  const same = matches.filter(l => sameMods(rawText, l.tip) === true)
  return same.length ? same : matches
}

// A suggestion your listing already asks (or already beats) isn't worth a button.
// `rates`: chaos per trade tag for any other currency (sales-store's rates:
// PoE 2's greater-exalted-orb, artificers...).
export function asksAtMost (l: { price: { amount: number, currency: string } }, p: TradePrice, divine: number | null, exalt?: number | null, rates?: Readonly<Record<string, unknown>>): boolean {
  if (l.price.currency === p.currency) return l.price.amount <= p.amount
  const other = (cur: string) => { const r = rates?.[cur]; return typeof r === 'number' && r > 0 ? r : null }
  const rate = (cur: string) => cur === 'chaos' ? 1 : cur === 'divine' && divine ? divine : cur === 'exalted' && exalt ? exalt : other(cur)
  const c = (x: { amount: number, currency: string }) => { const r = rate(x.currency); return r != null ? x.amount * r : null }
  const a = c(l.price); const b = c(p)
  return a != null && b != null && a <= b
}
