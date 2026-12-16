// PoE 2's rares tick from PoE 2's own wanted list (filters/wanted-mods.ts):
// stun threshold and thorns are never ticked, movement speed on boots is.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

const widget: Record<string, unknown> = {}
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => widget,
  saveConfigQuietly: () => {},
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
// Plugs the (mocked) settings into new price checks, as the app does.
import '@/web/woke/price-insight/tick-prefs'
import type { ParsedItem } from '@/parser'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { setWantedMods } from '@/web/price-check/filters/wanted-mods'
/* eslint-enable import-x/first */

// The list the app fetches at startup (public/data/wanted-mods.json).
export function useShippedWantedMods () {
  setWantedMods(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/wanted-mods.json'), 'utf8')))
}

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function ticked (item: ParsedItem): string[] {
  const { presets, active } = createPresets(item, OPTS)
  const stats = presets.find(p => p.id === active)!.stats as StatFilter[]
  return stats.filter(f => !f.disabled && !f.hidden).map(f => f.statRef)
}

const BOOTS = `Item Class: Boots
Rarity: Rare
Dusk Track
Lattice Sandals
--------
Requires: Level 65
--------
Item Level: 81
--------
{ Prefix Modifier "Runner's" (Tier: 3) — Speed }
25% increased Movement Speed
{ Suffix Modifier "of the Immovable" (Tier: 1) }
+186(155-189) to Stun Threshold
{ Suffix Modifier "of the Philosopher" (Tier: 1) — Attribute }
+32(31-33) to Intelligence`

describe('rare ticks follow the wanted list (PoE 2)', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    useShippedWantedMods()
  })
  afterAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    useGameReader(null)
  })
  beforeEach(() => { widget.wokeRareAutoTick = undefined; widget.wokeTickPrefs = undefined })

  it('tick T3 movement speed on boots, and never T1 stun threshold', () => {
    const t = ticked(parseItem(BOOTS))
    expect(t.some(r => /Movement Speed/.test(r))).toBe(true)
    expect(t.some(r => /Stun Threshold/.test(r))).toBe(false)
  })

  it('tick a ring\'s life and resistances', () => {
    const t = ticked(parseItem(fixture('poe2/RareRingResLife.txt')))
    expect(t.some(r => /Life/.test(r))).toBe(true)
    expect(t.some(r => /Resistance/.test(r))).toBe(true)
    expect(t.length).toBeLessThanOrEqual(4)
  })

  it('lead a belt with its charm slots when it has more than one', () => {
    const t = ticked(parseItem(fixture('poe2/TwoImplicitItem.txt')))
    expect(t).toContain('Has # Charm Slot')
    expect(t.some(r => /Stun Threshold/.test(r))).toBe(false)
    const one = fixture('poe2/TwoImplicitItem.txt').replace('Has 2(1-3) Charm Slots', 'Has 1(1-3) Charm Slot')
    expect(ticked(parseItem(one))).not.toContain('Has # Charm Slot')
  })

  // Bug hunt 16 Dec: the list names it "+#%", the stat "#%": it never ticked.
  it('tick a bow\'s T3 Surpassing chance to fire an additional Projectile', () => {
    const bow = `Item Class: Bows
Rarity: Rare
Gale Song
Gemini Bow
--------
Item Level: 81
--------
{ Suffix Modifier "of Splintering" (Tier: 3) — Attack }
Bow Attacks have 20(17-21)% Surpassing chance to fire an additional Projectile
{ Suffix Modifier "of the Philosopher" (Tier: 4) — Attribute }
+20(17-20) to Intelligence`
    const t = ticked(parseItem(bow))
    expect(t.some(r => /Surpassing chance to fire an additional Projectile/.test(r))).toBe(true)
  })

  it('tick nothing when the setting says None', () => {
    widget.wokeRareAutoTick = 'off'
    expect(ticked(parseItem(BOOTS))).toEqual([])
    expect(ticked(parseItem(fixture('poe2/RareRingResLife.txt')))).toEqual([])
  })
})
