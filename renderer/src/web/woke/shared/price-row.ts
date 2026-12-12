// Which price row an item takes when several match, and one divine rate:
// pure, so calculators and tests use it without loading prices.
export interface PriceRowLike { type?: string, variant?: string | null, chaos: number }

// PoE 2 lists some uniques on a Runemastered or Runeforged copy of their base
// too (1.0). A unique known by name is the one on its own base: a runic row
// counts only when it is the only kind there is (Guy, 13 Dec: Constricting
// Command's hover showed a Runemastered Viper Cap's 5.3 ex, not its 24 ex).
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
  return withoutRunicBases(rows).reduce((a, b) => b.chaos < a.chaos ? b : a)
}

// One divine rate: live poe.ninja's, else the snapshot the window shows.
export function divineRate (live: number | null | undefined, snapshot?: number | null): number | null {
  return live ?? snapshot ?? null
}
