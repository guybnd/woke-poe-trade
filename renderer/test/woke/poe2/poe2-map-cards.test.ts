import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { mapCard, mapLookup, runsByMap, runsOf } from '@/web/woke/search/poe2/map-cards'
import { idsByName, parseMaps } from '../../../scripts/build-poe2-maps.mjs'
import type { MapsFile } from '@/web/woke/search/poe2/map-cards'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../../public/data/poe2')
const file = JSON.parse(readFileSync(join(DATA, 'maps.json'), 'utf8')) as MapsFile
const areas = JSON.parse(readFileSync(join(DATA, 'areas.json'), 'utf8')).areas as Record<string, { kind: string, name: string }>
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 200, now: 0, league: null }
const H = 3_600_000
const now = Date.now()
const logged = [
  { key: 'MapBurialBog:1', name: 'Burial Bog', areaLevel: 70, enteredAt: now - 5 * H, league: 'Rise' },
  { key: 'MapBurialBog:2', name: 'Burial Bog', areaLevel: 79, enteredAt: now - 2 * H, league: 'Rise' },
  { key: 'MapBurialBog:3', name: 'Burial Bog', areaLevel: 80, enteredAt: now - H, league: 'Standard' }
]

describe('PoE 2 map cards', () => {
  it('has every waystone map in the area table, with its boss', () => {
    const ids = new Set(file.maps.map(m => m.id))
    for (const m of file.maps) for (const id of m.alt ?? []) ids.add(id)
    // Conquerors_* are the league's castles and points of interest: maps for run
    // counting, but not waystone maps with a map card.
    const missing = Object.entries(areas).filter(([id, a]) => a.kind === 'map' && !/^Conquerors_/.test(id) && !ids.has(id)).map(([id]) => id)
    expect(missing).toEqual([])
    expect(file.maps.find(m => m.id === 'MapBurialBog')?.bosses).toEqual(['Grudgelash, Vile Thorn'])
    expect(file.maps.filter(m => m.unique).length).toBeGreaterThanOrEqual(5)
    // No developer notes in the rules.
    expect(file.maps.flatMap(m => m.rules ?? []).filter(r => /\[\d\]|map block/.test(r))).toEqual([])
  })
  it('finds a map by its name and by its boss', () => {
    const look = mapLookup(file.maps, null)
    expect(look('burial bog', ctx)[0].name).toBe('Burial Bog')
    expect(look('grudgelash', ctx)[0].name).toBe('Burial Bog')
    expect(look('bu', ctx)).toEqual([])
    expect(look('headhunter', ctx)).toEqual([])
    // A word inside a boss's name or a short part of a map's isn't a map.
    expect(look('death', ctx)).toEqual([])
    expect(look('ring', ctx).map(c => c.name)).not.toContain('Spring')
  })
  it('has one card per map, no placeholder bosses, and no borrowed flavour', () => {
    const names = file.maps.map(m => m.name)
    expect(names.length).toBe(new Set(names).size)
    expect(file.maps.flatMap(m => m.bosses ?? []).filter(b => /^\[/.test(b))).toEqual([])
    const tower = file.maps.find(m => m.name === 'Precursor Tower')!
    expect(tower.alt).toContain('MapPrecursorTowerSwamp')
    expect(tower.unique).toBeUndefined()
    expect(mapLookup(file.maps, null)('precursor tower', ctx)).toHaveLength(1)
    // Its biome copies' runs count together.
    const runs = runsByMap([{ key: 'MapPrecursorTowerSwamp:1', name: 'Precursor Tower', areaLevel: 70, enteredAt: now, league: 'Rise' }, { key: 'MapPrecursorTowerDesert:1', name: 'Precursor Tower', areaLevel: 72, enteredAt: now - H, league: 'Rise' }], 'Rise')
    expect(runsOf(tower, runs)).toEqual({ runs: 2, topTier: 8, last: now })
  })
  it('a unique map shows its rules', () => {
    const [card] = mapLookup(file.maps, null)('castaway', ctx)
    expect(card.sub).toMatch(/^Unique map/)
    expect(card.sections.find(s => s.label === 'Rules')?.text).toContain('All items dropped are converted to Gold')
    expect(mapLookup(file.maps, null)('unique maps', ctx)[0].sections.length).toBe(file.maps.filter(m => m.unique).length)
  })
  it('counts your runs this league from Session story', () => {
    const runs = runsByMap(logged, 'Rise')
    expect(runs.get('MapBurialBog')).toEqual({ runs: 2, topTier: 15, last: now - 2 * H })
    const card = mapCard(file.maps.find(m => m.id === 'MapBurialBog')!, runs.get('MapBurialBog'))
    const rows = card.sections.find(s => s.label === 'This league')!.rows!
    expect(rows.map(r => r.label)).toEqual(['Runs', 'Highest tier', 'Last run'])
    expect(rows.map(r => r.value).slice(0, 2)).toEqual(['2', '15'])
    expect(rows[2].value).toMatch(/ago$/)
    expect(card.sub).toBe('Map · Grudgelash, Vile Thorn · run 2×')
    // Not read: no runs section at all; read but never run: says so.
    expect(mapCard(file.maps[0], null).sections.some(s => s.label === 'This league')).toBe(false)
    expect(mapCard(file.maps[0], undefined).sections.find(s => s.label === 'This league')!.rows![0].value).toBe('Not run yet')
  })
})

describe('build-poe2-maps', () => {
  const link = (ref: string, name: string, rest: string) => `<a class="WorldAreas" data-hover="?s=${ref}" href="x">${name}</a>${rest}`
  const boss = (n: string) => `<div>Boss Fights: <a href="y">${n}</a></div>`

  it('reads a map by its id, or by its name when the link hides it (poe2db, December 2026)', () => {
    const idOf = idsByName(areas, file.maps)
    const maps = parseMaps(
      link('Data%5CWorldAreas%2FMapAugury', 'Augury', boss('Gressor-Kul, the Apex')) +
      link('LZ4ujEwczHgdoxYCIX5uOaSwAi1lsCxGvkZGroaPA%3D%3D', 'Burial Bog', boss('Grudgelash, Vile Thorn')) +
      link('LZ4ujEwczHgdoxYCIX5uOaSwAi1lsCxG', 'The Ziggurat Refuge', ''), idOf)
    expect(maps).toEqual([
      { id: 'MapAugury', name: 'Augury', bosses: ['Gressor-Kul, the Apex'] },
      { id: 'MapBurialBog', name: 'Burial Bog', bosses: ['Grudgelash, Vile Thorn'] }
    ])
  })
  it('gives the areas sharing a name one each, then none', () => {
    const idOf = idsByName({ MapTowerA: { name: 'Tower' }, MapTowerB: { name: 'Tower' }, G1_1: { name: 'Beach' } }, [{ id: 'MapTowerB', name: 'Tower' }])
    expect([idOf('Tower'), idOf('Tower'), idOf('Tower'), idOf('Beach')]).toEqual(['MapTowerB', 'MapTowerA', undefined, undefined])
  })
})
