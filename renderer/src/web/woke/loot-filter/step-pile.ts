// The Preview's "Every step" pile (Guy's pick B, 2026-11-29): a few drops
// from each step, Hidden to Tink, instead of a pile weighted like real loot
// (which at T16 on a strict filter is almost all hidden scrolls). Drops come
// from the hand-made table (gear, maps, gems) and the Loot tab's own priced
// items, run through the filter, then picked by the step they land on.
import type { FilterDoc } from './parse'
import { everyDrop } from './drops'
import type { Drop } from './drops'
import { runDrops } from './shower'
import type { ShownDrop } from './shower'
import { BASE_FACTS } from './base-facts'
import { kindOf } from './currency-weights'
import type { CStep, CurrencyItem } from './currency-weights'
import { seededRandom as rng } from '../shared/numbers'

// Drops wanted per step, Hidden first.
export const STEP_QUOTA: readonly number[] = [6, 6, 6, 5, 4, 3]

// Candidates tried at most, so a filter with no Tink rule can't stall it.
const MAX_TRIES = 900

// Which step a shown drop is on: a woke step rule says (tier s1..s5);
// any other rule is judged by how loud its look is.
export function stepOf (d: ShownDrop): CStep {
  if (d.visibility === 'Hide') return 0
  const m = d.type?.startsWith('woke->') ? /^s([1-5])$/.exec(d.tier ?? '') : null
  if (m) return Number(m[1]) as CStep
  const fs = d.look.fontSize ?? 32
  const score = (d.look.effect ? 2 : 0) + (d.look.sound ? 1 : 0) + (fs >= 40 ? 1 : 0) + (fs >= 45 ? 1 : 0)
  return Math.min(5, 1 + score) as CStep
}

// Loot tab rows that are one plain item: currency, fragments, cards and
// unique bases (no gem bands, map rows or extra conditions).
const PLAIN = new Set(['currency', 'fragments', 'cards', 'uniques'])

function itemDrops (items: readonly CurrencyItem[], area: number, firstId: number): Array<{ drop: Drop, worth: number }> {
  const out: Array<{ drop: Drop, worth: number }> = []
  for (const it of items) {
    const kind = kindOf(it.cat)
    if (!PLAIN.has(kind) || it.conds?.length || it.bts?.length || it.type === 'gold') continue
    const unique = kind === 'uniques'
    const base = it.bt ?? it.name
    const [w, h] = it.size?.split('x').map(Number) ?? [1, 1]
    const full = Math.max(1, it.full || 1)
    const stacks = unique ? [1] : [...new Set([1, Math.min(full, 4), Math.min(full, 12), full])]
    for (const n of stacks) {
      out.push({
        worth: it.chaos * n,
        drop: {
          id: firstId + out.length,
          label: n > 1 ? `${n}x ${base}` : base,
          facts: {
            name: base,
            itemClass: it.cls,
            baseType: base,
            rarity: unique ? 'Unique' : 'Normal',
            itemLevel: area,
            dropLevel: BASE_FACTS[base]?.[0],
            width: w || 1,
            height: h || 1,
            stackSize: unique ? undefined : n,
            identified: false,
            corrupted: false,
            influences: [],
            explicitModNames: [],
            areaLevel: area
          }
        }
      })
    }
  }
  return out
}

// A few drops per step, the same ones for the same seed. Cheap and dear
// candidates are tried in turn, so the dear steps fill without trying all.
export function stepPile (doc: FilterDoc, area: number, seed: number, items: readonly CurrencyItem[], quota: readonly number[] = STEP_QUOTA): Drop[] {
  const r = rng(seed * 104729 + area)
  const cands = [
    ...everyDrop(area).map(drop => ({ drop, worth: 0 })),
    ...itemDrops(items, area, 50000)
  ]
  // Six groups by worth, each shuffled; one from each in turn.
  cands.sort((a, b) => a.worth - b.worth)
  const groups: Array<typeof cands> = Array.from({ length: 6 }, () => [])
  cands.forEach((c, i) => groups[Math.min(5, Math.floor(i / cands.length * 6))].push(c))
  for (const g of groups) {
    for (let i = g.length - 1; i > 0; i--) {
      const j = Math.floor(r() * (i + 1));
      [g[i], g[j]] = [g[j], g[i]]
    }
  }
  const left = [...quota]
  const picked: Array<{ drop: Drop, step: CStep }> = []
  const seen = new Set<string>()
  let tries = 0
  for (let k = 0; tries < MAX_TRIES && left.some(n => n > 0); k++) {
    const g = groups[k % 6]
    const c = g.pop()
    if (!c) { if (groups.every(x => !x.length)) break; continue }
    tries++
    // One of each label, so a step shows different items.
    if (seen.has(c.drop.label)) continue
    const step = stepOf(runDrops(doc, [c.drop])[0])
    if (left[step] <= 0) continue
    left[step]--
    seen.add(c.drop.label)
    picked.push({ drop: c.drop, step })
  }
  // Shuffled onto the ground, ids in order so labels animate in one by one.
  for (let i = picked.length - 1; i > 0; i--) {
    const j = Math.floor(r() * (i + 1));
    [picked[i], picked[j]] = [picked[j], picked[i]]
  }
  return picked.map((p, i) => ({ ...p.drop, id: i }))
}

// How many shown drops fall on each step.
export function stepCounts (list: readonly ShownDrop[]): number[] {
  const out = [0, 0, 0, 0, 0, 0]
  for (const d of list) out[stepOf(d)]++
  return out
}
