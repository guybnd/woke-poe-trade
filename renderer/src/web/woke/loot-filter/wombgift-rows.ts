// PoE 1's Wombgift rows on the Loot tab, one per item level poe.ninja prices,
// and the settings saved while each name was one row. Small on purpose: the
// saved settings (currency-settings.ts) read it.
import { WOMBGIFT_LEVELS } from '../shared/price-row'
import type { ItemEdit } from './currency-settings'

export const WOMBGIFTS = ['Mysterious Wombgift', 'Lavish Wombgift', 'Provisioning Wombgift', 'Ancient Wombgift']
// As the filter reads them: under 68, 68 to 74, 75 to 83, 84+.
export const WOMBGIFT_BAND_TEXT = WOMBGIFT_LEVELS.map((from, i) => {
  const next = WOMBGIFT_LEVELS[i + 1] as number | undefined
  return { level: String(from), text: !i ? `under ${next}` : next ? `${from} to ${next - 1}` : `${from}+` }
})
export const wombgiftRow = (name: string, text: string) => `${name}, item level ${text}`

// What you set on a Wombgift while it was one row goes to each of its levels
// (one set on a level since stays).
export function splitGiftEdits (items: Record<string, ItemEdit>): Record<string, ItemEdit> {
  const old = WOMBGIFTS.filter(n => items[n])
  if (!old.length) return items
  const out = Object.fromEntries(Object.entries(items).filter(([n]) => !old.includes(n)))
  for (const n of old) {
    for (const b of WOMBGIFT_BAND_TEXT) out[wombgiftRow(n, b.text)] ??= JSON.parse(JSON.stringify(items[n]))
  }
  return out
}
