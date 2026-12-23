// Net worth: a unique with 5 or 6 links takes poe.ninja's row for that many,
// on real Covens prices (2026-12-01). Those rows name the base first
// ("Imperial Bow, 6L"), so they were never found: a 6-linked Wing of the
// Wyvern counted as an unlinked one, 35.9c for 522c.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import * as Data from '@/assets/data'
import { fixedPrices } from '../helpers/drop-corpus'

const rows = () => fixedPrices().items.filter(i => i.type.startsWith('Unique'))
  .map(i => ({ name: i.name, chaos: i.chaos, variant: i.variant || undefined, graph: Array.from({ length: 7 }, (_, d) => d < (i.gaps ?? 0) ? null : 0) }))
const PRICES = rows()
// PoE 2's uniques have no linked rows.
const RUNIC = [{ name: 'Quill Rain', chaos: 3, variant: undefined, graph: [0, 0, 0, 0, 0, 0, 0] }]
let table: Array<{ name: string, chaos: number, variant?: string, graph: Array<number | null> }> = PRICES
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(174),
    findPriceByQuery: (q: { ns: string, name: string, variant?: string }) => {
      const r = q.ns === 'UNIQUE' ? table.find(r => r.name === q.name && r.variant === q.variant) : undefined
      return r ? { ...r, url: 'https://poe.ninja/poe1/economy/covens/unique-weapons/x' } : null
    },
    findPricesByName: (ns: string, name: string) => ns === 'UNIQUE' ? table.filter(r => r.name === name && r.variant !== undefined) : []
  })
}))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/woke/shared/unid-art', () => ({ uniqueFromArt: () => null }))
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')

const price = (name: string, base: string, links?: number) =>
  ninjaPriceOf()({ name, typeLine: base, baseType: base, frame: 3, stack: 1, icon: '', ...(links == null ? {} : { links }) })?.chaos ?? null

afterEach(() => { Data.useGameData('poe1'); table = PRICES })

describe('Net worth: linked uniques', () => {
  it('PoE 1: 6 and 5 links take their own row, fewer the unlinked one', () => {
    expect([6, 5, 4, undefined].map(n => price('Carcass Jack', 'Varnished Coat', n))).toEqual([30.8, 5, 2, 2])
    expect([6, 4].map(n => price('Cloak of Defiance', 'Lacquered Garb', n))).toEqual([174, 25])
    expect([6, 1].map(n => price('Wing of the Wyvern', 'Imperial Bow', n))).toEqual([522, 35.9])
  })

  it('PoE 1: a linked row with no price on most days is not used', () => {
    // 6L at 1,740c and 5L at 128c, on none of the last 7 days.
    expect(price('Arborix', 'Assassin Bow', 6)).toBe(8.1)
    expect(price('Wing of the Wyvern', 'Imperial Bow', 5)).toBe(35.9)
  })

  it('PoE 1: 6 links with no steady row of their own count as 5, not as unlinked', () => {
    // Only a 5L row, and a 6L one with no price on most days.
    expect([6, 5, 4].map(n => price('The Gluttonous Tide', 'Citadel Bow', n))).toEqual([47, 47, 1])
    expect([6, 5].map(n => price('Foulborn The Iron Fortress', 'Crusader Plate', n))).toEqual([174, 174])
  })

  it('PoE 1: one poe.ninja only lists linked is priced by that, never when it has fewer links', () => {
    expect([6, undefined].map(n => price('Tabula Rasa', 'Simple Robe', n))).toEqual([5, 5])
    expect([6, 4].map(n => price('Shadowstitch', 'Sacrificial Garb', n))).toEqual([522, null])
  })

  it('PoE 1: with a row for each set of mods, the cheapest one, and never under the unlinked price', () => {
    expect(price("Foulborn Uul-Netol's Kiss", 'Vaal Axe', 6)).toBe(192)
    for (const r of PRICES) {
      const links = Number(/(?:^|, )([56])L$/.exec(r.variant ?? '')?.[1] ?? 0)
      const base = r.variant?.split(', ').at(-2)
      if (!links || !base) continue
      const plain = price(r.name, base, 1)
      if (plain != null) expect(price(r.name, base, links)!, `${r.name} ${links}L`).toBeGreaterThanOrEqual(plain)
    }
  })

  it('PoE 2: a unique keeps its own row', () => {
    Data.useGameData('poe2')
    table = RUNIC
    expect(price('Quill Rain', 'Crude Bow')).toBe(3)
  })
})
