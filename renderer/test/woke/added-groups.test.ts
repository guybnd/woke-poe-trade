// Added mods in the trade site's stat groups (filters/added-groups.ts): And, Not,
// If, Count and the weighted sums. Real items: a PoE 1 rare ring.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { STATS_ITERATOR } from '@/assets/data'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { addedModFrom, buildAddIndex, AddEntry } from '@/web/woke/price-insight/add-mod-search'
import { addGroup, addedGroupsOf, addedShown, groupRange, removeGroup, usesWeighted } from '@/web/price-check/filters/added-groups'
import type { AddedMod, ItemFilters } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

let index: AddEntry[]
beforeAll(async () => {
  await loadGameData()
  index = buildAddIndex(STATS_ITERATOR(''))
})

function pseudo (text: string, min?: number): AddedMod {
  const entry = index.find(e => e.ref === text)!
  const mod = addedModFrom(entry, 'pseudo')
  if (min != null) mod.min = min
  return mod
}

function ring (): ItemFilters {
  return createFilters(parseItem(fixture('items/rare-ring.txt')), OPTS)
}

const STR = 'pseudo.pseudo_total_strength'
const DEX = 'pseudo.pseudo_total_dexterity'
const INT = 'pseudo.pseudo_total_intelligence'

describe('Added mod groups', () => {
  it('filters from before groups search as one And group, as they always did', () => {
    const filters = ring()
    filters.addedMods = [pseudo('+# total to Strength', 30)]
    expect(addedGroupsOf(filters)).toEqual([{ id: 0, type: 'and', min: '', max: '' }])
    const req = createTradeRequest(filters, [])
    expect(req.query.stats[0].type).toBe('and')
    expect(req.query.stats[0].filters).toContainEqual({ id: STR, value: { min: 30, max: undefined, option: undefined }, disabled: false })
    expect(req.query.stats.length).toBe(1)
  })

  it('a Count group searches at least N of its mods, 1 when no number is typed', () => {
    const filters = ring()
    const str = pseudo('+# total to Strength', 30)
    filters.addedMods = [str]
    const g = addGroup(filters, 'count')
    const dex = pseudo('+# total to Dexterity', 30); dex.group = g.id
    const int = pseudo('+# total to Intelligence', 30); int.group = g.id
    filters.addedMods.push(dex, int)

    let req = createTradeRequest(filters, [])
    expect(req.query.stats[0].filters).toContainEqual(expect.objectContaining({ id: STR }))
    expect(req.query.stats[0].filters).not.toContainEqual(expect.objectContaining({ id: DEX }))
    let count = req.query.stats.find(s => s.type === 'count')!
    expect(count.value).toEqual({ min: 1 })
    expect(count.filters.map(f => f.id)).toEqual([DEX, INT])
    expect(count.disabled).toBe(false)

    g.min = 2; g.max = 2
    req = createTradeRequest(filters, [])
    count = req.query.stats.find(s => s.type === 'count')!
    expect(count.value).toEqual({ min: 2, max: 2 })

    // Every mod unticked: the group goes along switched off.
    dex.disabled = true; int.disabled = true
    count = createTradeRequest(filters, []).query.stats.find(s => s.type === 'count')!
    expect(count.disabled).toBe(true)
  })

  it('a Not group joins the not group', () => {
    const filters = ring()
    const g = addGroup(filters, 'not')
    const mana = pseudo('+# total maximum Mana'); mana.group = g.id
    filters.addedMods = [mana]
    const not = createTradeRequest(filters, []).query.stats.find(s => s.type === 'not')!
    expect(not.filters).toContainEqual(expect.objectContaining({ id: 'pseudo.pseudo_total_mana', disabled: false }))
  })

  it('the first group can be any type too', () => {
    const filters = ring()
    filters.addedMods = [pseudo('+# total to Strength', 30)]
    addedGroupsOf(filters)
    filters.addedGroups = [{ id: 0, type: 'if', min: '', max: '' }]
    const req = createTradeRequest(filters, [])
    const ifGroup = req.query.stats.find(s => s.type === 'if')!
    expect(ifGroup.filters).toEqual([{ id: STR, value: { min: 30, max: undefined, option: undefined }, disabled: false }])
    expect(ifGroup.value).toBeUndefined()
    expect(req.query.stats[0].filters).not.toContainEqual(expect.objectContaining({ id: STR }))
  })

  it('weighted sums carry each weight (1 when blank) and the group total', () => {
    for (const type of ['weight', 'weight2'] as const) {
      const filters = ring()
      const g = addGroup(filters, type)
      g.min = 80
      const str = pseudo('+# total to Strength'); str.group = g.id; str.weight = 2
      const dex = pseudo('+# total to Dexterity'); dex.group = g.id
      filters.addedMods = [str, dex]
      const w = createTradeRequest(filters, []).query.stats.find(s => s.type === type)!
      expect(w.value).toEqual({ min: 80 })
      expect(w.filters).toEqual([
        { id: STR, value: { min: undefined, max: undefined, option: undefined, weight: 2 }, disabled: false },
        { id: DEX, value: { min: undefined, max: undefined, option: undefined, weight: 1 }, disabled: false }
      ])
      expect(usesWeighted(filters)).toBe(true)
    }
  })

  it('a stat the site stores the other way round weighs the other way', () => {
    const filters = ring()
    const g = addGroup(filters, 'weight2')
    const speed = addedModFrom(index.find(e => e.ref === '#% increased Action Speed')!, 'explicit')
    speed.group = g.id; speed.weight = 3
    filters.addedMods = [speed]
    const w = createTradeRequest(filters, []).query.stats.find(s => s.type === 'weight2')!
    expect(w.filters[0].value?.weight).toBe(-3)
  })

  it('removing a group takes its mods; the first group stays', () => {
    const filters = ring()
    const str = pseudo('+# total to Strength', 30)
    filters.addedMods = [str]
    const g = addGroup(filters, 'count')
    const dex = pseudo('+# total to Dexterity'); dex.group = g.id
    filters.addedMods.push(dex)
    removeGroup(filters, 0)
    expect(filters.addedGroups!.length).toBe(2)
    removeGroup(filters, g.id)
    expect(filters.addedMods).toEqual([str])
    expect(createTradeRequest(filters, []).query.stats.some(s => s.type === 'count')).toBe(false)
  })

  it('a mod in a group that is gone searches in the first group', () => {
    const filters = ring()
    const str = pseudo('+# total to Strength', 30); str.group = 7
    filters.addedMods = [str]
    expect(createTradeRequest(filters, []).query.stats[0].filters).toContainEqual(expect.objectContaining({ id: STR }))
  })

  it('the Added list shows for a lone first group that is not a plain And, even empty', () => {
    // Nothing added, a plain And: hidden until + group opens it.
    expect(addedShown({}, false)).toBe(false)
    expect(addedShown({}, true)).toBe(true)
    // "+ group" → Not, then another preset (selectPreset carries the groups,
    // and the open state resets): on master the list went, and the main add
    // line added into the unseen Not group.
    expect(addedShown({ addedGroups: [{ id: 0, type: 'not', min: '', max: '' }] }, false)).toBe(true)
    expect(addedShown({ addedGroups: [{ id: 0, type: 'and', min: '', max: '' }] }, false)).toBe(false)
    expect(addedShown({ addedGroups: [{ id: 0, type: 'and', min: '', max: '' }, { id: 1, type: 'not', min: '', max: '' }] }, false)).toBe(true)
    expect(addedShown({ addedMods: [pseudo('+# total to Strength', 30)] }, false)).toBe(true)
  })

  it('only Count and the weighted sums take a group range', () => {
    expect(groupRange({ id: 1, type: 'and', min: 3, max: '' })).toBeUndefined()
    expect(groupRange({ id: 1, type: 'weight', min: '', max: '' })).toBeUndefined()
    expect(groupRange({ id: 1, type: 'weight2', min: '', max: 50 })).toEqual({ max: 50 })
  })
})
