// PoE 2 keeps its plain unique rows: the PoE 1 lookups by mod (Mageblood's
// flask count, Grand Spectrum's kind, Forbidden jewels' notables; see
// ninja-mod-keyed.test.ts) never run on a PoE 2 copy. PoE 2's Mageblood is one
// poe.ninja row per base (testing/fixtures/poe2-ninja/UniqueAccessories.json).
import { beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
/* eslint-enable import-x/first */

describe('poe.ninja rows keyed by a mod, PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('a PoE 2 Mageblood asks for its plain row by base', () => {
    const item = parseItem(fixture('poe2/UniqueMageblood.txt'))
    expect(getDetailsId(item)).toEqual({ ns: 'UNIQUE', name: 'Mageblood', variant: 'Utility Belt' })
  })
})
