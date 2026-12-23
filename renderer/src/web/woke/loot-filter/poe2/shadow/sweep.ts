// Shadow mode's sweep (Guy's pick A): one sample of every PoE 2 item the data
// knows, judged by NeverSink's filter and ours, so differences show up before
// the item ever drops. Gear goes by base, at the rarities and item levels
// that matter; the review groups gear rows by class.
import type { ItemFacts2 } from '../match'
import type { Lists2 } from './lists2'
import type { DiffKind, Verdict2 } from './judge'

export interface Sample2 {
  // Stable id for marks: the same item keeps its mark across sweeps.
  key: string
  // What the row says, and the item for its tooltip.
  label: string
  item: { name: string, type?: string }
  // The review's group heading (an item class).
  group: string
  // Name poe.ninja prices it by, when it has one.
  priceName?: string
  facts: ItemFacts2
}

// The facts a copy always has, for items the sweep makes up. A socket
// count (rune sockets) is what tells the matcher it's a PoE 2 item.
export const facts2 = (f: Omit<ItemFacts2, 'influences' | 'explicitModNames'>): ItemFacts2 => ({ influences: [], explicitModNames: [], socketCount: 0, ...f })

const stack = (name: string, itemClass: string | undefined, group: string): Sample2 => ({
  key: `item|${name}`,
  label: name,
  item: { name },
  group,
  priceName: name,
  facts: facts2({ name, baseType: name, itemClass, rarity: 'Normal', stackSize: 1, identified: true, corrupted: false })
})

export const GOLD_PILES = [50, 200, 500, 1000, 3000, 6000]
// Gear samples: rarity and item level.
const GEAR_SAMPLES: Array<{ rarity: 'Normal' | 'Magic' | 'Rare', ilvl: number }> = [
  { rarity: 'Rare', ilvl: 82 },
  { rarity: 'Rare', ilvl: 72 },
  { rarity: 'Magic', ilvl: 82 },
  { rarity: 'Normal', ilvl: 82 }
]

export function sweepSamples (lists: Lists2): Sample2[] {
  const out: Sample2[] = []
  for (const n of lists.currency) out.push(stack(n, 'Stackable Currency', 'Currency'))
  for (const n of lists.essences) out.push(stack(n, 'Stackable Currency', 'Essences'))
  for (const n of lists.catalysts) out.push(stack(n, 'Stackable Currency', 'Catalysts'))
  for (const n of lists.emotions) out.push(stack(n, 'Stackable Currency', 'Distilled emotions'))
  for (const n of lists.splinters) out.push(stack(n, 'Stackable Currency', 'Splinters'))
  for (const n of lists.omens) out.push(stack(n, 'Omen', 'Omens'))
  for (const n of lists.augments) out.push(stack(n, 'Augment', 'Runes and soul cores'))
  for (const n of lists.fragments) out.push(stack(n, undefined, 'Fragments'))
  for (const n of lists.vaultKeys) out.push(stack(n, 'Vault Keys', 'Vault keys'))
  for (const n of lists.wombgifts) out.push(stack(n, 'Wombgifts', 'Wombgifts'))
  for (const n of lists.lineage) {
    out.push({ key: `item|${n}`, label: n, item: { name: n }, group: 'Lineage gems', priceName: n, facts: facts2({ name: n, baseType: n, itemClass: 'Support Gems', rarity: 'Normal', gemLevel: 1, identified: true, corrupted: false }) })
  }
  for (const n of lists.relics) out.push({ ...stack(n, 'Relics', 'Relics'), facts: facts2({ name: n, baseType: n, itemClass: 'Relics', rarity: 'Magic', identified: true, corrupted: false }) })
  for (const base of [...lists.uniquesOn.keys()].sort()) {
    out.push({
      key: `unique|${base}`,
      label: base,
      // The row names the base (an unidentified unique shows only that).
      item: { name: base },
      group: 'Uniques',
      facts: facts2({ name: base, baseType: base, rarity: 'Unique', identified: false, corrupted: false, itemLevel: 82 })
    })
  }
  for (const t of lists.waystoneTiers) {
    const n = `Waystone (Tier ${t})`
    out.push({ key: `item|${n}`, label: n, item: { name: n }, group: 'Waystones', priceName: n, facts: facts2({ name: n, baseType: n, itemClass: 'Waystones', rarity: 'Normal', waystoneTier: t, itemLevel: 65 + t, identified: true, corrupted: false }) })
  }
  for (const n of lists.uncut) {
    for (let lv = 1; lv <= 20; lv++) {
      out.push({ key: `uncut|${n}|${lv}`, label: `${n}, level ${lv}`, item: { name: n }, group: 'Uncut gems', facts: facts2({ name: n, baseType: n, rarity: 'Normal', gemLevel: lv, itemLevel: lv, identified: true, corrupted: false }) })
    }
  }
  for (const g of GOLD_PILES) {
    out.push({ key: `gold|${g}`, label: `Gold, ${g}`, item: { name: 'Gold' }, group: 'Gold', facts: facts2({ name: 'Gold', baseType: 'Gold', rarity: 'Normal', stackSize: g }) })
  }
  for (const [cls, bases] of [...lists.gear.entries()].sort((a, b) => a[0].localeCompare(b[0]))) {
    for (const base of bases) {
      for (const s of GEAR_SAMPLES) {
        out.push({
          key: `gear|${base}|${s.rarity}|${s.ilvl}`,
          label: base,
          item: { name: base },
          group: cls,
          facts: facts2({ name: base, baseType: base, itemClass: cls, rarity: s.rarity, itemLevel: s.ilvl, identified: false, corrupted: false, quality: 0, socketCount: 0 })
        })
      }
    }
  }
  for (const n of lists.jewels) {
    out.push({ key: `gear|${n}|Rare|82`, label: n, item: { name: n }, group: 'Jewels', facts: facts2({ name: n, baseType: n, itemClass: 'Jewels', rarity: 'Rare', itemLevel: 82, identified: false, corrupted: false }) })
  }
  return out
}

// A sweep difference. Gear rows fold by class, rarity and item level: a whole
// class tends to differ the same way.
export interface SweepRow {
  key: string
  label: string
  item: { name: string, type?: string }
  group: string
  diff: DiffKind
  verdict: Verdict2
  // Bases in a folded gear row.
  count: number
  priceName?: string
}

export function foldSweep (judged: Array<{ sample: Sample2, verdict: Verdict2 }>): SweepRow[] {
  const rows = new Map<string, SweepRow>()
  for (const { sample: s, verdict: v } of judged) {
    if (!v.diff) continue
    if (s.key.startsWith('gear|')) {
      const f = s.facts
      const key = `fold|${s.group}|${f.rarity}|${f.itemLevel}|${v.diff}|${v.ns}|${v.own}`
      const row = rows.get(key)
      if (row) { row.count++; continue }
      rows.set(key, { key, label: `${f.rarity} ${s.group}, item level ${f.itemLevel}`, item: s.item, group: s.group, diff: v.diff, verdict: v, count: 1 })
      continue
    }
    rows.set(s.key, { key: s.key, label: s.label, item: s.item, group: s.group, diff: v.diff, verdict: v, count: 1, priceName: s.priceName })
  }
  return [...rows.values()]
}
