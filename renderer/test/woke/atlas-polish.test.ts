// Atlas strategies' polish picks (PoE 1 only: 3.30 Threads and the atlas
// tree): Thread art and counts on the list (atllist A), Thread hovers and the
// cost per map (atlthreads A), notable marks on the points slider (atlstep B).
import { describe, it, expect } from 'vitest'
import { planMarks } from '@/web/woke/atlas/plan-marks'
import { threadArt, threadCounts, threadTip, typesWithoutArt } from '@/web/woke/atlas/thread-art'
import { mapCostOf, priceLines, priceThreads, parseCostLines, strategyMapCost } from '@/web/woke/atlas/loadout'
import type { PriceItem } from '@/web/woke/market/types'

const item = (name: string, chaos: number, type = 'Currency'): PriceItem => ({ name, chaos, type } as unknown as PriceItem)
const ITEMS = [item('Breach Thread', 24, 'Fragment'), item('Ritual Thread', 29, 'Fragment'), item('Vaal Orb', 1), item('Orb of Alchemy', 0.3)]

describe('notable marks on the points slider (atlstep B)', () => {
  const nodes = new Map<number, { kind: string, name: string }>([
    [1, { kind: 'small', name: '' }],
    [2, { kind: 'notable', name: 'Hand of Chayula' }],
    [3, { kind: 'small', name: '' }],
    [4, { kind: 'key', name: 'Breach Lords' }],
    [5, { kind: 'mastery', name: 'Breach' }]
  ])
  it('marks each notable and keystone at its point in the plan', () => {
    const marks = planMarks([1, 2, 3, 4, 5], id => nodes.get(id))
    expect(marks).toEqual([
      { at: 2, frac: 0.4, key: false, name: 'Hand of Chayula' },
      { at: 4, frac: 0.8, key: true, name: 'Breach Lords' }
    ])
  })
  it('puts the last point at the slider end, and an empty plan has none', () => {
    expect(planMarks([1, 4], id => nodes.get(id)).map(m => m.frac)).toEqual([1])
    expect(planMarks([], id => nodes.get(id))).toEqual([])
    // A passive the tree no longer has is skipped.
    expect(planMarks([99, 2], id => nodes.get(id))).toEqual([{ at: 2, frac: 1, key: false, name: 'Hand of Chayula' }])
  })
})

describe('Thread art and the list row (atlthreads A, atllist A)', () => {
  it('every Thread type has its art and colour edge', () => {
    expect(typesWithoutArt()).toEqual([])
    expect(threadArt('Breach')).toMatchObject({ mechanic: 'breach' })
    expect(threadArt('Not a type').fa).toBe('fas fa-circle')
  })
  it('counts each type once, in the strategy order', () => {
    expect(threadCounts([{ type: 'Breach', count: 4 }, { type: 'Ritual', count: 2 }])).toEqual([{ type: 'Breach', count: 4 }, { type: 'Ritual', count: 2 }])
    expect(threadCounts([{ type: 'Legion', count: 0 }])).toEqual([])
  })
  it('a Thread hover names the Thread with its count and the sum', () => {
    const fmt = (c: number) => `${c} c`
    const [breach] = priceThreads([{ type: 'Breach', count: 4 }], ITEMS)
    expect(threadTip(breach, fmt)).toEqual({ name: 'Breach Thread', count: 4, note: '4 × 24 c = 96 c' })
    expect(threadTip({ type: 'Legion', count: 3, item: null }, fmt)).toEqual({ name: 'Legion Thread', count: 3, note: '3 per map · no poe.ninja price yet' })
  })
})

describe('cost per map', () => {
  it('adds the priced Threads and currency lines', () => {
    const lines = priceLines(parseCostLines('1x Vaal Orb\n1x Orb of Alchemy\n1x Nothing Known'), ITEMS)
    const threads = priceThreads([{ type: 'Breach', count: 4 }, { type: 'Ritual', count: 2 }], ITEMS)
    expect(mapCostOf(lines, threads)).toBeCloseTo(1 + 0.3 + 96 + 58)
  })
  it('is none when nothing is priced or prices are not in', () => {
    expect(mapCostOf([], [])).toBeNull()
    expect(strategyMapCost({ scarabs: '', threads: [{ type: 'Legion', count: 3 }] }, ITEMS)).toBeNull()
    expect(strategyMapCost({ scarabs: '1x Vaal Orb', threads: [] }, null)).toBeNull()
    expect(strategyMapCost({ scarabs: '2x Vaal Orb', threads: [{ type: 'Breach', count: 4 }] }, ITEMS)).toBe(98)
  })
})
