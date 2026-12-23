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
import { baseFactNames, baseFacts } from './base-facts'
import { baseInfo } from './gear-bases'
import { isPoe2Loot } from './loot-game'
import { kindOf } from './loot-sections'
import { droppable } from './crafted2'
import type { CStep } from './currency-settings'
import type { CurrencyItem } from './loot-item'
import { WEIGHT_TYPE } from './weight-settings'
import { filterClasses } from './item-search'
import { seededRandom as rng } from '../shared/numbers'

// PoE 2: whether a name is one the game renamed and no longer has
// (poe2/filter-names.ts hands it over as it loads, so PoE 1 never loads it).
let renamedAway: (base: string) => boolean = () => false
export function setRenamedAway (check: (base: string) => boolean) { renamedAway = check }

// Drops wanted per step, Hidden first.
export const STEP_QUOTA: readonly number[] = [6, 6, 6, 5, 4, 3]

// Candidates tried at most, so a filter with no Tink rule can't stall it.
const MAX_TRIES = 900

// Rare weights' own steps (Hidden, Small, Normal, Big sound, Beam) on the
// Loot tab's: a Beam rare is the loudest gear gets, so Tink.
const WEIGHT_STEP: readonly CStep[] = [0, 1, 2, 4, 5]

// The step a woke rule puts a drop on, or null for any other rule.
export function knownStep (d: ShownDrop): CStep | null {
  if (d.visibility === 'Hide') return 0
  if (!d.type?.startsWith('woke->')) return null
  // Faint shows a hidden pile faintly: the Loot tab counts it as Off.
  if (d.tier === 'faint') return 0
  const m = /^s([0-5])$/.exec(d.tier ?? '')
  if (!m) return null
  const n = Number(m[1])
  return d.type === WEIGHT_TYPE ? WEIGHT_STEP[Math.min(4, n)] : n as CStep
}

// Which step a shown drop is on: a woke step rule says; any other rule is
// judged by how loud its look is.
export function stepOf (d: ShownDrop): CStep {
  const known = knownStep(d)
  if (known != null) return known
  const fs = d.look.fontSize ?? 32
  const score = (d.look.effect ? 2 : 0) + (d.look.sound ? 1 : 0) + (fs >= 40 ? 1 : 0) + (fs >= 45 ? 1 : 0)
  return Math.min(5, 1 + score) as CStep
}

// Loot tab rows that are one plain item: currency, fragments, cards and
// unique bases (no gem bands, map rows or extra conditions).
const PLAIN = new Set(['currency', 'fragments', 'cards', 'uniques'])
// Unique rows that need more than a plain unique drop (Foulborn, replica,
// special and 6-linked rows).
const ODD_UNIQUES = new Set(['uniqfoul', 'uniqspec', 'uniqrep', 'uniqlinks'])

function itemDrops (items: readonly CurrencyItem[], area: number, firstId: number, classes: Map<string, string>): Array<{ drop: Drop, worth: number }> {
  const out: Array<{ drop: Drop, worth: number }> = []
  for (const it of items) {
    const kind = kindOf(it.cat)
    if (!PLAIN.has(kind) || ODD_UNIQUES.has(it.cat) || !droppable(it) || it.conds?.length || it.bts?.length || it.type === 'gold') continue
    const unique = kind === 'uniques'
    const base = it.bt ?? it.name
    // An old name the game no longer drops: its new name is a row of its own.
    if (isPoe2Loot() && renamedAway(base)) continue
    // A unique row's class is a placeholder and a fragment row's can list
    // several: the class the filter gives the base, else the first named.
    const cls = classes.get(base) ?? (unique ? undefined : it.cls.split('|')[0])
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
            itemClass: cls,
            baseType: base,
            rarity: unique ? 'Unique' : 'Normal',
            itemLevel: area,
            dropLevel: baseFacts(base)?.[0],
            width: w || 1,
            height: h || 1,
            stackSize: unique ? undefined : n,
            identified: false,
            corrupted: false,
            // A fresh drop: none of the special states (unknown made `Foulborn False`
            // and the levelling hides' conditions miss in the preview).
            mirrored: false,
            fractured: false,
            synthesised: false,
            foulborn: false,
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

// PoE 2's gear, flasks and charms (PoE 1's drop table is PoE 1's items):
// every base the area drops (base-facts2.json), white, magic and rare
// (flasks and charms never roll rare), and waystones in maps.
const FLASKLIKE = new Set(['Life Flasks', 'Mana Flasks', 'Charms'])
export function gearDrops2 (area: number, firstId = 0): Drop[] {
  const out: Drop[] = []
  const push = (name: string, cls: string, rarity: 'Normal' | 'Magic' | 'Rare', extra: Partial<Drop['facts']> = {}) => {
    const f = baseFacts(name)
    out.push({
      id: firstId + out.length,
      label: name,
      facts: {
        name,
        itemClass: cls,
        baseType: name,
        rarity,
        itemLevel: area,
        dropLevel: f?.[0],
        width: f?.[1] ?? 1,
        height: f?.[2] ?? 1,
        identified: false,
        corrupted: false,
        mirrored: false,
        fractured: false,
        synthesised: false,
        foulborn: false,
        influences: [],
        explicitModNames: [],
        areaLevel: area,
        ...extra
      }
    })
  }
  for (const name of baseFactNames()) {
    const f = baseFacts(name)
    const cls = baseInfo(name).cls
    if (!f || !cls || f[0] > area) continue
    for (const r of FLASKLIKE.has(cls) ? ['Normal', 'Magic'] as const : ['Normal', 'Magic', 'Rare'] as const) push(name, cls, r)
  }
  // Waystones: the tiers an area drops (its own, one up, one down).
  if (area >= 65) {
    const t = Math.max(1, Math.min(16, area - 64))
    for (const tier of new Set([Math.max(1, t - 1), t, Math.min(16, t + 1)])) {
      for (const r of ['Normal', 'Magic', 'Rare'] as const) push(`Waystone (Tier ${tier})`, 'Waystones', r, { waystoneTier: tier, width: 1, height: 1 })
    }
  }
  return out
}

// PoE 2's Real pile: about how often each kind falls. Mostly white and magic
// gear, some rares and flasks, and the cheap stackables far more often than
// the dear ones (a Loot row's chance goes as 1 over its price).
export function realPile2 (area: number, seed: number, count: number, items: readonly CurrencyItem[]): Drop[] {
  const r = rng(seed * 7919 + area)
  const gear = gearDrops2(area)
  const stack = itemDrops(items, area, 0, new Map()).filter(c => !/^\d+x /.test(c.drop.label))
  const byRarity = (x: string) => gear.filter(d => d.facts.rarity === x)
  const pools = [
    { w: 40, pick: () => byRarity('Normal') },
    { w: 25, pick: () => byRarity('Magic') },
    { w: 7, pick: () => byRarity('Rare') }
  ].map(p => ({ w: p.w, list: p.pick() }))
  const stackW = stack.map(c => 1 / (c.worth + 0.05))
  const stackTotal = stackW.reduce((a, b) => a + b, 0)
  const out: Drop[] = []
  for (let i = 0; i < count; i++) {
    const roll = r() * 100
    let acc = 0
    let d: Drop | undefined
    for (const p of pools) {
      acc += p.w
      if (roll < acc && p.list.length) { d = p.list[Math.floor(r() * p.list.length)]; break }
    }
    if (!d && stack.length) {
      let x = r() * stackTotal
      d = stack[stack.length - 1].drop
      for (let k = 0; k < stack.length; k++) { x -= stackW[k]; if (x <= 0) { d = stack[k].drop; break } }
    }
    if (d) out.push({ ...d, id: i, facts: { ...d.facts } })
  }
  return out
}

// A few drops per step, the same ones for the same seed. Cheap and pricey
// candidates are tried in turn, so the pricey steps fill without trying all.
export function stepPile (doc: FilterDoc, area: number, seed: number, items: readonly CurrencyItem[], quota: readonly number[] = STEP_QUOTA): Drop[] {
  const r = rng(seed * 104729 + area)
  const cands = [
    ...(isPoe2Loot() ? gearDrops2(area) : everyDrop(area, true)).map(drop => ({ drop, worth: 0 })),
    ...itemDrops(items, area, 50000, filterClasses(doc))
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
