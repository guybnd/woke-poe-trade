// What a Divine Orb can do to this item: each number's place in its tier's
// range, and what the item's totals (DPS, defences, life, resistances) come to
// at the worst roll, the best, and typically, with the chance to beat what it
// has now. Rolls the item's own tiers through the simulator (both games).
import type { SimItem, Random } from './sim'
import { divinableOn, rerolled } from './sim'

export interface RollValue { now: number, lo: number, hi: number }
// unique: a unique's own mod, no side (the Rolls tab shows no P/S badge).
export interface RollRow { key: string, gen: string, tier?: number, unique?: boolean, text: string, values: RollValue[] }

const RANGE = /\((-?[\d.]+)-(-?[\d.]+)\)/g

/** Each divinable mod line with its numbers and their ranges. */
export function rollRows (item: SimItem): RollRow[] {
  const out: RollRow[] = []
  const rolls = divinableOn(item)
  item.mods.forEach((m, i) => {
    // A unique's own mods have no data entry: their copy shows the ranges.
    if (!rolls.includes(m)) return
    const data = m.mod?.text.split('\n') ?? []
    m.lines.forEach((own, j) => {
      // The copy's own range when it shows one ("177(170-179)%"), else the data's tier.
      const tpl = /\d\(-?[\d.]+--?[\d.]+\)/.test(own) ? own.replace(/-?[\d.]+(\(-?[\d.]+--?[\d.]+\))/g, '$1') : data[j] ?? own
      const ranges = [...tpl.matchAll(RANGE)].map(r => [Number(r[1]), Number(r[2])] as const)
      if (!ranges.length) return
      const line = m.lines[j] ?? ''
      // The line's own numbers, in order, matched to the template's ranges.
      const nums = [...line.replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, '').matchAll(/-?\d+(?:\.\d+)?/g)].map(x => Number(x[0]))
      const fixed = [...tpl.replace(RANGE, '§').matchAll(/§|-?\d+(?:\.\d+)?/g)].map(x => x[0])
      const values: RollValue[] = []
      let r = 0
      fixed.forEach((tok, k) => {
        if (tok !== '§') return
        const [a, b] = ranges[r++]
        values.push({ now: nums[k] ?? a, lo: Math.min(a, b), hi: Math.max(a, b) })
      })
      out.push({ key: `${i}|${j}`, gen: m.gen, tier: m.tier, ...(m.unique ? { unique: true } : {}), text: tpl, values })
    })
  })
  return out
}

/** Where a value sits in its range, 0 (worst) to 1 (best). */
export const rollPlace = (v: RollValue) => v.hi === v.lo ? 1 : (v.now - v.lo) / (v.hi - v.lo)

export interface StatOutcome { key: string, label: string, now: number, worst: number, typical: number, best: number, beat: number }

/** The item with every divinable number rolled by `rnd`. */
export function divined (item: SimItem, rnd: Random): SimItem {
  const rolls = divinableOn(item)
  return { ...item, mods: item.mods.map(m => rolls.includes(m) ? { ...m, lines: rerolled(m, rnd) } : m) }
}

/**
 * Each total `statsOf` reads, now and after a Divine: worst and best (every
 * number at its low or high end), the median of `n` presses, and the chance a
 * press beats the item as it is.
 */
export function divineOutcome (item: SimItem, statsOf: (i: SimItem) => Array<{ key: string, label: string, value: number }>, rnd: Random, n = 600): StatOutcome[] {
  const now = statsOf(item)
  if (!now.length) return []
  const lo = statsOf(divined(item, () => 0))
  const hi = statsOf(divined(item, () => 0.999999))
  const samples = now.map(() => [] as number[])
  for (let i = 0; i < n; i++) {
    const s = statsOf(divined(item, rnd))
    now.forEach((x, k) => samples[k].push(s.find(y => y.key === x.key)?.value ?? 0))
  }
  return now.map((x, k) => {
    const list = samples[k].sort((a, b) => a - b)
    const a = lo.find(y => y.key === x.key)?.value ?? x.value
    const b = hi.find(y => y.key === x.key)?.value ?? x.value
    return {
      key: x.key,
      label: x.label,
      now: x.value,
      worst: Math.min(a, b),
      best: Math.max(a, b),
      typical: list[Math.floor(list.length / 2)],
      beat: list.filter(v => v > x.value + 1e-9).length / list.length
    }
  })
}

const sumOf = (lines: string[], re: RegExp, times = 1) => lines.reduce((n, l) => { const m = re.exec(l); return m ? n + Number(m[1]) * times : n }, 0)

/** Life, mana and resistances from an item's lines: the totals that matter on any piece. */
export function lineTotals (lines: string[]): Array<{ key: string, label: string, value: number }> {
  const res = sumOf(lines, /^\+(\d+)% to (?:Fire|Cold|Lightning) Resistance$/) +
    sumOf(lines, /^\+(\d+)% to all Elemental Resistances$/, 3) +
    sumOf(lines, /^\+(\d+)% to Fire and (?:Cold|Lightning) Resistances$/, 2) +
    sumOf(lines, /^\+(\d+)% to Cold and Lightning Resistances$/, 2)
  const chaos = sumOf(lines, /^\+(\d+)% to Chaos Resistance$/)
  const out = [
    { key: 'life', label: 'Life', value: sumOf(lines, /^\+(\d+) to maximum Life$/) },
    { key: 'mana', label: 'Mana', value: sumOf(lines, /^\+(\d+) to maximum Mana$/) },
    { key: 'res', label: 'Elemental resistance', value: res },
    { key: 'chaos', label: 'Chaos resistance', value: chaos },
    { key: 'attr', label: 'Attributes', value: sumOf(lines, /^\+(\d+) to (?:Strength|Dexterity|Intelligence)$/) + sumOf(lines, /^\+(\d+) to all Attributes$/, 3) }
  ]
  return out.filter(x => x.value)
}
