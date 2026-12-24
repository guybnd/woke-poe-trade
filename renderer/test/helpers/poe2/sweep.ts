// A sample of every PoE 2 item the data knows: the live lists' own
// (item-lists2.ts), plus uncut gems by level, gold piles and gear by base, at
// the rarities and item levels that matter.
import { facts2, itemSamples } from '@/web/woke/loot-filter/item-lists2'
import type { Lists2, Sample2 } from '@/web/woke/loot-filter/item-lists2'

const GOLD_PILES = [50, 200, 500, 1000, 3000, 6000]
// Gear samples: rarity and item level.
const GEAR_SAMPLES: Array<{ rarity: 'Normal' | 'Magic' | 'Rare', ilvl: number }> = [
  { rarity: 'Rare', ilvl: 82 },
  { rarity: 'Rare', ilvl: 72 },
  { rarity: 'Magic', ilvl: 82 },
  { rarity: 'Normal', ilvl: 82 }
]

export function sweepSamples (lists: Lists2): Sample2[] {
  const out: Sample2[] = [...itemSamples(lists)]
  for (const n of lists.uncut) {
    for (let lv = 1; lv <= 20; lv++) {
      out.push({ key: `uncut|${n}|${lv}`, label: `${n}, level ${lv}`, facts: facts2({ name: n, baseType: n, rarity: 'Normal', gemLevel: lv, itemLevel: lv, identified: true, corrupted: false }) })
    }
  }
  for (const g of GOLD_PILES) {
    out.push({ key: `gold|${g}`, label: `Gold, ${g}`, facts: facts2({ name: 'Gold', baseType: 'Gold', rarity: 'Normal', stackSize: g }) })
  }
  for (const [cls, bases] of [...lists.gear.entries()].sort((a, b) => a[0].localeCompare(b[0]))) {
    for (const base of bases) {
      for (const s of GEAR_SAMPLES) {
        out.push({
          key: `gear|${base}|${s.rarity}|${s.ilvl}`,
          label: base,
          facts: facts2({ name: base, baseType: base, itemClass: cls, rarity: s.rarity, itemLevel: s.ilvl, identified: false, corrupted: false, mirrored: false, unidentifiedItemTier: s.rarity === 'Normal' ? 0 : 1, quality: 0, socketCount: 0 })
        })
      }
    }
  }
  for (const n of lists.jewels) {
    out.push({ key: `gear|${n}|Rare|82`, label: n, facts: facts2({ name: n, baseType: n, itemClass: 'Jewels', rarity: 'Rare', itemLevel: 82, identified: false, corrupted: false }) })
  }
  return out
}
