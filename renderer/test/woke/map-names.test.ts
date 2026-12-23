// 3.30 maps copy as plain "Map". poe.ninja prices each tier under its own name
// ("Map (Tier 16)"), and Item lookup sends such a map to the wiki's list of maps.
import { describe, it, expect, beforeAll } from 'vitest'
import { loadGameData, fixture, parseItem } from '../helpers/game-data'
import { lookupUrl } from '@/web/woke/item-lookup/lookup'
import { buildTip, tieredMapBase } from '@/web/woke/ui/tooltip/tip-content'
import type { TipPack } from '@/web/woke/ui/tooltip/tip-content'

beforeAll(loadGameData)

it('a real 3.30 T16 copy reads as plain "Map"', () => {
  expect(parseItem(fixture('items/map-rare-t16-330.txt')).info.refName).toBe('Map')
})

describe('the hover tooltip of a tier', () => {
  it('reads "Map (Tier 16)" as the Map base, under its own name', () => {
    expect(tieredMapBase('Map (Tier 16)')).toBe('Map')
    expect(tieredMapBase('Blight-ravaged Map (Tier 15)')).toBe('Blight-ravaged Map')
    expect(tieredMapBase('Beach Map')).toBeNull()
    const pack = { bases: { Map: { c: 'Map', w: 1, h: 1 } } } as unknown as TipPack
    expect(buildTip(pack, { name: 'Map (Tier 16)', kind: 'item' })).toBeNull()
    expect(buildTip(pack, { name: tieredMapBase('Map (Tier 16)')!, kind: 'item' })).not.toBeNull()
  })
})

describe('Item lookup', () => {
  it('opens the wiki list of maps for a map with no area name', () => {
    expect(lookupUrl('wiki', { rawText: '', info: { refName: 'Map' } }, 'en')).toBe('https://www.poewiki.net/wiki/List_of_maps')
    expect(lookupUrl('wiki', { rawText: '', info: { refName: 'Blighted Map' } }, 'en')).toBe('https://www.poewiki.net/wiki/Blighted_Map')
  })
})
