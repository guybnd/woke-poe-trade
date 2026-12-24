import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { asksForAtlas, atlasLookup, atlasProgress, tierOf } from '@/web/woke/search/poe2/atlas-progress'
import type { AtlasArea, AtlasMap } from '@/web/woke/search/poe2/atlas-progress'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const areas = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/areas.json'), 'utf8')).areas as Record<string, AtlasArea>
const towers = Object.values(areas).filter(a => a.tower && a.kind === 'map').map(a => a.name)
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(['woke-session-analytics']), divine: null, now: 0, league: null }
const map = (key: string, name: string, areaLevel: number, league = 'Dawn', enteredAt = 1): AtlasMap => ({ key, name, areaLevel, league, enteredAt })
const maps = [
  map('MapAlpineRidge:1', 'Alpine Ridge', 79),
  map('MapAlpineRidge:2', 'Alpine Ridge', 80),
  map('MapBluff:3', 'Bluff', 70),
  map('MapSwampTower:4', 'Sinking Spire', 72),
  map('MapBluff:9', 'Bluff', 75, 'Standard'),
  map('MapMesa:5', 'Mesa', 82)
]

describe('PoE 2 atlas progress', () => {
  it('reads waystone tiers from area level', () => {
    expect([tierOf(65), tierOf(80), tierOf(64), tierOf(81)]).toEqual([1, 16, null, null])
  })
  it("counts this league's maps, towers and tiers", () => {
    const p = atlasProgress(maps, 'Dawn', id => areas[id], towers)
    expect(p.maps).toBe(5)
    expect(p.above).toBe(1)
    expect(p.distinct).toBe(4)
    expect(p.topTier).toBe(16)
    expect(p.byTier[0]).toEqual({ tier: 16, maps: 1 })
    expect(p.towers).toEqual(['Alpine Ridge', 'Bluff', 'Mesa', 'Sinking Spire'])
    expect(p.towerRuns).toBe(5)
    expect(p.towersLeft).not.toContain('Bluff')
    expect(p.towersLeft.length).toBeGreaterThan(0)
  })
  it('counts a map once when a patch renamed it between two runs', () => {
    // MapMezzanine was "Decay" in 1.0.0.2 and is "Mezzanine" since 1.0.0.5.3.
    const p = atlasProgress([map('MapMezzanine:1', 'Decay', 70), map('MapMezzanine:2', 'Mezzanine', 71), map('MapDecay:3', 'Decay', 70)], 'Dawn', id => areas[id], towers)
    expect(p.maps).toBe(3)
    expect(p.distinct).toBe(2)
  })
  it('"atlas" and "towers" answer; a card says when nothing is logged', () => {
    expect(asksForAtlas('atla')).toBe(true)
    expect(asksForAtlas('towers')).toBe(true)
    expect(asksForAtlas('tower')).toBe(false)
    expect(asksForAtlas('precursor t')).toBe(false)
    expect(asksForAtlas('alpine')).toBe(false)
    const p = atlasProgress(maps, 'Dawn', id => areas[id], towers)
    const [card] = atlasLookup(p, 'Dawn')('atlas', ctx)
    expect(card.sub).toMatch(/^5 maps · top tier 16\+ · 4 towers/)
    expect(card.sections[1].table!.rows[0].cells).toEqual(['Level 81+', '1'])
    const empty = atlasProgress([], 'Dawn', id => areas[id], towers)
    expect(atlasLookup(empty, 'Dawn')('atlas', ctx)[0].sections[0].text![0]).toMatch(/No maps logged in Dawn/)
    expect(atlasLookup(null, 'Dawn')('atlas', ctx)[0].sub).toMatch(/Reading/)
    expect(atlasLookup(null, 'Dawn', true)('atlas', ctx)[0].sub).toMatch(/didn't read/)
  })
})
