import { describe, expect, it } from 'vitest'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'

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
