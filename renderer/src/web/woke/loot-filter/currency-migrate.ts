// Loot settings saved by an older version, moved once to how they count now.
// (Their shape is put right at startup: currency-settings.ts normalizeCurrency.)
import { LINE_MAX, LINE_MIN, defaultCurrency } from './currency-settings'
import type { CurrencySettings } from './currency-settings'
import { shownLevel, slotMult, strictMult } from './loot-strictness'

// Once, when the filter's level is known: settings saved while every step
// price moved with Strictness are moved so each step you set starts where it
// did at that level (for a one-slot item), and from then on only Small
// follows it. A line or steps left at the defaults take the new ladder.
export function slotFollows (c: CurrencySettings, strictness: string | null) {
  if (c.slotV === 1) return
  const level = shownLevel(c, strictness)
  const m = c.mult ?? strictMult(level)
  const k = m / slotMult(level)
  const r3 = (n: number) => Number(n.toPrecision(3))
  // Untouched defaults just take the new ladder; your own prices stay put.
  const d = defaultCurrency()
  if (c.line !== d.line) c.line = Math.min(LINE_MAX, Math.max(LINE_MIN, r3(c.line * k)))
  if (c.from.some((f, i) => f !== d.from[i])) c.from = c.from.map(f => r3(f * m)) as CurrencySettings['from']
  c.rulers = Object.fromEntries(Object.entries(c.rulers ?? {}).map(([cat, r]) => [cat, r.map((v, i) => r3(v * (i ? m : k)))]))
  c.slotV = 1
}
// PoE 2's prices saved in exalts (before 2026-12-19, currency-settings.ts
// divV): your own steps, line, section rulers and prices go back to the
// defaults, once (Guy's pick move C: fresh defaults kept in divines). Your
// other settings (sections off, looks, biases, steps you picked) stay.
export function divReset (c: CurrencySettings): void {
  if (c.divV === 2) return
  const d = defaultCurrency()
  c.line = d.line
  c.from = [...d.from] as CurrencySettings['from']
  c.rulers = { ...d.rulers }
  const items: CurrencySettings['items'] = {}
  for (const [name, e] of Object.entries(c.items)) {
    const rest = { ...e }
    delete rest.price
    if (Object.keys(rest).length) items[name] = rest
  }
  c.items = items
  c.slotV = 1
  c.divV = 2
}
