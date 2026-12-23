// The prices under the one ruler's joins (LootRuler, ruler-joins.ts) never sit
// on top of each other. Bug hunt 2026-12-12 LF-1: Alt+F on a Divine Orb in
// PoE 2 (NeverSink 2 1.0 Regular, the day-one prices) put ten Currency steps
// in the card's ~380 px ruler, and "2.6 ex / 5.5 ex / 11 ex" ran into each
// other. PoE 1's Currency card (40 px a step) keeps every price.
import { describe, expect, it } from 'vitest'
import { droppedTitle, JOIN_GAP, joinEdge, thinJoins } from '@/web/woke/loot-filter/ruler-joins'
import type { JoinLike } from '@/web/woke/loot-filter/ruler-joins'
import { tilesOf } from '@/web/woke/loot-filter/price-scale'

// About 11 px text, as the card's ruler writes prices.
const measure = (t: string) => t.length * 6.5
const W = 380

function boxes (joins: JoinLike[], shown: boolean[]) {
  return joins.map((j, i) => ({ j, i })).filter(({ i }) => shown[i]).map(({ j }) => {
    const w = measure(j.text)
    const px = j.x / 100 * W
    const e = joinEdge(j.x)
    const l = e === 'left' ? px - 2 : e === 'right' ? px - w + 2 : px - w / 2
    return { l, r: l + w, j }
  }).sort((a, b) => a.l - b.l)
}
const overlaps = (bs: ReturnType<typeof boxes>) => bs.slice(1).filter((b, k) => b.l < bs[k].r + JOIN_GAP).length

describe('ruler prices never overlap (LF-1)', () => {
  // Ten steps, best first, as that card drew them.
  const ordered = ['1310 ex', '262 ex', '66 ex', '26 ex', '11 ex', '5.5 ex', '2.6 ex', '1.1 ex', '0.4 ex']
  const at = [22, 38, 52, 61, 69, 74, 79, 86, 93]
  const joins: JoinLike[] = ordered.map((text, i) => ({ x: at[i], text }))
  const segs = [0, ...at].map((a, i) => ({ key: i, name: `step ${i}`, a, b: at[i] ?? 100, cur: i === 0 }))

  it('PoE 2 Divine Orb card: the raw joins collide, the shown ones don\'t', () => {
    // The bug as it was: every price shown, some on top of each other.
    expect(overlaps(boxes(joins, joins.map(() => true)))).toBeGreaterThan(0)
    const shown = thinJoins(joins, segs, W, measure)
    expect(overlaps(boxes(joins, shown))).toBe(0)
    // Most prices still show.
    expect(shown.filter(Boolean).length).toBeGreaterThanOrEqual(Math.ceil(joins.length / 2))
  })

  it('keeps the joins of the item\'s own step, and puts a left-out price in its stretch\'s hover', () => {
    const shown = thinJoins(joins, segs, W, measure)
    const cur = segs.find(s => s.cur)!
    joins.forEach((j, i) => {
      if (Math.abs(j.x - cur.a) < 0.01 || Math.abs(j.x - cur.b) < 0.01) expect(shown[i]).toBe(true)
    })
    const dropped = joins.filter((_, i) => !shown[i])
    expect(dropped.length).toBeGreaterThan(0)
    for (const j of dropped) {
      const titles = segs.map(s => droppedTitle(s, joins, shown) ?? '')
      expect(titles.some(t => t.includes(j.text))).toBe(true)
    }
  })

  it('PoE 1 Currency card (40 px a step): every price stays, no hover added', () => {
    const tl = tilesOf([0.2, 1, 3, 10, 60], { width: 420, lo: 0.025, hi: 240, minPx: (s, g) => !g && s >= 1 && s <= 4 ? 40 : 4 })
    const pj: JoinLike[] = tl.joins.map(j => ({ x: j.x, text: `${j.value}c` }))
    const shown = thinJoins(pj, [], 420, measure)
    expect(shown.every(Boolean)).toBe(true)
  })

  it('a current join is kept even when it collides', () => {
    const shown = thinJoins([{ x: 50, text: '10c' }, { x: 51, text: '11c', cur: true }], [], 300, measure)
    expect(shown).toEqual([false, true])
  })
})
