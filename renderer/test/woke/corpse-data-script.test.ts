// The game-file reader behind tips/corpses.json.
import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as script from '../../scripts/build-corpse-data.mjs'

const { corpseTips } = script as any

describe('corpse reader', () => {
  const out = corpseTips({
    corpses: [
      { BaseItem: 0, MonsterCategory: 1, MonsterAbilities: 'Cyclones\r\nNearby allies have [Onslaught]' },
      { BaseItem: 1, MonsterCategory: 0, MonsterAbilities: 'Fires Astral projectiles' },
      { BaseItem: 2, MonsterCategory: 0, MonsterAbilities: '' }
    ],
    bases: [
      { Id: 'Metadata/Items/ItemisedCorpses/VikingHigh', Name: 'Perfect Forest Warrior' },
      { Id: 'Metadata/Items/ItemisedCorpses/FaridunGolemancerMid', Name: 'Astral Lich' },
      { Id: 'Metadata/Items/ItemisedCorpses/DeathKnightLow', Name: 'Imperfect Restless Knight' }
    ],
    tags: [{ Name: 'Undead' }, { Name: 'Humanoid' }]
  })
  it('reads the category and abilities, one per line, without game link markup', () => {
    expect(out['Perfect Forest Warrior']).toEqual({ c: 'Humanoid', a: ['Cyclones', 'Nearby allies have Onslaught'] })
  })
  it("marks Mirage's Faridun corpses", () => {
    expect(out['Astral Lich']).toEqual({ c: 'Undead', a: ['Fires Astral projectiles'], m: 1 })
  })
  it('leaves out corpses with no abilities (in the files, never dropped)', () => {
    expect(out['Imperfect Restless Knight']).toBeUndefined()
  })
})

describe('corpses.json from the game files', () => {
  const data = JSON.parse(readFileSync(join(__dirname, '../../public/data/tips/corpses.json'), 'utf8'))
  it('has every corpse family, with Mirage ones marked', () => {
    expect(Object.keys(data).length).toBeGreaterThanOrEqual(100)
    expect(Object.values(data).filter((c: any) => c.m)).toHaveLength(9)
    expect(data['Perfect Forest Warrior'].a).toContain('Nearby allies have Onslaught')
  })
})
