// NeverSink's PoE 2 filter 1.0.0 (testing/fixtures/filters/neversink2-1.0),
// the file the app downloads from PoE 2's 1.0 launch, beside our own PoE 2
// filter (shadow mode). His file is ideas only: nothing here copies it. These
// pin what 1.0 brought: its new stackables, assassin coins, wombgifts and new
// gear bases must not be hidden by ours where his file shows them.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { matchItem2, itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { ownFilter2Text } from '@/web/woke/loot-filter/poe2/shadow/own2'
import { bandOf } from '@/web/woke/loot-filter/poe2/shadow/judge'
import { readSections } from '@/web/woke/loot-filter/poe2/sections'
import { placeOf2 } from '@/web/woke/loot-filter/poe2/card2'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const ns10 = LEVELS.map(l => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, `filters/neversink2-1.0/${l}.filter.gz`))).toString('utf8')))

const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8')
  .trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)
// No prices: a brand-new league's first hours, before poe.ninja has any.
const own = LEVELS.map((_, level) => parseFilter(ownFilter2Text({ level, lists, price: () => null, divine: 1 })))

const copy = (cls: string, rarity: string, name: string, extra: string[] = []) =>
  ({ ...itemFacts2([`Item Class: ${cls}`, `Rarity: ${rarity}`, name, '--------', ...extra, 'Item Level: 82'].join('\n'), null), areaLevel: 80 })
const band = (doc: FilterDoc, it: ReturnType<typeof copy>) => bandOf(matchItem2(doc, it))

describe('NeverSink 2 1.0.0 beside our own PoE 2 filter', () => {
  it('reads every level of his 1.0 file, with its new 1.0 rules', () => {
    for (const doc of ns10) {
      expect(doc.blocks.length).toBeGreaterThan(300)
      const types = new Set(doc.blocks.map(b => b.type))
      expect(types.has('specialcurrency->wombgifts')).toBe(true)
      expect(types.has('xenotiering')).toBe(true)
    }
  })

  const NEW_10: Array<[string, ReturnType<typeof copy>]> = [
    ["Prospero's Coin", copy('Coin', 'Normal', "Prospero's Coin")],
    ['Revelatory Wombgift', copy('Wombgifts', 'Normal', 'Revelatory Wombgift')],
    ...['Eternal Gold', 'Bloodvial of Eldra', 'Sovereign Iron', 'Crimson Iron']
      .map(n => [n, copy('Stackable Currency', 'Currency', n, ['Stack Size: 1/20', '--------'])] as [string, ReturnType<typeof copy>])
  ]

  it('never hides a new 1.0 stackable, coin or wombgift his file shows', () => {
    for (let l = 0; l < LEVELS.length; l++) {
      for (const [name, it] of NEW_10) {
        expect(items.some(i => i.name === name), name).toBe(true)
        if (band(ns10[l], it) !== 'hidden') expect(band(own[l], it), `${LEVELS[l]} ${name}`).not.toBe('hidden')
      }
    }
  })

  it('steps wombgifts by their price, as his 1.0 file tiers them', () => {
    expect(lists.wombgifts).toEqual(expect.arrayContaining(['Banded Wombgift', 'Revelatory Wombgift']))
    const gift = copy('Wombgifts', 'Normal', 'Revelatory Wombgift')
    // Unpriced: shown with a beam, as any brand-new item.
    expect(matchItem2(own[3], gift).final?.block.type).toBe('specialcurrency->wombgifts')
    // Priced: its price step; a cheap one hides at strict levels.
    const priced = (v: number) => parseFilter(ownFilter2Text({ level: 4, lists, price: n => /Wombgift/.test(n) ? v : null, divine: 1 }))
    expect(bandOf(matchItem2(priced(5), gift))).toBe('big')
    expect(bandOf(matchItem2(priced(0.0001), gift))).toBe('hidden')
  })

  it('shows a rare on a new 1.0 base wherever his file ranks it and shows it', () => {
    const rare = (cls: string, base: string) => copy(cls, 'Rare', `Doom Bane\n${base}`)
    const NEW_BASES: Array<[string, string]> = [
      ['One Hand Swords', 'Ancestral Sword'], ['Daggers', 'Crescent Dagger'], ['Traps', 'Mechanised Trap'],
      ['Two Hand Swords', 'Tyrant Blade'], ['Tower Shields', 'Blacksteel Tower Shield'], ['Targes', 'Grand Targe']
    ]
    for (let l = 0; l < LEVELS.length; l++) {
      for (const [cls, base] of NEW_BASES) {
        const it = rare(cls, base)
        if (band(ns10[l], it) !== 'hidden') expect(band(own[l], it), `${LEVELS[l]} ${base}`).not.toBe('hidden')
      }
    }
  })

  // Bug hunt 2026-12-12 LF-4: the Loot tab put them under Other as
  // "Specialcurrency wombgifts"; Alt+F read "Shown by Specialcurrency wombgifts › A".
  it('names wombgifts "Wombgifts" under currency on the Loot tab and Alt+F', () => {
    const secs = readSections(ns10[1])
    const sec = secs.find(s => s.type === 'specialcurrency->wombgifts')!
    expect(sec.cls).toBe('currency')
    expect(sec.name).toBe('Wombgifts')
    const m = matchItem2(ns10[1], copy('Wombgifts', 'Normal', 'Revelatory Wombgift'))
    expect(m.final?.block.type).toBe('specialcurrency->wombgifts')
    expect(placeOf2(m, secs)).toMatch(/^Wombgifts › /)
  })
})
