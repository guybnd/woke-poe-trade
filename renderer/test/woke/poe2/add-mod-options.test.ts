// "Add a mod" offers the stats the trade site searches by a choice, one line per
// choice ("Legacy of Ruby", which Sevira's Bloodvial puts on a belt), and
// counts the Bloodvial mods as usual on the gear they go on.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { ItemCategory } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import type { AddedGroupType, ItemFilters } from '@/web/price-check/filters/interfaces'
import { LEGACIES } from '@/web/price-check/filters/poe2/mageblood'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { addedModFrom, buildAddIndex, kindCounts, searchAddIndex, type AddEntry, type AddFilter } from '@/web/woke/price-insight/add-mod-search'
import { explicitPool, withForged, type ExplicitPoolsFile, type ForgedMods } from '@/web/woke/price-insight/explicit-pools'
import { pickAddedColumns } from '@/web/woke/price-insight/stat-columns'
/* eslint-enable import-x/first */

const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data', f), 'utf8'))
const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, exact: false }
const load = async (game: 'poe1' | 'poe2') => {
  Data.useGameData(game)
  await Data.init()
  useGameReader(game === 'poe2' ? POE2_READER : null)
}
afterAll(() => load('poe1'))

const LEGACY = LEGACIES.map(l => `Legacy of ${l.name}`)

describe('PoE 2', () => {
  let index: AddEntry[]
  let file: ExplicitPoolsFile
  let forged: ForgedMods
  let filters: ItemFilters
  beforeAll(async () => {
    await load('poe2')
    index = buildAddIndex(Data.STATS_ITERATOR(''))
    forged = read('poe2/forgemarks.json')
    file = withForged(read('poe2/explicit-pools.json'), forged, index)
    filters = createFilters(parseItem(fixture('poe2/RareRingResLife.txt')), OPTS)
  })
  const find = (query: string, category: ItemCategory, filter: AddFilter = 'all') =>
    searchAddIndex(index, query, filter, 12, [], undefined, explicitPool(file, category), undefined, category === ItemCategory.Amulet)
  const add = (ref: string, kind: 'explicit' | 'fractured' | 'enchant' = 'explicit') => addedModFrom(index.find(e => e.ref === ref)!, kind)
  const request = (mods: ItemFilters['addedMods'], type: AddedGroupType = 'and') => {
    filters.addedMods = mods
    filters.addedGroups = [{ id: 0, type, min: '', max: '' }]
    return toPoe2Request(createTradeRequest(filters, [])).query.stats
  }

  it('lists all 14 legacies on a belt as usual mods', () => {
    const hits = find('lega', ItemCategory.Belt)
    const legacies = hits.filter(h => h.entry.option)
    expect(legacies.map(h => h.entry.ref)).toEqual(LEGACY)
    expect(legacies.every(h => h.kind === 'explicit' && !h.unusual)).toBe(true)
    // What was there before stays, under "Not usually on this item".
    expect(hits.filter(h => h.unusual).map(h => h.entry.ref)).toContain('All Mage\'s Legacies have #% increased effect per duplicate Mage\'s Legacy you have')
    expect(find('legacy ruby', ItemCategory.Belt).map(h => h.entry.ref)).toEqual(['Legacy of Ruby'])
    expect(find('legacy', ItemCategory.Belt, 'fractured').filter(h => h.entry.option).map(h => h.entry.ref)).toEqual(LEGACY)
  })
  it('elsewhere they are unusual', () => {
    const hits = find('legacy of', ItemCategory.Ring).filter(h => h.entry.option)
    expect(hits.map(h => h.entry.ref)).toEqual(LEGACY)
    expect(hits.every(h => h.unusual)).toBe(true)
  })
  it('searches the legacy picked, at least one of it', () => {
    const mod = add('Legacy of Ruby')
    expect(mod.min).toBe(1)
    expect(request([mod])[0].filters).toContainEqual({ id: 'explicit.stat_264262054|9', value: { min: 1, max: undefined }, disabled: false })
    expect(request([add('Legacy of Topaz', 'fractured')])[0].filters).toContainEqual(expect.objectContaining({ id: 'fractured.stat_264262054|14' }))
    const not = request([{ ...mod, min: '' }], 'not').find(g => g.type === 'not')!
    expect(not.filters.map(f => f.id)).toContain('explicit.stat_264262054|9')
  })
  it('gets no column: a listing\'s other legacies would show in it', () => {
    filters.addedGroups = undefined
    filters.addedMods = [add('Legacy of Ruby')]
    expect(pickAddedColumns(filters)).toEqual([])
  })
  it('every other choice too, sent the way the site wants it', () => {
    expect(request([add('Allocates Void', 'enchant')])[0].filters).toContainEqual(expect.objectContaining({ id: 'enchant.stat_2954116742', value: expect.objectContaining({ option: 3492 }) }))
    const arc = add('# to Level of all Arc Skills')
    arc.min = 2
    expect(request([arc])[0].filters).toContainEqual(expect.objectContaining({ id: 'explicit.stat_448592698|98', value: { min: 2, max: undefined } }))
    expect(add('Random keystone: Oasis')).toMatchObject({ tradeId: ['explicit.stat_3831171903'], options: [19] })
    expect(find('upgrades radius', ItemCategory.Jewel).filter(h => h.entry.option).map(h => h.entry.ref)).toEqual(['Upgrades Radius to Medium', 'Upgrades Radius to Large', 'Upgrades Radius to Very Large'])
  })
  it('two passives of one name are one line that finds either', () => {
    const mod = add('Allocates Strike True')
    expect(mod.options).toEqual([19183, 45177])
    const either = request([mod]).find(g => g.type === 'count')!
    expect(either.value).toEqual({ min: 1 })
    expect(either.filters.map(f => f.value!.option)).toEqual([19183, 45177])
    // One "Devastation" is only ever an anointment.
    expect(add('Allocates Devastation').options).toEqual([48006])
    expect(add('Allocates Devastation', 'enchant').options).toEqual([1155, 48006])
  })
  it('sends no id the trade site has none of: it would fail the whole search', () => {
    const listed = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/poe2-trade2/stats.json'), 'utf8')
    const unknown = index.filter(e => e.option).flatMap(e => (Object.keys(e.ids) as Array<'explicit'>).flatMap(kind =>
      request([addedModFrom(e, kind)]).flatMap(g => g.filters.map(f => f.id)).filter(id => id.includes('|') && !listed.includes(`"${id}"`))))
    expect(unknown).toEqual([])
  })
  it('an anointment is usual on an amulet only', () => {
    expect(find('allocates void', ItemCategory.Amulet)[0]).toMatchObject({ kind: 'enchant', entry: { ref: 'Allocates Void' } })
    expect(find('allocates void', ItemCategory.Amulet)[0].unusual).toBeUndefined()
    expect(find('allocates', ItemCategory.Belt).every(h => h.unusual && h.kind !== 'enchant')).toBe(true)
    expect(find('allocates void', ItemCategory.Belt, 'enchant')[0].unusual).toBe(true)
  })
  it('a choice never comes before a plain stat that matches as well', () => {
    for (const q of ['level of all', 'radius', 'fire', 'passive']) {
      const hits = searchAddIndex(index, q, 'explicit', 40)
      const first = hits.findIndex(h => h.entry.option)
      expect(hits.slice(first === -1 ? hits.length : first).some(h => !h.entry.option && new RegExp(`\\b${q}`, 'i').test(h.entry.ref)), q).toBe(false)
    }
  })
  it('no two lines read the same', () => {
    const refs = index.map(e => e.ref)
    expect(refs.filter((r, i) => refs.indexOf(r) !== i)).toEqual([])
  })
  it('every Bloodvial mod is usual on every kind of gear it goes on', () => {
    const missing: string[] = []
    const plain = read('poe2/explicit-pools.json') as ExplicitPoolsFile
    for (const [kind, mods] of Object.entries(forged.blood)) {
      if (!file.kinds[kind]) { missing.push(`no kind ${kind}`); continue }
      for (const mod of mods) {
        const one = withForged({ ...plain, kinds: { [kind]: { ...plain.kinds[kind], ids: [] } } }, { blood: { [kind]: [mod] } }, index)
        if (one.kinds[kind].ids.length < mod.text.split('\n').length) missing.push(`${kind}: ${mod.text}`)
      }
    }
    expect(missing).toEqual([])
  })
})

describe('PoE 1', () => {
  beforeAll(() => load('poe1'))
  it('offers temple rooms on a Chronicle of Atzoatl, open ones, and nowhere else', () => {
    expect(kindCounts(buildAddIndex(Data.STATS_ITERATOR('')), 'locus of corruption').all).toBe(0)
    expect(kindCounts(buildAddIndex(Data.STATS_ITERATOR(''), 'map'), 'locus of corruption').all).toBe(0)
    const index = buildAddIndex(Data.STATS_ITERATOR(''), 'temple')
    const hits = searchAddIndex(index, 'locus of corruption', 'all')
    expect(hits.map(h => [h.entry.ref, h.kind])).toEqual([['Has Room: Locus of Corruption (Tier 3)', 'pseudo']])
    const filters = createFilters(parseItem(fixture('items/chronicle-atzoatl.txt')), OPTS)
    filters.addedMods = [addedModFrom(hits[0].entry, 'pseudo')]
    expect(createTradeRequest(filters, []).query.stats[0].filters).toContainEqual(
      { id: 'pseudo.pseudo_temple_corruption_room_3', value: { min: undefined, max: undefined, option: 1 }, disabled: false })
  })
})
