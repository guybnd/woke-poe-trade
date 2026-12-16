// A rare's first search ticks the mods buyers look for on that kind of gear
// (filters/wanted-mods.ts), not just the best tiers: T1 accuracy or stun
// recovery no longer beats a T3 life roll. PoE 2: wanted-mods-poe2.test.ts.
import fs from 'fs'
import path from 'path'
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { loadGameData, parseItem } from '../helpers/game-data'

const widget: Record<string, unknown> = {}
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => widget,
  saveConfigQuietly: () => {},
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { createPresets } from '@/web/price-check/filters/create-presets'
// Plugs the (mocked) settings into new price checks, as the app does.
import '@/web/woke/price-insight/tick-prefs'
import type { WantedModTable } from '@/web/price-check/filters/wanted-mods'
import type { ParsedItem } from '@/parser'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { onList, setWantedMods } from '@/web/price-check/filters/wanted-mods'
/* eslint-enable import-x/first */

// The list the app fetches at startup (public/data/wanted-mods.json).
export function useShippedWantedMods () {
  setWantedMods(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/wanted-mods.json'), 'utf8')))
}

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function rare (cls: string, base: string, mods: string): ParsedItem {
  return parseItem(`Item Class: ${cls}
Rarity: Rare
Gale Stride
${base}
--------
Item Level: 84
--------
${mods}`)
}

function ticked (item: ParsedItem): string[] {
  const { presets, active } = createPresets(item, OPTS)
  const stats = presets.find(p => p.id === active)!.stats as StatFilter[]
  return stats.filter(f => !f.disabled && !f.hidden).map(f => f.statRef)
}

const T4_ATTACK_SPEED = '{ Suffix Modifier "of Grace" (Tier: 4) — Attack, Speed }\n9(8-10)% increased Attack Speed'
const T1_ATTACK_SPEED = '{ Suffix Modifier "of Celebration" (Tier: 1) — Attack, Speed }\n16(14-16)% increased Attack Speed'
const T1_ACCURACY = '{ Suffix Modifier "of the Ranger" (Tier: 1) — Attack }\n+330(321-400) to Accuracy Rating'
const T1_STUN_RECOVERY = '{ Suffix Modifier "of Steel Skin" (Tier: 1) }\n27(26-28)% increased Stun and Block Recovery'
const T2_RARITY = '{ Suffix Modifier "of Raiding" (Tier: 2) — Drop }\n+20(19-21)% to Item Rarity'
const T3_FIRE = '{ Suffix Modifier "of the Volcano" (Tier: 3) — Elemental, Fire, Resistance }\n+38(36-41)% to Fire Resistance'

describe('rare ticks follow the wanted list (PoE 1)', () => {
  beforeAll(async () => { await loadGameData(); useShippedWantedMods() })
  beforeEach(() => { widget.wokeRareAutoTick = undefined; widget.wokeTickPrefs = undefined })

  it('tick a wanted T3 resistance, not T1 accuracy, on gloves', () => {
    const t = ticked(rare('Gloves', 'Slink Gloves', `${T1_ACCURACY}\n${T3_FIRE}`))
    expect(t.some(r => /Resistance/.test(r))).toBe(true)
    expect(t.some(r => /Accuracy/.test(r))).toBe(false)
  })

  it('never tick stun recovery on boots, even at T1', () => {
    const t = ticked(rare('Boots', 'Slink Boots', `${T1_STUN_RECOVERY}\n${T3_FIRE}`))
    expect(t.some(r => /Stun and Block Recovery/.test(r))).toBe(false)
    expect(t.some(r => /Resistance/.test(r))).toBe(true)
  })

  it('still tick a top Normal mod when a slot is free', () => {
    // Rarity is neither wanted nor never on boots: a T2 roll takes a free slot.
    expect(ticked(rare('Boots', 'Slink Boots', T2_RARITY)).some(r => /Rarity/.test(r))).toBe(true)
  })

  it('tick a wanted mod down to T3, and leave it off below', () => {
    expect(ticked(rare('Gloves', 'Slink Gloves', T1_ATTACK_SPEED)).some(r => /Attack Speed/.test(r))).toBe(true)
    expect(ticked(rare('Gloves', 'Slink Gloves', T4_ATTACK_SPEED)).some(r => /Attack Speed/.test(r))).toBe(false)
  })

  it('tick nothing when the setting says None', () => {
    widget.wokeRareAutoTick = 'off'
    expect(ticked(rare('Gloves', 'Slink Gloves', `${T1_ACCURACY}\n${T3_FIRE}`))).toEqual([])
  })

  it('name only mods its game can roll in each list', () => {
    for (const game of ['poe1', 'poe2'] as const) {
      const table = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/wanted-mods.json'), 'utf8')) as WantedModTable
      for (const [group, list] of Object.entries(table[game])) {
        expect(list.wanted.filter(t => list.never.includes(t)), `${game} ${group}`).toEqual([])
        expect(list.wanted.length, `${game} ${group}`).toBeGreaterThan(0)
      }
    }
  })

  // Bug hunt 16 Dec: "Bow Attacks have +#% Surpassing chance…" never matched
  // PoE 2's stat "Bow Attacks have #% Surpassing chance…" (a "+" mid-line).
  it('a list name with "+#" matches the stat written "#"', () => {
    const src = (ref: string) => ({ stat: { stat: { ref, matchers: [{ string: ref }] } } }) as unknown as StatFilter['sources'][number]
    expect(onList(['Bow Attacks have +#% Surpassing chance to fire an additional Projectile'], src('Bow Attacks have #% Surpassing chance to fire an additional Projectile'))).toBe(true)
    expect(onList(['# to maximum Life'], src('+# to maximum Life'))).toBe(true)
  })
})
