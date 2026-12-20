import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { notableTags, scoreNotables, tagWeights } from '@/web/woke/megalo/score'
import { POE2_DEFENCE_LINE, POE2_MINION_LINE, POE2_TAGS, POE2_TAG_BY_ID } from '@/web/woke/megalo/poe2/tags'
import { ALLOCATES_REF, ALLOCATES_STAT, allocatesPick, poe2MegaloQuery, poe2NotablePool, poe2TradeUrl } from '@/web/woke/megalo/poe2/pool'
import type { TreeNodeLike } from '@/web/woke/megalo/poe2/pool'

const DATA = join(__dirname, '../../public/data/poe2')
const tree = JSON.parse(readFileSync(join(DATA, 'passive-tree.json'), 'utf8')) as { nodes: TreeNodeLike[] }
const allocates = readFileSync(join(DATA, 'en/stats.ndjson'), 'utf8').split('\n').filter(Boolean)
  .map(l => JSON.parse(l) as { ref: string, matchers: Array<{ value?: number }>, trade: { ids: Record<string, string[]> } })
  .find(s => s.ref === ALLOCATES_REF)!
// Until the trade site opens for 1.0, the app's trade lists (stats.ndjson, the trade2
// fixture) are 0.5's while the tree is 1.0's, and 1.0 gave some old option numbers to
// new notables (Armed Force's number was Splintering Force's). The app searches by
// number, which the 1.0 trade site reads as the 1.0 notable, so the search is right;
// only the names in the old lists disagree. The launch rebuild of the lists ends this.
const ARMED_FORCE = tree.nodes.find(n => n.name === 'Armed Force')
const TRADE_LISTS_BEHIND = ARMED_FORCE != null && !allocates.matchers.some(m => m.value === ARMED_FORCE.id && /Armed Force$/.test(String((m as { string?: string }).string)))
// Anoint-only notables (noExplicit) aren't Megalomaniac options.
const options = new Set(allocates.matchers.filter(m => !(m as { noExplicit?: true }).noExplicit).map(m => m.value).filter((v): v is number => typeof v === 'number'))
const TAG_SET = { list: POE2_TAGS, byId: POE2_TAG_BY_ID, minion: POE2_MINION_LINE, defence: POE2_DEFENCE_LINE, minionBuildAt: 2 }
const tagsOf = (...stats: string[]) => [...notableTags({ name: 'x', stats }, TAG_SET).keys()]

describe('PoE 2 Megalomaniac pool', () => {
  const got = poe2NotablePool(tree.nodes, options)

  it('searches "Allocates #" by its enchant trade id, as trade lists a Megalomaniac', () => {
    expect(allocates.trade.ids.enchant).toEqual([ALLOCATES_STAT])
    expect(allocatesPick(3492, 50, true)).toEqual({ statId: 'enchant.stat_2954116742', option: 3492, weight: 50, must: true })
  })
  it('lists the main tree notables the trade data knows, and counts the rest', () => {
    expect(got.pool.length).toBeGreaterThan(800)
    // 1.0's tree on launch day: the trade site's list lacks 202 of its notables.
    expect(got.unknown).toBeLessThan(TRADE_LISTS_BEHIND ? 250 : 210)
    expect(got.hash.get('Void')).toBe(3492)
    // Ascendancy notables and keystones are not in the pool.
    const asc = tree.nodes.find(n => n.kind === 'notable' && n.asc)!
    expect(got.hash.has(asc.name) && got.hash.get(asc.name) === asc.id).toBe(false)
    const keystone = tree.nodes.find(n => n.kind === 'keystone')!
    expect(got.hash.has(keystone.name)).toBe(false)
    expect(new Set(got.pool.map(n => n.name)).size).toBe(got.pool.length)
  })
  it('keeps both notables that share a name, the second with its first line', () => {
    const nodes = [
      { id: 1, kind: 'notable', name: 'Twin', stats: ['10% increased Fire Damage'] },
      { id: 2, kind: 'notable', name: 'Twin', stats: ['+1 maximum stacks'] }
    ]
    const p = poe2NotablePool(nodes, new Set([1, 2]))
    expect([...p.hash]).toEqual([['Twin', 1], ['Twin (+1 maximum stacks)', 2]])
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
  it('defence lines in PoE 2 words are no damage fit', () => {
    expect(tagsOf('50% reduced Magnitude of Ignite on you')).not.toContain('Fire')
    expect(tagsOf('Immune to Poison')).not.toContain('Poison')
    expect(tagsOf('+20% to Fire Resistance')).not.toContain('Fire')
    expect(tagsOf('30% reduced Critical Damage Bonus against you')).not.toContain('Crit')
    // Yours to deal: still lit.
    expect(tagsOf('Damage Penetrates 10% Fire Resistance')).toContain('Fire')
    expect(tagsOf('15% increased Fire Damage')).toContain('Fire')
  })
  it('the verb "fire" is not the Fire tag', () => {
    expect(tagsOf('25% chance for Spell Skills to fire 2 additional Projectiles')).not.toContain('Fire')
    expect(tagsOf('Gain 8% of Damage as Extra Fire Damage')).toContain('Fire')
  })
  it('slower is not a slow', () => {
    expect(tagsOf('20% slower start of Energy Shield Recharge')).not.toContain('Hinder & slow')
    expect(tagsOf('Debuffs you inflict have 10% increased Slow Magnitude')).toContain('Hinder & slow')
  })
  it('a picked Minions tag makes a minion build: minion lines count in full', () => {
    const pool = [
      { name: 'Theirs', stats: ['Minions deal 20% increased Fire Damage'] },
      { name: 'Yours', stats: ['20% increased Fire Damage'] }
    ]
    const w = tagWeights({ found: [], main: [] }, { add: ['Minions', 'Fire'], drop: [] }, TAG_SET)
    const rows = scoreNotables(pool, w, TAG_SET)
    expect(rows[0].name).toBe('Theirs')
    expect(rows.find(r => r.name === 'Yours')!.weak).toContain('Fire')
    // Companions are minions too: their Life isn't yours.
    expect(tagsOf('Companions have 20% increased maximum Life')).not.toContain('Life')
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
  it('searches Diamonds, one option filter per notable', () => {
    const q = poe2MegaloQuery([allocatesPick(1, 100), allocatesPick(2, 50)], { mode: 'count', need: 2, minWeight: 0, maxDiv: 3 })
    expect(q.name).toBe('Megalomaniac')
    expect(q.type).toBe('Diamond')
    const f = (option: number) => ({ id: ALLOCATES_STAT, value: { option } })
    expect(q.stats).toEqual([{ type: 'count', value: { min: 2 }, filters: [f(1), f(2)] }])
    expect(q.filters?.trade_filters.filters.price).toEqual({ max: 3, option: 'divine' })
  })
  it('weighted sum and must-haves keep the option', () => {
    const q = poe2MegaloQuery([allocatesPick(1, 100, true), allocatesPick(2, 50)], { mode: 'weight', need: 2, minWeight: 120, maxDiv: null })
    expect(q.stats).toEqual([
      { type: 'and', filters: [{ id: ALLOCATES_STAT, value: { option: 1 } }] },
      { type: 'weight', value: { min: 120 }, filters: [{ id: ALLOCATES_STAT, value: { option: 1, weight: 100 } }, { id: ALLOCATES_STAT, value: { option: 2, weight: 50 } }] }
    ])
  })
  it('links to trade2 with the poe2 realm', () => {
    const url = poe2TradeUrl('Forbidden Rites', { name: 'Megalomaniac' })
    expect(url.startsWith('https://www.pathofexile.com/trade2/search/poe2/Forbidden%20Rites?q=')).toBe(true)
    const q = JSON.parse(decodeURIComponent(url.split('?q=')[1]))
    expect(q.query.name).toBe('Megalomaniac')
    expect(q.sort).toEqual({ price: 'asc' })
  })
})
