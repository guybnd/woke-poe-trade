// Pick drop-games: PoE 1 and PoE 2 each keep their own drop counter tally.
// PoE 1's stays on the widget's own fields (no change for PoE 1 players);
// PoE 2's is `poe2 = { items, maps, lastMapInstance }`. Real items from each
// game: a 3.30 T16 map and a PoE 2 Mageblood.
import { describe, it, expect, beforeAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { addLine, changeMaps, countsFor, dropName, findLine, initDropCounter, minusOne, plusOne, resetCounts } from '@/web/woke/drop-counter/drop-counter'
import type { DropCounterWidget } from '@/web/woke/drop-counter/drop-counter'
import { countNewMap } from '@/web/woke/shared/map-runs'

let poe1Name = ''
let poe2Name = ''

beforeAll(async () => {
  await Data.init('en')
  poe1Name = dropName(parseItem(fixture('items/map-rare-t16-330.txt')))
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  poe2Name = dropName(parseItem(fixture('poe2/UniqueMageblood.txt')))
})

function widget (): DropCounterWidget {
  const w = { wmId: 1, wmType: 'woke-drop-counter', wmTitle: 'Drop counter', wmWants: 'show', wmFlags: [], anchor: { pos: 'cc', x: 50, y: 50 } } as unknown as DropCounterWidget
  initDropCounter(w)
  return w
}

describe('drop counter: one tally per game', () => {
  it('reads real item names from each game', () => {
    expect(poe1Name).toBe('Map (Tier 16)')
    expect(poe2Name).toBe('Mageblood')
  })

  it('PoE 1 is the widget itself and never makes a PoE 2 tally', () => {
    const w = widget()
    const c = countsFor(w, 'poe1')
    expect(c).toBe(w)
    plusOne(c, addLine(c, { type: '', name: poe1Name })!)
    changeMaps(c, 3)
    expect(w.items.map(l => l.name)).toEqual([poe1Name])
    expect(w.maps).toBe(3)
    expect(w.poe2).toBeUndefined()
  })

  it('PoE 2 counts in w.poe2 and leaves PoE 1 alone, and the other way round', () => {
    const w = widget()
    const p1 = countsFor(w, 'poe1')
    changeMaps(p1, 10)
    plusOne(p1, addLine(p1, { type: '', name: poe1Name })!)

    const p2 = countsFor(w, 'poe2')
    expect(p2).toBe(w.poe2)
    // First PoE 2 use starts from what the shared fields held (old shared tally).
    expect(p2.maps).toBe(10)
    resetCounts(p2)
    p2.items = []
    changeMaps(p2, 2)
    plusOne(p2, addLine(p2, { type: 'Unique', name: poe2Name })!)

    // PoE 1 untouched by PoE 2.
    expect(w.maps).toBe(10)
    expect(w.items.map(l => l.name)).toEqual([poe1Name])
    expect(findLine(w.items, poe2Name)).toBeUndefined()
    expect(w.items[0].drops).toEqual([10])

    // PoE 2 untouched by PoE 1.
    changeMaps(p1, 1)
    minusOne(w.items[0])
    expect(countsFor(w, 'poe2')).toBe(p2)
    expect(p2.maps).toBe(2)
    expect(p2.items.map(l => [l.name, l.drops])).toEqual([[poe2Name, [2]]])
  })

  it('the copy on first PoE 2 use is a copy: later PoE 1 drops stay PoE 1', () => {
    const w = widget()
    plusOne(w, addLine(w, { type: '', name: poe1Name })!)
    const p2 = countsFor(w, 'poe2')
    plusOne(w, w.items[0])
    expect(w.items[0].drops).toHaveLength(2)
    expect(p2.items[0].drops).toHaveLength(1)
  })

  it('each game remembers its own last map, so a map in one never blocks the other', () => {
    const w = widget()
    const p1 = countsFor(w, 'poe1')
    const p2 = countsFor(w, 'poe2')
    expect(countNewMap(p2, 'MapCrypt', '11')).toBe(true)
    expect(countNewMap(p2, 'MapCrypt', '11')).toBe(false)
    expect(p2.recentMaps).toEqual(['MapCrypt:11'])
    expect(w.recentMaps).toBeUndefined()
    expect(countNewMap(p1, 'MapStrand', '7')).toBe(true)
    expect(countNewMap(p2, 'MapCrypt', '11')).toBe(false)
    expect(w.recentMaps).toEqual(['MapStrand:7'])
  })

  it('a portal back into an earlier map is the same run (map A, map B, back to A)', () => {
    const p1 = countsFor(widget(), 'poe1')
    expect(countNewMap(p1, 'MapWorldsStrand', '1')).toBe(true)
    expect(countNewMap(p1, 'MapWorldsCemetery', '2')).toBe(true)
    expect(countNewMap(p1, 'MapWorldsStrand', '1')).toBe(false)
    // Only the last 16 are remembered.
    for (let i = 0; i < 16; i++) countNewMap(p1, 'MapWorldsDunes', String(100 + i))
    expect(countNewMap(p1, 'MapWorldsStrand', '1')).toBe(true)
  })

  it('a saved tally from before the list keeps its last map', () => {
    const p1 = countsFor({ ...widget(), lastMapInstance: 'MapWorldsStrand:1' }, 'poe1')
    expect(countNewMap(p1, 'MapWorldsStrand', '1')).toBe(false)
    expect(p1.lastMapInstance).toBeUndefined()
    expect(p1.recentMaps).toEqual(['MapWorldsStrand:1'])
  })

  it('PoE 2 gets a copy of the recent maps the first time', () => {
    const w = widget()
    countNewMap(w, 'MapWorldsStrand', '1')
    const p2 = countsFor(w, 'poe2')
    expect(p2.recentMaps).toEqual(['MapWorldsStrand:1'])
    expect(p2.recentMaps).not.toBe(w.recentMaps)
  })
})
