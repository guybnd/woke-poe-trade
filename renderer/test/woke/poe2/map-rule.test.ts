// Which PoE 2 areas are maps: one rule (poe2/area-rules.ts) for every tool.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2AreaRules as deathRules } from '@/web/woke/death-recap/poe2/rules'

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/poe2/areas.json'), 'utf-8')) as Poe2AreaFile)
const ids = Object.keys(AREAS.file.areas)

describe('PoE 2 maps', () => {
  it('Death recap reads every area of the table as the shared rules do', () => {
    const shared = poe2AreaRules(AREAS)
    const death = deathRules(AREAS)
    expect(ids.length).toBeGreaterThan(300)
    for (const id of ids) {
      expect(death.isMap(id), id).toBe(shared.isMap(id))
      expect(death.staysInRun(id), id).toBe(shared.isSide(id))
    }
  })

  it("the league portal and the reliquary vault are no map before the table is in either", () => {
    for (const id of ['MapLeaguePortal', 'MapVoidReliquary']) {
      expect(poe2AreaRules(AREAS).isMap(id), id).toBe(false)
      expect(poe2AreaRules(null).isMap(id), id).toBe(false)
    }
    expect(poe2AreaRules(null).isMap('MapBastille')).toBe(true)
  })
})
