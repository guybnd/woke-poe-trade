// Rings, belts and amulets are worth their mods, so nearly every one is a rank
// 1 crafting base in both games. Only the low ones sit at rank 2: Iron and
// Paua Ring (and PoE 2's Emerald and Lazuli), and the regen amulets (Coral and
// Paua in PoE 1, Crimson and Azure in PoE 2). Exotic bases keep their own
// lanes.
import { describe, expect, it } from 'vitest'
import table from '@/web/woke/loot-filter/base-ranks.json'
import table2 from '@/web/woke/loot-filter/poe2/shadow/base-ranks2.json'
import fresh2 from '@/web/woke/loot-filter/poe2/shadow/new-bases10.json'
import { ranks2 } from '@/web/woke/loot-filter/base-ranks'

const jewel = (b: string) => /( Ring|Belt|Sash|Stygian Vise| Amulet)$/.test(b)
const RANK2 = ['Iron Ring', 'Paua Ring', 'Emerald Ring', 'Lazuli Ring', 'Coral Amulet', 'Paua Amulet', 'Crimson Amulet', 'Azure Amulet']

describe('jewellery base ranks', () => {
  it('PoE 1: rings, belts and amulets are rank 1 but for Iron and Paua Ring and the regen amulets', () => {
    expect(table.r3.filter(jewel)).toEqual([])
    expect(table.r2.filter(jewel)).toEqual(['Coral Amulet', 'Iron Ring', 'Paua Amulet', 'Paua Ring'])
    for (const b of ['Leather Belt', 'Heavy Belt', 'Rustic Sash', 'Coral Ring', 'Gold Ring', 'Unset Ring', 'Jade Amulet', 'Gold Amulet']) expect(table.r1, b).toContain(b)
  })

  it('PoE 2: rings, belts and amulets are jewellery rank 1 but for Iron, Emerald and Lazuli Ring and the regen amulets', () => {
    expect([...table2.j3, ...table2.j4].filter(jewel)).toEqual([])
    expect(table2.j2.filter(jewel)).toEqual(['Azure Amulet', 'Crimson Amulet', 'Emerald Ring', 'Iron Ring', 'Lazuli Ring'])
    for (const b of ['Linen Belt', 'Heavy Belt', 'Gold Ring', 'Pearl Ring', 'Stellar Amulet', 'Jade Amulet']) expect(table2.j1, b).toContain(b)
    // Guy's Base ranks page, 2026-12-17: the five top belts are exotic x1.
    for (const b of ['Loaded Belt', 'Stalking Belt', 'Forking Belt', 'Invoking Belt', 'Sinew Belt']) expect(table2.x1, b).toContain(b)
    expect((table2.x2 as string[]).filter((b: string) => / Belt$/.test(b))).toEqual([])
    // Guy 2026-12-24: the Breach Ring is exotic, so it always shows.
    expect(table2.x2).toContain('Breach Ring')
    // None is a gear rank, and the filter's three ranks get the same split.
    expect([...table2.r1, ...table2.r2, ...table2.r3, ...table2.r4].filter(jewel)).toEqual([])
    const r = ranks2(table2, fresh2.bases)
    expect(r.r3.filter(jewel)).toEqual([])
    expect(r.r2.filter(jewel).sort()).toEqual(RANK2.filter(b => table2.j2.includes(b)).sort())
  })
})
