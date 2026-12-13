// Bug hunt 13 Dec: the price check's side lists (RelatedItems.vue chaosOf)
// priced a PoE 2 unique by its cheapest row, a Runemastered copy's included.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { uniqueChaos } from '@/web/price-check/related-items/unique-chaos'

// poe.ninja's rows for a unique by name, as findPricesByName gives them.
type Row = { variant?: string | null, chaos: number }
const args = (info: Data.BaseType, rows: Row[], poe2: boolean) => ({
  base: info.unique?.base,
  oneBase: (Data.ITEM_BY_REF('UNIQUE', info.refName)?.length ?? 1) <= 1,
  poe2,
  byBase: (base: string) => rows.find(r => r.variant === base) ?? null,
  rows
})

describe("PoE 2: a unique's side-list price is its own base's", () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en') }, 60_000)
  afterAll(() => { Data.useGameData('poe1') })

  it("Alpha's Howl, also on a Runemastered Plumed Cap", () => {
    const infos = Data.ITEM_BY_REF('UNIQUE', "Alpha's Howl")!
    expect(infos.map(i => i.unique?.base)).toEqual(['Plumed Cap', 'Runemastered Plumed Cap'])
    const plain = infos[0]
    const runic = infos[1]
    // Both rows listed: each base reads its own.
    const both: Row[] = [{ variant: 'Plumed Cap', chaos: 240 }, { variant: 'Runemastered Plumed Cap', chaos: 60 }]
    expect(uniqueChaos(args(plain, both, true))).toBe(240)
    expect(uniqueChaos(args(runic, both, true))).toBe(60)
    // The plain row filtered out (too few listings), only a runic and a
    // nameless row left: the runic copy's price is never the plain unique's.
    expect(uniqueChaos(args(plain, [{ variant: null, chaos: 200 }, { variant: 'Runemastered Plumed Cap', chaos: 60 }], true))).toBe(200)
    // Only a runic row at all: that's the price there is.
    expect(uniqueChaos(args(plain, [{ variant: 'Runemastered Plumed Cap', chaos: 60 }], true))).toBe(60)
    expect(uniqueChaos(args(plain, [], true))).toBeNull()
  })
})

describe('PoE 1: unchanged', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') }, 60_000)

  it("a unique on several bases takes its cheapest unlinked row; one on one base its own", () => {
    const emblem = Data.ITEM_BY_REF('UNIQUE', "Precursor's Emblem")!
    expect(emblem.length).toBeGreaterThan(1)
    const rows: Row[] = [{ variant: 'Topaz Ring', chaos: 30 }, { variant: 'Ruby Ring', chaos: 12 }, { variant: 'Sapphire Ring', chaos: 50 }]
    expect(uniqueChaos(args(emblem[0], rows, false))).toBe(12)
    const kaom = Data.ITEM_BY_REF('UNIQUE', "Kaom's Heart")![0]
    expect(uniqueChaos(args(kaom, [{ variant: 'Glorious Plate', chaos: 90 }, { variant: '6L', chaos: 40 }], false))).toBe(90)
    expect(uniqueChaos(args(kaom, [{ variant: '6L', chaos: 400 }, { variant: null, chaos: 80 }], false))).toBe(80)
  })
})
