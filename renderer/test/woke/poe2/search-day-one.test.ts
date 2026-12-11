// PoE 2 Ctrl+Space on a new league's first days, and league castles as runs
// (parity review, 2026-12-12): an item row shows its loaded price (a stand-in
// as an estimate) or why it has none, never "loading" once poe.ninja answered;
// a Conquerors castle run is no item to price.
import { afterEach, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { runIsItem } from '@/web/woke/session-story/map-log'
import type { MapRecord } from '@/web/woke/session-story/map-log'
import { mapsLookup } from '@/web/woke/search/lookups/session-story'
import { NO_LEAGUE_PRICES, poe2ItemSub, poe2Prices } from '@/web/woke/search/game-snapshot'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const AREAS = new Poe2Areas(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/areas.json'), 'utf8')) as Poe2AreaFile)
const fmt = (c: number) => `${c}c`

describe('PoE 2 item rows without their card', () => {
  it('knows what prices it has', () => {
    expect(poe2Prices(true, true)).toBe('live')
    expect(poe2Prices(false, true)).toBe('stand-ins')
    expect(poe2Prices(false, false)).toBe('loading')
  })
  it('shows a loaded price, a stand-in as an estimate', () => {
    expect(poe2ItemSub({ chaos: 12 }, 'live', fmt)).toBe('12c')
    expect(poe2ItemSub({ chaos: 12, est: 'day1' }, 'stand-ins', fmt)).toBe('Estimate: 12c')
  })
  it('says why there is none: not "loading" once poe.ninja answered', () => {
    expect(poe2ItemSub(null, 'stand-ins', fmt)).toBe(NO_LEAGUE_PRICES)
    expect(poe2ItemSub(null, 'live', fmt)).toBe('No poe.ninja price yet')
    expect(poe2ItemSub(undefined, 'loading', fmt)).toBe('Prices loading')
  })
})

const run = (name: string, areaLevel: number): MapRecord => ({
  key: `${name}:1`, name, areaLevel, enteredAt: 1, leftAt: 120_001, mapMs: 120_000, deaths: 0, npcs: [], char: null, className: null, charLevel: null, levelsGained: 0
})
const ctx = { price: () => null, items: [], tools: new Set<string>(), divine: 200, now: 0, league: null } as LookupContext

describe('PoE 2 league castle runs are no items', () => {
  afterEach(() => useAreaRules(null))
  it('a castle has no item; a waystone run keeps its waystone', () => {
    useAreaRules(poe2AreaRules(AREAS))
    expect(runIsItem(run('Rathmire Castle', 80))).toBe(false)
    expect(runIsItem(run('Burial Bog', 75))).toBe(true)
    const [card] = mapsLookup([run('Rathmire Castle', 80), run('Burial Bog', 75)])('maps', ctx)
    const rows = card.sections[0].rows!
    expect(rows[0].item).toBeUndefined()
    expect(rows[1].item).toEqual({ name: 'Waystone (Tier 11)' })
  })
  it('PoE 1 runs are their maps, as before', () => {
    expect(runIsItem(run('Fortress', 83))).toBe(true)
    const [card] = mapsLookup([run('Fortress', 83)])('maps', ctx)
    expect(card.sections[0].rows![0].item).toEqual({ name: 'Fortress Map' })
  })
})
