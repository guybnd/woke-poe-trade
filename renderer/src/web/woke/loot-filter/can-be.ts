// What a unique base can be (Guy 2026-11-28, layout A 2026-11-30): every
// unique on it with its chance, price and the step that price gets, and the
// average the filter prices it by between them, at its price. One list for
// the Alt+F card and the Loot tab's row panel.
import { DROP_WEIGHT } from './economy'
import type { DropUnique } from './economy'
import type { CStep } from './currency-settings'

export interface CanBe {
  key: string
  avg?: boolean
  name: string
  chaos: number
  step: CStep
  chance: string
  counted: boolean
  chase: boolean
  out: boolean
  noDrop?: boolean
  boss?: boolean
  bossIn?: boolean
}

// `avg`: what the filter prices the base by, after its bias. `mult`: the
// base's bias, so each unique's price reads the same way. `stepAt`: the step
// a worth gets.
export function canBeRows (list: readonly DropUnique[], avg: number, mult: number, stepAt: (chaos: number) => CStep): CanBe[] {
  if (!list.some(u => !u.noDrop)) return []
  const w = (t: number | null) => t == null ? 45 : DROP_WEIGHT[t] ?? 45
  const sum = list.filter(u => u.counted).reduce((a, u) => a + w(u.tier), 0)
  const rows: CanBe[] = list.map(u => {
    const p = sum && u.counted ? w(u.tier) / sum * 100 : 0
    return { key: u.name, name: u.name, chaos: u.chaos * mult, step: stepAt(u.chaos * mult), chance: p >= 10 ? `${Math.round(p)}%` : `${Number(p.toPrecision(1))}%`, counted: u.counted, chase: u.chase, out: u.out, noDrop: u.noDrop, boss: u.boss, bossIn: u.bossIn }
  })
  // The ones that can't drop at random go last (a boss unique you can tick in,
  // then the rest); the rest by price, the average among them.
  const drops = rows.filter(u => !u.noDrop).sort((a, b) => b.chaos - a.chaos)
  const rest = rows.filter(u => u.noDrop).sort((a, b) => Number(Boolean(b.boss)) - Number(Boolean(a.boss)) || b.chaos - a.chaos)
  // One unique in the average is its own price: no Average row to repeat it
  // (Guy 2026-12-16, the Briskwrap card).
  if (rows.filter(r => r.counted && !r.noDrop).length === 1) return [...drops, ...rest]
  const at = drops.findIndex(u => u.chaos < avg)
  drops.splice(at < 0 ? drops.length : at, 0, { key: '~avg', avg: true, name: '', chaos: avg, step: stepAt(avg), chance: '', counted: true, chase: false, out: false })
  return [...drops, ...rest]
}
