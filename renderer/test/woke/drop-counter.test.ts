import { describe, expect, it } from 'vitest'
import { addLine, changeMaps, countsFor, drySpell, findLine, lineDetail, minusOne, peekText, plusOne, removeLine, resetCounts, resetLine, restoreCounts, restoreLine, sinceText } from '@/web/woke/drop-counter/drop-counter'
import type { DropCounterWidget, DropLine } from '@/web/woke/drop-counter/drop-counter'

const state = (maps = 0, items: DropLine[] = []) => ({ maps, items })
const line = (drops: number[] = []): DropLine => ({ type: 'Currency', name: 'Divine Orb', drops })

describe('addLine', () => {
  it('adds a typed name with no category, trimmed', () => {
    const w = state()
    expect(addLine(w, { type: '', name: '  Foil unique ' })?.name).toBe('Foil unique')
    expect(w.items).toHaveLength(1)
  })

  it('returns the line already there, whatever the case', () => {
    const w = state()
    const first = addLine(w, { type: 'Currency', name: 'Divine Orb' })
    expect(addLine(w, { type: '', name: 'divine orb' })).toBe(first)
    expect(w.items).toHaveLength(1)
  })

  it('ignores a blank name', () => {
    const w = state()
    expect(addLine(w, { type: '', name: '   ' })).toBeNull()
    expect(w.items).toHaveLength(0)
  })

  it('finds a line by name', () => {
    const w = state(0, [line()])
    expect(findLine(w.items, 'DIVINE ORB')).toBe(w.items[0])
    expect(findLine(w.items, 'Mirror of Kalandra')).toBeUndefined()
  })
})

describe('counting', () => {
  it('a +1 remembers the map, and taking it off brings back the last drop', () => {
    const w = state(10)
    const l = line([4])
    plusOne(w, l)
    expect(l.drops).toEqual([4, 10])
    minusOne(l)
    expect(l.drops).toEqual([4])
  })

  it('taking one off at zero does nothing', () => {
    const l = line()
    minusOne(l)
    expect(l.drops).toEqual([])
  })

  it('the maps count stops at zero', () => {
    const w = state(0)
    changeMaps(w, -1)
    expect(w.maps).toBe(0)
  })
})

describe('lineDetail', () => {
  it('says how long it has been and the rate', () => {
    expect(lineDetail(line([100, 298]), 312)).toBe('14 maps ago · 1 in 156')
  })
  it('one map ago reads as one map', () => {
    expect(lineDetail(line([311]), 312)).toBe('1 map ago · 1 in 312')
  })
  it('in the current map', () => {
    expect(lineDetail(line([312]), 312)).toBe('This map · 1 in 312')
  })
  it('none yet, with and without maps', () => {
    expect(lineDetail(line(), 312)).toBe('None in 312 maps')
    expect(lineDetail(line(), 0)).toBe('None yet')
  })
  it('more drops than maps stays 1 in 1', () => {
    expect(lineDetail(line([3, 3, 3, 3, 3]), 3)).toBe('This map · 1 in 1')
  })
  it('no maps counted: no rate', () => {
    expect(lineDetail(line([0]), 0)).toBe('This map')
  })
  it('maps corrected below the last drop never goes negative', () => {
    expect(lineDetail(line([50]), 40)).toBe('This map · 1 in 40')
  })
})

describe('peekText', () => {
  it('the first one is only the count', () => {
    expect(peekText(line([312]), 312)).toBe('Divine Orb 1')
  })
  it('later ones say the gap', () => {
    expect(peekText(line([298, 312]), 312)).toBe('Divine Orb 2 · 14 maps since the last')
  })
  it('maps corrected below the last drop show no gap', () => {
    expect(peekText(line([5, 3]), 3)).toBe('Divine Orb 2')
  })
  it('two in one map have no gap to show', () => {
    expect(peekText(line([312, 312]), 312)).toBe('Divine Orb 2')
  })
})

describe('resetCounts', () => {
  it('zeroes everything and keeps the list', () => {
    const w = state(12, [line([1, 2])])
    resetCounts(w)
    expect(w.maps).toBe(0)
    expect(w.items.map(l => l.drops)).toEqual([[]])
  })

  it('undo works on the config of that moment, as saving swaps it for a copy', () => {
    const w = state(12, [line([1, 2]), { type: '', name: 'Foil unique', drops: [5] }])
    const backup = resetCounts(w)
    const copy = JSON.parse(JSON.stringify(w)) as typeof w
    copy.items = [copy.items[0]]
    restoreCounts(copy, backup)
    expect(copy.maps).toBe(12)
    expect(copy.items).toEqual([line([1, 2])])
  })
})

describe('removeLine', () => {
  it('undo puts back only that line, keeping what changed since', () => {
    const w = state(5, [line([1]), { type: '', name: 'Foil unique', drops: [] }])
    const removed = removeLine(w, 'Divine Orb')!
    expect(w.items.map(l => l.name)).toEqual(['Foil unique'])
    const copy = JSON.parse(JSON.stringify(w)) as typeof w
    plusOne(copy, copy.items[0])
    restoreLine(copy, removed)
    expect(copy.items).toEqual([line([1]), { type: '', name: 'Foil unique', drops: [5] }])
  })

  it('undo does not double a line added back by hand', () => {
    const w = state(5, [line([1])])
    const removed = removeLine(w, 'Divine Orb')!
    addLine(w, { type: 'Currency', name: 'Divine Orb' })
    restoreLine(w, removed)
    expect(w.items).toHaveLength(1)
  })

  it('an unknown name removes nothing', () => {
    expect(removeLine(state(0, [line()]), 'Mirror of Kalandra')).toBeNull()
  })
})

describe('drySpell (row: rate first, then the dry-spell bar)', () => {
  const line = (drops: number[]): DropLine => ({ type: 'Currency', name: 'Divine Orb', drops })
  it('past the usual gap: amber, the bar full and the tick before its end', () => {
    // 4 in 40 maps: 1 in 10; the last 14 maps ago.
    const d = drySpell(line([5, 12, 20, 26]), 40)
    expect(d).toMatchObject({ rate: 10, since: 14, over: true })
    expect(d.fill).toBe(1)
    expect(d.tick).toBeCloseTo(10 / 14)
  })
  it('within the usual gap: the tick at the end, the bar part full', () => {
    // 11 in 33 maps: 1 in 3; the last 2 maps ago.
    const d = drySpell(line([3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 31]), 33)
    expect(d).toMatchObject({ rate: 3, since: 2, over: false, tick: 1 })
    expect(d.fill).toBeCloseTo(2 / 3)
  })
  it('in this map: an empty bar', () => {
    expect(drySpell(line([10]), 10)).toMatchObject({ rate: 10, since: 0, fill: 0, over: false })
  })
  it('none yet: no rate and no since', () => {
    expect(drySpell(line([]), 12)).toMatchObject({ rate: null, since: null })
  })
  it('no maps counted: no rate, the since stays', () => {
    expect(drySpell(line([0]), 0)).toMatchObject({ rate: null, since: 0 })
  })
  it('maps corrected below the last drop never goes negative', () => {
    expect(drySpell(line([9]), 5)).toMatchObject({ since: 0, over: false })
  })
  it('PoE 2 counts its waystone maps on its own tally the same way', () => {
    const w = { items: [], maps: 0, autoCountMaps: true, layout: 'list', hotkey: null, poe2: { items: [line([2, 4])], maps: 9 } } as unknown as DropCounterWidget
    const d = drySpell(countsFor(w, 'poe2').items[0], countsFor(w, 'poe2').maps)
    expect(d).toMatchObject({ rate: 5, since: 5, over: true })
  })
  it('sinceText', () => {
    expect(sinceText(0)).toBe('This map')
    expect(sinceText(1)).toBe('1 map')
    expect(sinceText(14)).toBe('14 maps')
  })
})

describe('resetLine (the row menu\'s Reset this one)', () => {
  it('zeroes one line and hands back its drops for undo', () => {
    const l: DropLine = { type: '', name: 'Foil unique', drops: [1, 4] }
    expect(resetLine(l)).toEqual([1, 4])
    expect(l.drops).toEqual([])
  })
})
