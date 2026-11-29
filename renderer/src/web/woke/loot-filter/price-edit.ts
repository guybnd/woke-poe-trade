// The Alt+F card's price box (CurrencyCard.vue): what leaving it does.
// It opens on the price rounded to 3 figures, so leaving it as it opened
// (blur or Enter) changes nothing: it never pins the rounded price over
// poe.ninja's. Typing poe.ninja's exact price is poe.ninja's again.

/** The box's opening text for a price. */
export const openText = (chaos: number) => String(Number(chaos.toPrecision(3)))

/** 'keep': nothing changes. null: back to poe.ninja's. A number: your price. */
export function priceAfterEdit (opened: string, typed: string | number, ninja: number | null | undefined): 'keep' | number | null {
  const text = String(typed).trim()
  const v = Number(text)
  if (text === opened || !(v > 0) || !Number.isFinite(v)) return 'keep'
  return ninja != null && v === ninja ? null : Math.min(v, 1e7)
}
