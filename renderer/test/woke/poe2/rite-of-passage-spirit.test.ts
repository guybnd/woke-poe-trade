// Rite of Passage (PoE 2) rolls one of eight spirits ("Possessed by Spirit Of
// The Ox for # seconds on use"), and each spirit prices differently. The price
// check showed no row for it (Guy, 2026-12-20), so a search could not ask for
// the spirit. Each spirit is its own trade stat: the line must get a row.
import { afterAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { parseClipboard } from '@/parser'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', leagueId: 'Standard', woke: { poe2: { leagueId: 'Standard' } } }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { fixture } from '../../helpers/game-data'
/* eslint-enable import-x/first */

const rite = (spirit: string, secs = 16) => `Item Class: Charms
Rarity: Unique
Rite of Passage
Golden Charm
--------
Lasts 1 Second
Consumes 80 of 80 Charges on use
Currently has 0 Charges
15% increased Rarity of Items found
--------
Requires: Level 50
--------
Item Level: 80
--------
{ Implicit Modifier }
Used when you kill a Rare or Unique enemy
--------
{ Unique Modifier — Charm }
Possessed by Spirit Of The ${spirit} for ${secs}(10-20) seconds on use
--------
To become a warrior and a hunter, each young
Azmeri must prove themselves before the Spirit.
--------
Used automatically when condition is met. Can only hold charges while in belt. Refill at Wells or by killing monsters.
`

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

// The rows of the preset the price check opens on.
function statRows (text: string) {
  const out = createPresets(parseClipboard(text)._unsafeUnwrap(), OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  return preset.stats.filter((f): f is StatFilter => !('group' in f && f.group))
}

describe('Rite of Passage: the spirit line gets a mod row', () => {
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  it.each([
    ['Ox', 'explicit.stat_3463873033'],
    ['Wolf', 'explicit.stat_3504441212'],
    ['Bear', 'explicit.stat_3403424702']
  ])('PoE 2: Spirit Of The %s has its own trade stat', async (spirit, id) => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    const rows = statRows(rite(spirit))
    const row = rows.find(f => f.tradeId.includes(id))
    expect(row, rows.map(r => `${r.tradeId} ${r.text}`).join('\n')).toBeDefined()
    expect(row!.text).toContain(spirit)
    expect(row!.hidden).toBeUndefined()
    expect(row!.disabled).toBe(false)
    expect(row!.roll?.value).toBe(16)
  })

  it('PoE 2: a magic charm keeps its exact rows', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    const out = createPresets(parseClipboard(fixture('poe2/CharmQuality.txt'))._unsafeUnwrap(), OPTS)
    expect(out.active).toBe('filters.preset_exact')
  })

  it('PoE 1: an unknown charm still parses without throwing', async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
    const parsed = parseClipboard(rite('Ox'))
    if (parsed.isOk()) expect(() => createPresets(parsed.value, OPTS)).not.toThrow()
  })
})
