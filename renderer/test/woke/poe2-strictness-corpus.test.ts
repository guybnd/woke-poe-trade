// PoE 2 strictness corpus (Guy 2026-12-02: "prepare the same checks for PoE 2
// and tune the default accordingly"): our own PoE 2 filter (own2.ts) beside
// NeverSink's PoE 2 filter (testing/fixtures/filters/neversink2-1.0, its newest
// release, all seven levels) on PoE 2 items at campaign and map area levels.
//
// testing/fixtures/drops/poe2-levels.json, one item a line: `k` the sweep's
// sample key (shadow/sweep.ts: every currency, rune, omen, fragment, unique
// base, waystone, uncut gem, gold pile, and a third of the gear bases at four
// rarities and item levels) or `fx:<file>` a real PoE 2 item from
// testing/fixtures/poe2, `a` the area level, `s` the strictest level ours
// shows it at (0 Soft .. 6 Uber plus, -1 never) and `ns` NeverSink's.
//
// Each item must stay where it's held (a change that moves items on purpose:
// WOKE_POE2_LEVELS_ACCEPT=1 rewrites `s`, read the diff), every item shows
// below its strictest level, and how far ours is from NeverSink over all
// items and levels may only go down. WOKE_POE2_LEVELS_GEN=1 rebuilds the file.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { matchItem2, itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import type { ItemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { ownFilter2Text } from '@/web/woke/loot-filter/poe2/shadow/own2'
import { sweepSamples } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import type { Sample2 } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { fixture } from '../helpers/game-data'

const FIX = path.join(__dirname, '../../../testing/fixtures')
const FILE = path.join(FIX, 'drops/poe2-levels.json')
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
// Campaign (Acts 2 and 4), then waystones T3, T11 and T16.
export const POE2_AREAS = [30, 60, 70, 78, 82] as const
// The most item-levels ours may be from NeverSink's (only ever goes down).
// Reset 2026-12-12 for his 1.0.0 file and 1.0's items (17,689): ours on master
// was 10,322 from it; base ranks reseeded from his 1.0 ranks, 9,995.
// 10,085 the same day on Guy's own ask ("all the new bases ... should be at least
// rank 3 until we sort out their real rank"): 75 new rare bases show longer than his.
// 10,143 on 2026-12-17, Guy's ask again: rings, belts and amulets are jewellery
// rank 1 (but Iron Ring and the regen amulets), so their rares show longer than his.
const GAP_BUDGET = 10143

const data = fs.readFileSync(path.join(__dirname, '../../public/data/poe2/en/items.ndjson'), 'utf8')
  .trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
export const lists2 = readLists2(data)

// poe.ninja's PoE 2 exchange replies price in divines: a divine is 1.
const prices = new Map<string, number>()
for (const f of ['Currency', 'Runes']) {
  const j = JSON.parse(fixture(`poe2-ninja/${f}.json`)) as { items: Array<{ id: string, name: string }>, lines: Array<{ id: string, primaryValue: number }> }
  for (const it of j.items) {
    const line = j.lines.find(l => l.id === it.id)
    if (line) prices.set(it.name, line.primaryValue)
  }
}
export const price2 = (n: string) => prices.get(n) ?? null

// A third of the gear bases, picked by a hash of the name, so new or
// reordered game data doesn't shift which ones (review find).
const third = (name: string) => [...name].reduce((h, ch) => (h * 31 + ch.charCodeAt(0)) >>> 0, 7) % 3 === 0
export function samples2 (): Map<string, Sample2> {
  const out = new Map<string, Sample2>()
  for (const s of sweepSamples(lists2)) {
    if (s.key.startsWith('gear|') && !third(s.key.split('|')[1])) continue
    out.set(s.key, s)
  }
  return out
}
// The real PoE 2 items under testing/fixtures/poe2.
export function realItems2 (): Map<string, ItemFacts2> {
  const out = new Map<string, ItemFacts2>()
  for (const f of fs.readdirSync(path.join(FIX, 'poe2')).filter(f => f.endsWith('.txt')).sort()) {
    const text = fs.readFileSync(path.join(FIX, 'poe2', f), 'utf8')
    // The copied text alone, as the filter reads a drop (no parser needed).
    out.set(`fx:${f}`, itemFacts2(text, null))
  }
  return out
}

export interface Level2 { k: string, a: number, s: number, ns: number }
export function corpus2 (): Array<{ k: string, a: number, facts: ItemFacts2 }> {
  const sm = samples2()
  const real = realItems2()
  const out: Array<{ k: string, a: number, facts: ItemFacts2 }> = []
  for (const a of POE2_AREAS) {
    for (const [k, s] of sm) {
      // An item drops at most at the area's item level: the 72 sample is the
      // 82 one below area 72 (the PoE 2 gaps thread: those can't drop).
      if (k.endsWith('|Rare|72') && a < 72) continue
      // Waystones drop in maps only; uncut gems up to the area's level.
      if (k.startsWith('item|Waystone') && a < 65) continue
      if (k.startsWith('uncut|') && (s.facts.gemLevel ?? 0) > a) continue
      const il = s.facts.itemLevel
      out.push({ k, a, facts: { ...s.facts, areaLevel: a, ...(il != null && il > a && !k.startsWith('uncut|') && !k.startsWith('item|Waystone') ? { itemLevel: a } : {}) } })
    }
    for (const [k, f] of real) out.push({ k, a, facts: { ...f, areaLevel: a, ...(f.itemLevel != null && f.itemLevel > a ? { itemLevel: a } : {}) } })
  }
  return out
}

export const ownDocs2 = (): FilterDoc[] => LEVELS.map((_, level) => parseFilter(ownFilter2Text({ level, lists: lists2, price: price2, divine: 1 })))
export const nsDocs2 = (): FilterDoc[] => LEVELS.map(l => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, `filters/neversink2-1.0/${l}.filter.gz`))).toString('utf8')))
// Shown or not at each level.
export const rows2 = (docs: FilterDoc[], facts: ItemFacts2[]) => facts.map(f => docs.map(d => matchItem2(d, f).visibility !== 'Hide'))
export const shownAt = (row: boolean[]) => row.lastIndexOf(true)

const write = (items: Level2[]) => fs.writeFileSync(FILE, '[\n' + items.map(i => JSON.stringify(i)).join(',\n') + '\n]\n')

describe('PoE 2 strictness corpus: our own filter beside NeverSink, every level', () => {
  it('every item at every level', () => {
    const all = corpus2()
    const own = rows2(ownDocs2(), all.map(x => x.facts))
    if (process.env.WOKE_POE2_LEVELS_GEN === '1') {
      const ns = rows2(nsDocs2(), all.map(x => x.facts))
      write(all.map((x, i) => ({ k: x.k, a: x.a, s: shownAt(own[i]), ns: shownAt(ns[i]) })))
      return
    }
    const held = JSON.parse(fs.readFileSync(FILE, 'utf8')) as Level2[]
    const byKey = new Map(all.map((x, i) => [`${x.k}@${x.a}`, i]))
    // Every held item still exists (new game data: GEN).
    expect(held.filter(h => !byKey.has(`${h.k}@${h.a}`)).map(h => h.k).slice(0, 20)).toEqual([])
    if (process.env.WOKE_POE2_LEVELS_ACCEPT === '1') {
      write(held.map(h => ({ ...h, s: shownAt(own[byKey.get(`${h.k}@${h.a}`)!]) })))
      return
    }
    expect(held.length).toBeGreaterThan(5000)
    const moved = held.flatMap(h => { const got = shownAt(own[byKey.get(`${h.k}@${h.a}`)!]); return got === h.s ? [] : [`${h.k} at area ${h.a}: now up to ${got}, held at ${h.s}`] })
    expect(moved.slice(0, 40)).toEqual([])
    const gaps = held.flatMap(h => { const r = own[byKey.get(`${h.k}@${h.a}`)!]; return r.slice(0, shownAt(r) + 1).includes(false) ? [`${h.k} at area ${h.a}`] : [] })
    expect(gaps.slice(0, 20)).toEqual([])
    const gap = held.reduce((n, h) => n + Math.abs(h.s - h.ns), 0)
    console.log(`PoE 2 own filter vs NeverSink: ${gap} item-levels apart over ${held.length} items`)
    expect(gap).toBeLessThanOrEqual(GAP_BUDGET)
  }, 300_000)
})
