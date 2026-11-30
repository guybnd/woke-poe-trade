import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { notableTags, scoreNotables, tagWeights } from '@/web/woke/megalo/score'
import { POE2_TAGS, POE2_TAG_BY_ID } from '@/web/woke/megalo/poe2/tags'
import { ALLOCATES_REF, ALLOCATES_STAT, allocatesId, poe2MegaloQuery, poe2NotablePool, poe2TradeUrl } from '@/web/woke/megalo/poe2/pool'
import type { TreeNodeLike } from '@/web/woke/megalo/poe2/pool'

const DATA = join(__dirname, '../../public/data/poe2')
const tree = JSON.parse(readFileSync(join(DATA, 'passive-tree.json'), 'utf8')) as { nodes: TreeNodeLike[] }
const allocates = readFileSync(join(DATA, 'en/stats.ndjson'), 'utf8').split('\n').filter(Boolean)
  .map(l => JSON.parse(l) as { ref: string, matchers: Array<{ value?: number }>, trade: { ids: Record<string, string[]> } })
  .find(s => s.ref === ALLOCATES_REF)!
const options = new Set(allocates.matchers.map(m => m.value).filter((v): v is number => typeof v === 'number'))
const TAG_SET = { list: POE2_TAGS, byId: POE2_TAG_BY_ID }

describe('PoE 2 Megalomaniac pool', () => {
  const got = poe2NotablePool(tree.nodes, options)

  it('searches "Allocates #" by its explicit trade id', () => {
    expect(allocates.trade.ids.explicit).toEqual([ALLOCATES_STAT])
    expect(allocatesId(3492)).toBe('explicit.stat_2954116742|3492')
  })
  it('lists the main tree notables the trade data knows, and counts the rest', () => {
    expect(got.pool.length).toBeGreaterThan(800)
    expect(got.unknown).toBeLessThan(200)
    expect(got.hash.get('Void')).toBe(3492)
    // Ascendancy notables and keystones are not in the pool.
    const asc = tree.nodes.find(n => n.kind === 'notable' && n.asc)!
    expect(got.hash.has(asc.name) && got.hash.get(asc.name) === asc.id).toBe(false)
    const keystone = tree.nodes.find(n => n.kind === 'keystone')!
    expect(got.hash.has(keystone.name)).toBe(false)
    expect(new Set(got.pool.map(n => n.name)).size).toBe(got.pool.length)
  })
  it('leaves out anoint-only notables even though trade lists them', () => {
    const anoint = tree.nodes.find(n => n.anointOnly && options.has(n.id))!
    expect(anoint).toBeTruthy()
    expect(got.hash.has(anoint.name)).toBe(false)
  })
  it('PoE 2 tags light almost every notable', () => {
    const none = got.pool.filter(n => notableTags(n, TAG_SET).size === 0)
    expect(none.length / got.pool.length).toBeLessThan(0.05)
  })
  it('every PoE 2 tag is unique and lights a notable', () => {
    expect(POE2_TAG_BY_ID.size).toBe(POE2_TAGS.length)
    const lit = new Set(got.pool.flatMap(n => [...notableTags(n, TAG_SET).keys()]))
    expect(POE2_TAGS.filter(t => !lit.has(t.id)).map(t => t.id)).toEqual([])
  })
  it('reads PoE 2 wording: crit is "Critical Hit"', () => {
    const tags = notableTags({ name: 'Heartbreaking', stats: ['25% increased Critical Damage Bonus'] }, TAG_SET)
    expect(tags.has('Crit')).toBe(true)
  })
  it('scores with the PoE 2 tags you pick', () => {
    const w = tagWeights({ found: [], main: [] }, { add: ['Fire', 'Spells', 'Not a tag'], drop: [] }, TAG_SET)
    expect([...w.keys()]).toEqual(['Fire', 'Spells'])
    const rows = scoreNotables(got.pool, w, TAG_SET)
    expect(rows[0].weight).toBe(100)
    expect(rows[0].matched).toContain('Fire')
  })
})

describe('PoE 2 Megalomaniac search', () => {
  it('searches Diamonds, one filter per notable', () => {
    const q = poe2MegaloQuery([{ statId: allocatesId(1), weight: 100 }, { statId: allocatesId(2), weight: 50 }], { mode: 'count', need: 2, minWeight: 0, maxDiv: 3 })
    expect(q.name).toBe('Megalomaniac')
    expect(q.type).toBe('Diamond')
    expect(q.stats).toEqual([{ type: 'count', value: { min: 2 }, filters: [{ id: 'explicit.stat_2954116742|1' }, { id: 'explicit.stat_2954116742|2' }] }])
    expect(q.filters?.trade_filters.filters.price).toEqual({ max: 3, option: 'divine' })
  })
  it('links to trade2 with the poe2 realm', () => {
    const url = poe2TradeUrl('Forbidden Rites', { name: 'Megalomaniac' })
    expect(url.startsWith('https://www.pathofexile.com/trade2/search/poe2/Forbidden%20Rites?q=')).toBe(true)
    const q = JSON.parse(decodeURIComponent(url.split('?q=')[1]))
    expect(q.query.name).toBe('Megalomaniac')
    expect(q.sort).toEqual({ price: 'asc' })
  })
})
