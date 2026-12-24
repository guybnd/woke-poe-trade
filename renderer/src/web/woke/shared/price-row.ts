// Which price row an item takes when several match, and one divine rate:
// pure, so calculators and tests use it without loading prices.
export interface PriceRowLike { type?: string, name?: string, variant?: string | null, chaos: number }

// PoE 1's Wombgifts: poe.ninja lists each by item level ("Ancient Wombgift",
// "40"), and the low ones cost the most (174c at 40 against 14c at 75,
// Covens). An item goes with the highest level it reaches. PoE 2's have one
// plain row each.
export const WOMBGIFT_LEVELS = [40, 68, 75, 84]
export function wombgiftLevel (name: string, itemLevel: number): string | null {
  if (!name.endsWith(' Wombgift')) return null
  return String(WOMBGIFT_LEVELS.filter(l => l <= itemLevel).at(-1) ?? WOMBGIFT_LEVELS[0])
}

// With only a name to go by, an item is taken as a drop in a map of this tier
// (Guy, 2026-12-24). Tier 1 is area level 68.
export const ASSUMED_MAP_TIER = 15
export const ASSUMED_LEVEL = 67 + ASSUMED_MAP_TIER

// The row such a drop has, where poe.ninja lists the item by level.
export function isMapDropRow (row: { name?: string, variant?: string | null }): boolean {
  return !!row.name && !!row.variant && row.variant === wombgiftLevel(row.name, ASSUMED_LEVEL)
}

// PoE 2 lists some uniques on a Runemastered or Runeforged copy of their base
// too (1.0). A unique known by name is the one on its own base: a runic row
// counts only when it is the only kind there is (Constricting Command's hover
// showed a Runemastered Viper Cap's 5.3 ex, not its 24 ex).
const RUNIC_BASE = /^(Runemastered|Runeforged) /
export function isRunicBase (variant: string | null | undefined): boolean {
  return !!variant && RUNIC_BASE.test(variant)
}
export function withoutRunicBases<T extends { variant?: string | null }> (rows: readonly T[]): T[] {
  const plain = rows.filter(r => !isRunicBase(r.variant))
  return plain.length ? plain : [...rows]
}

// The row for an item known by name, of all its rows:
// - a variant asked for: that variant only (with `fallback`, else as below);
// - else the plain row (a currency's, when two types name it);
// - else the one a map drop has, for an item listed by level;
// - else the cheapest variant, so values lean conservative (a unique's on a
//   runic base only when it has no other).
export function pickRow<T extends PriceRowLike> (rows: readonly T[], variant?: string | null, opts: { fallback?: boolean } = {}): T | null {
  if (!rows.length) return null
  if (variant) {
    const exact = rows.find(r => r.variant === variant)
    if (exact || !opts.fallback) return exact ?? null
  }
  let plain: T | undefined
  for (const r of rows) {
    if (r.variant) continue
    if (!plain || (r.type === 'Currency' && plain.type !== 'Currency')) plain = r
  }
  if (plain) return plain
  const drop = rows.find(isMapDropRow)
  if (drop) return drop
  return cheapestRow(withoutRunicBases(rows)) ?? null
}

// The cheapest row, the first of equals.
export function cheapestRow<T extends { chaos: number }> (rows: readonly T[]): T | undefined {
  return rows.reduce<T | undefined>((m, r) => !m || r.chaos < m.chaos ? r : m, undefined)
}

// The Market's saved rows by item name.
export function rowsByName<T extends { name: string }> (items: Iterable<T>): Map<string, T[]> {
  const out = new Map<string, T[]>()
  for (const item of items) {
    const list = out.get(item.name)
    if (list) list.push(item)
    else out.set(item.name, [item])
  }
  return out
}

// The cheapest row of each name. `nameOf`: the name a row counts for, null to
// leave it out.
export function cheapestByName<T extends { chaos: number }> (items: Iterable<T>, nameOf: (item: T) => string | null): Map<string, T> {
  const out = new Map<string, T>()
  for (const item of items) {
    const name = nameOf(item)
    if (name == null) continue
    const seen = out.get(name)
    if (!seen || item.chaos < seen.chaos) out.set(name, item)
  }
  return out
}

// poe.ninja's live chaos price for an item listed by its name alone (currency,
// fragments, runes...), null with none. `ninja`: usePoeninja(). A Chaos Orb is
// 1 by definition: PoE 2's row reads 0.9998.
export function itemChaos (
  ninja: { findPriceByQuery: (query: { ns: string, name: string, variant: undefined }) => { chaos: number } | null },
  name: string
): number | null {
  if (name === 'Chaos Orb') return 1
  return ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
}

// One divine rate: live poe.ninja's, else the snapshot the window shows.
export function divineRate (live: number | null | undefined, snapshot?: number | null): number | null {
  return live ?? snapshot ?? null
}
