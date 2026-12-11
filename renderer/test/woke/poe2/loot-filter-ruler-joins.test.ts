// The prices under the one ruler's joins (LootRuler, ruler-joins.ts) never sit
// on top of each other. Bug hunt 2026-12-12 LF-1: Alt+F on a Divine Orb in
// PoE 2 (NeverSink 2 1.0 Regular, the day-one prices) put ten Currency steps
// in the card's ~380 px ruler, and "2.6 ex / 5.5 ex / 11 ex" ran into each
// other. PoE 1's Currency card (40 px a step) keeps every price.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { readSections } from '@/web/woke/loot-filter/poe2/sections'
import { homeStep } from '@/web/woke/loot-filter/poe2/store'
import { priceLayout, priceText, stepPrice } from '@/web/woke/loot-filter/poe2/price-ruler'
import { droppedTitle, JOIN_GAP, joinEdge, thinJoins } from '@/web/woke/loot-filter/ruler-joins'
import type { JoinLike } from '@/web/woke/loot-filter/ruler-joins'
import { tilesOf } from '@/web/woke/loot-filter/price-scale'

const ROOT = path.join(__dirname, '../../../..')
const ns = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(ROOT, 'testing/fixtures/filters/neversink2-1.0/1-REGULAR.filter.gz'))).toString('utf8'))
const day1 = JSON.parse(fs.readFileSync(path.join(ROOT, 'renderer/public/data/poe2/day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number, number]> }
const DIV = day1.divineChaos
const inDiv = new Map<string, number>()
for (const [, name, , p] of day1.items) if (!inDiv.has(name)) inDiv.set(name, p)
const price = (n: string) => n === 'Chaos Orb' ? 1 : inDiv.has(n) ? inDiv.get(n)! * DIV : null
const EX = inDiv.get('Exalted Orb')! * DIV
const money = (c: number) => priceText(c, DIV, v => v / EX, 'ex')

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
  const sec = readSections(ns).find(s => s.type === 'currency')!
  const ordered = [...sec.steps].reverse()
  const layout = priceLayout(ordered.map(s => stepPrice(sec, s, price)))!
  const divStep = homeStep([sec], 'currency', 'Divine Orb')!
  const segs = ordered.map((s, i) => ({ key: i, name: s.name, a: layout.spans[i].a, b: layout.spans[i].b, cur: s === divStep }))
  const joins: JoinLike[] = layout.joins.map(j => ({ x: j.x, text: money(j.chaos) }))

  it('PoE 2 Divine Orb card: the raw joins collide, the shown ones don\'t', () => {
    expect(ordered.length).toBeGreaterThanOrEqual(10)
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
