import { describe, expect, it } from 'vitest'
import { buildPoe2Index } from '@/web/woke/search/poe2/cards'
import type { Poe2Item } from '@/web/woke/search/poe2/cards'
import { lineType, searchDrops } from '@/web/woke/drop-counter/poe2/drops-logic'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'

const items: Poe2Item[] = [
  { name: 'Divine Orb', refName: 'Divine Orb', namespace: 'ITEM', craftable: { category: 'Currency' } },
  { name: 'Distilled Ire', refName: 'Distilled Ire', namespace: 'ITEM', craftable: { category: 'DistilledEmotion' } },
  { name: 'Diviner\'s Pouch', refName: 'Diviner\'s Pouch', namespace: 'ITEM', craftable: { category: 'Currency' } },
  { name: 'Headhunter', refName: 'Headhunter', namespace: 'UNIQUE', unique: { base: 'Heavy Belt' } },
  { name: 'Heavy Belt', refName: 'Heavy Belt', namespace: 'ITEM', craftable: { category: 'Belt' } },
  { name: 'Waystone (Tier 15)', refName: 'Waystone (Tier 15)', namespace: 'ITEM', craftable: { category: 'Map' }, map: { tier: 15 } },
  { name: 'Uncut Skill Gem', refName: 'Uncut Skill Gem', namespace: 'ITEM', craftable: { category: 'UncutSkillGem' } },
  { name: 'Spark', refName: 'Spark', namespace: 'GEM', craftable: { category: 'Active Skill Gem' } },
  { name: 'Briarpatch', refName: 'Briarpatch', namespace: 'GEM', craftable: { category: 'Active Skill Gem' } },
  { name: 'Briarpatch', refName: 'Briarpatch', namespace: 'UNIQUE', unique: { base: 'Heavy Belt' } }
]
const index = buildPoe2Index(items)

describe('PoE 2 drop counter search', () => {
  it('names come from the item data, priced first within a match', () => {
    const priced = new Set(['Diviner\'s Pouch'])
    const r = searchDrops(index, 'div', e => priced.has(e.name))
    expect(r.map(x => x.name)).toEqual(['Diviner\'s Pouch', 'Divine Orb'])
  })

  it('a better match beats a priced one', () => {
    const r = searchDrops(index, 'heavy', e => e.name === 'Headhunter')
    expect(r.map(x => x.name)).toEqual(['Heavy Belt'])
  })

  it('hints say what the item is, like Ctrl+Space', () => {
    const [hh] = searchDrops(index, 'headhunter', () => false)
    expect(hh).toEqual({ type: 'Unique', name: 'Headhunter', label: 'Headhunter', hint: 'Unique belt' })
    const [way] = searchDrops(index, 'waystone', () => false)
    expect(way.hint).toBe('Waystone, tier 15')
    expect(way.type).toBe('')
  })

  it('a name in two namespaces is the unique, once, as the hotkey reads it', () => {
    const r = searchDrops(index, 'briar', () => false)
    expect(r).toHaveLength(1)
    expect(r[0].type).toBe('Unique')
    expect(lineType(index.byName.get('Briarpatch'))).toBe('Unique')
  })

  it('needs two letters', () => {
    expect(searchDrops(index, 'd', () => true)).toEqual([])
  })

  it('a line keeps unique and gem types, never a poe.ninja row type', () => {
    expect(lineType(index.byName.get('Headhunter'))).toBe('Unique')
    expect(lineType(index.byName.get('Spark'))).toBe('SkillGem')
    expect(lineType(index.byName.get('Waystone (Tier 15)'))).toBe('')
    expect(lineType(undefined)).toBe('')
  })
})

// As WidgetDropCounter.vue asks, through shared/map-areas.ts.
const isPoe2Map = (areas: Poe2Areas | null, id: string) => poe2AreaRules(areas).isMap(id)

describe('PoE 2 maps run', () => {
  const areas = new Poe2Areas({
    source: 'test',
    version: '0.5',
    areas: {
      MapAlpineRidge: { name: 'Alpine Ridge', kind: 'map', level: 70 },
      MapUniqueLake: { name: 'Untainted Paradise', kind: 'unique-map', level: 70 },
      MapVoidReliquary: { name: 'Vault', kind: 'vault', level: 70 },
      MapLeaguePortal: { name: 'Portal', kind: 'hub', level: 70 },
      MapUberBoss_Monolith: { name: 'Monolith', kind: 'pinnacle', level: 80 },
      MapHideoutFelled_Claimable: { name: 'Felled Hideout', kind: 'hideout', level: 70 },
      G_Endgame_Town: { name: 'Ziggurat Refuge', kind: 'town', level: 70 }
    }
  })

  it('counts waystone and unique maps by the area table', () => {
    expect(isPoe2Map(areas, 'MapAlpineRidge')).toBe(true)
    expect(isPoe2Map(areas, 'MapUniqueLake')).toBe(true)
    // Filed as a hideout, but run with a waystone (Guy's log: level 66-79).
    expect(isPoe2Map(areas, 'MapHideoutFelled_Claimable')).toBe(true)
    expect(isPoe2Map(null, 'MapHideoutFelled_Claimable')).toBe(true)
    for (const id of ['MapVoidReliquary', 'MapLeaguePortal', 'MapUberBoss_Monolith', 'G_Endgame_Town', 'G1_1']) {
      expect(isPoe2Map(areas, id)).toBe(false)
    }
  })

  it('by the area id before the table is in, or for an area it lacks', () => {
    expect(isPoe2Map(null, 'MapAlpineRidge')).toBe(true)
    expect(isPoe2Map(areas, 'MapNewOne')).toBe(true)
    for (const id of ['MapUberBoss_Monolith', 'MapLeaguePortal', 'MapVoidReliquary', 'G_Endgame_Town', 'HideoutArcaneIsle']) {
      expect(isPoe2Map(null, id)).toBe(false)
    }
  })
})
