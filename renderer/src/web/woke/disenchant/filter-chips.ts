// Disenchant's filter chips (Guy's polish pick A, 2026-12-20): one row of
// chips with game art instead of a sentence of boxes. Each chip shows its
// number, or "any" when it limits nothing, and turns into a number box when
// clicked. These read what was typed the way the old boxes did.

export type ChipKind = 'floor' | 'limit'

// "floor": least dust and what 10k gold is worth, never below 0 (blank is 0).
// "limit": highest price and gold fee, where blank, 0 or junk is no limit.
export function chipValue (kind: ChipKind, typed: string | number): number | null {
  const text = typeof typed === 'number' ? String(typed) : typed.replace(/,/g, '').trim()
  const n = Number(text)
  if (kind === 'floor') return Number.isFinite(n) ? Math.max(0, n) : 0
  return text === '' || !Number.isFinite(n) || n <= 0 ? null : n
}

// A chip limits nothing: no limit set, or a floor of 0.
export function chipUnset (value: number | null | undefined): boolean {
  return value == null || value <= 0
}

// "48,200" on the chip; "any" when unset.
export function chipText (value: number | null | undefined): string {
  return chipUnset(value) ? 'any' : value!.toLocaleString('en-US', { maximumFractionDigits: 2 })
}
