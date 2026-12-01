import { describe, it, expect, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { WAYSTONE_PRESETS, defaultWaystoneRatings, familyKey, waystonePresetRating, withPreset } from '@/web/woke/map-mods/poe2/waystone-rules'
import type { WaystoneData } from '@/web/woke/map-mods/poe2/waystone-rules'
import { presetsCard, waystoneLookup } from '@/web/woke/map-mods/poe2/search'
import type { LookupContext } from '@/web/woke/search/lookups/types'
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { off: [] } }), pushHostConfig: () => {} }))

const data = JSON.parse(readFileSync(join(__dirname, '../../../public/data/poe2/waystone-mods.json'), 'utf8')) as WaystoneData
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 200, now: 0, league: null }

describe('PoE 2 waystone presets', () => {
  it('every preset names real waystone mods', () => {
    const keys = new Set(data.waystone.map(familyKey))
    expect(WAYSTONE_PRESETS.flatMap(p => p.keys).filter(k => !keys.has(k))).toEqual([])
    expect(new Set(WAYSTONE_PRESETS.map(p => p.id)).size).toBe(WAYSTONE_PRESETS.length)
  })
  it('a fresh profile shows the two default Care mods as their presets', () => {
    const r = defaultWaystoneRatings()
    const on = WAYSTONE_PRESETS.filter(p => waystonePresetRating(r, p) !== 'ok').map(p => p.id)
    expect(on).toEqual(['recovery', 'max-res'])
  })
  it('rates every mod of a preset together, and off takes them all out', () => {
    const curses = WAYSTONE_PRESETS.find(p => p.id === 'curses')!
    const bad = withPreset({}, curses, 'deadly')
    expect(Object.values(bad)).toEqual(['deadly', 'deadly', 'deadly'])
    expect(waystonePresetRating(bad, curses)).toBe('deadly')
    // One mod rated apart: the chip reads not rated.
    expect(waystonePresetRating({ ...bad, [curses.keys[0]]: 'warn' }, curses)).toBe('ok')
    expect(withPreset(bad, curses, 'ok')).toEqual({})
  })
  it('"dangerous waystone mods" lists the presets with your ratings', () => {
    const [card] = waystoneLookup(data)('dangerous waystone mods', ctx)
    expect(card.id).toBe('poe2-waystone:presets')
    expect(card.sections[0].rows!.find(r => r.label === 'Max res down')?.value).toBe('Not rated')
    const mine = presetsCard(ctx, withPreset({}, WAYSTONE_PRESETS[0], 'deadly'))
    expect(mine.sections[0].rows![0].value).toBe('Bad')
    expect(mine.sub).toMatch(/1 rated/)
    // A curse by name is a mod search, not the presets.
    expect(waystoneLookup(data)('waystone mods elemental weakness', ctx)[0].id).not.toBe('poe2-waystone:presets')
    // Plain mod searches are untouched.
    expect(waystoneLookup(data)('waystone mods more rarity', ctx)[0].id).not.toBe('poe2-waystone:presets')
  })
})
