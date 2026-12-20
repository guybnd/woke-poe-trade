// PoE 1 tier data gaps (data hunt 2026-12-20, Guy's picks):
// - Lines only an Essence adds (Essence of Horror's "Socketed Gems deal #% more
//   Elemental Damage", Insanity's Onslaught, the Desolation set) matched no
//   tier row, so a PoB or character item's line showed no tier and no source.
//   Pick A: an "Essence" tag in place of the tier, as crafted lines are tagged.
// - Jewels and abyss jewels had no tier class: no tiers in their tooltip, no
//   "Next tier up / All tiers" in the price check's right-click menu. Pick A:
//   jewels and abyss jewels (not flasks or tinctures).
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { ESSENCE_TAG, essenceOnlyLines, tierClassKey, tiersOfMods, type TierData } from '@/web/woke/ui/tooltip/mod-tiers'
import { tipTierKey } from '@/web/woke/ui/tooltip/tip-tiers'
import { rowLadder } from '@/web/woke/price-insight/tier-ladder'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}'), onEvent: () => {}, sendEvent: () => {} } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({}),
  saveConfig: () => {},
  saveConfigQuietly: () => {},
  poeWebApi: () => 'www.pathofexile.com'
}))

const DATA = join(__dirname, '../../public/data')
const tiers = JSON.parse(readFileSync(join(DATA, 'mod-tiers.json'), 'utf8')) as TierData
const poe2Tiers = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8'))

const rows = (f: StatFilter[]) => f.filter((x): x is StatFilter => !x.group)

describe('PoE 1 essence-only lines', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it("a PoB Hubris Circlet with Essence of Horror's line: the line reads Essence, the others keep their tiers", () => {
    // A PoB/character item's mod lines, as the tooltip gets them.
    const mods = ['+70 to maximum Life', '+42% to Cold Resistance', 'Socketed Gems deal 30% more Elemental Damage']
    const key = tipTierKey(tiers, 'Hubris Circlet', { es: [99, 113] })
    expect(key).toBe('Helmets_int')
    const found = tiersOfMods(tiers, key!, mods)
    expect(found[0]?.gen).toBe('prefix')
    expect(found[1]?.gen).toBe('suffix')
    expect(found[2]).toBeNull()
    expect(essenceOnlyLines(tiers, key!, mods)).toEqual([false, false, true])
    expect(ESSENCE_TAG).toBe('Essence')
  })

  it('the Insanity, Desolation and Delirium lines on body armours', () => {
    const mods = [
      'You gain Onslaught for 6 seconds when Hit',
      '80% increased Global Defences if there are no Defence Modifiers on other Equipped Items',
      'You are affected by Delirium Fog',
      '+100 to maximum Life'
    ]
    expect(essenceOnlyLines(tiers, 'Body_Armours_int', mods)).toEqual([true, true, false, false])
    expect(essenceOnlyLines(tiers, 'Body_Armours_str', mods).slice(0, 2)).toEqual([true, true])
  })

  it('never tags a line a plain, influence or Jun mod of the class rolls', () => {
    // Plain helmet lines, an Elder helmet line, a crafted-style line.
    const mods = ['+70 to maximum Life', '+1 to Level of Socketed Minion Gems', 'Nearby Enemies take 9% increased Elemental Damage']
    expect(essenceOnlyLines(tiers, 'Helmets_int', mods)).toEqual([false, false, false])
    // Every essence row's wording is in no other row of its class.
    for (const [cls, list] of Object.entries(tiers.more ?? {})) {
      const others = new Set([...(tiers.classes[cls] ?? []), ...list.filter(r => !r[1].startsWith('essence:'))].flatMap(r => tiers.texts[r[0]].split('\n').map(t => t.replace(/\+?\(-?\d+(?:\.\d+)?--?\d+(?:\.\d+)?\)|[+-]?\d+(?:\.\d+)?/g, '#'))))
      for (const r of list.filter(r => r[1].startsWith('essence:'))) {
        const lines = tiers.texts[r[0]].split('\n').map(t => t.replace(/\+?\(-?\d+(?:\.\d+)?--?\d+(?:\.\d+)?\)|[+-]?\d+(?:\.\d+)?/g, '#'))
        expect(lines.every(l => others.has(l)), `${cls} ${tiers.texts[r[0]]}`).toBe(false)
      }
    }
  })

  it('the file holds the essence-only rows for every armour, weapon and jewellery class', () => {
    const withEssence = Object.entries(tiers.more ?? {}).filter(([, list]) => list.some(r => r[1].startsWith('essence:'))).map(([k]) => k)
    for (const k of ['Helmets_int', 'Body_Armours_str_dex_int', 'Rings', 'Amulets', 'Belts', 'Gloves_dex', 'Boots_str', 'Bows', 'Wands', 'Shields_str']) expect(withEssence).toContain(k)
  })
})

describe('PoE 1 jewel tiers', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('each jewel base has its own tier class; cluster jewels and unknown bases have none', () => {
    expect(tierClassKey('Jewel', undefined, 'Cobalt Jewel')).toBe('Jewels_Cobalt')
    expect(tierClassKey('Jewel', undefined, 'Prismatic Jewel')).toBe('Jewels_Prismatic')
    expect(tierClassKey('Abyss Jewel', undefined, 'Murderous Eye Jewel')).toBe('Abyss_Jewels_Murderous')
    expect(tierClassKey('Jewel', undefined)).toBeNull()
    expect(tierClassKey('Cluster Jewel', undefined, 'Large Cluster Jewel')).toBeNull()
    expect(tierClassKey('Flask', undefined, 'Divine Life Flask')).toBeNull()
    for (const k of ['Jewels_Crimson', 'Jewels_Viridian', 'Jewels_Cobalt', 'Jewels_Prismatic', 'Abyss_Jewels_Murderous', 'Abyss_Jewels_Searching', 'Abyss_Jewels_Hypnotic', 'Abyss_Jewels_Ghastly']) {
      expect(tiers.classes[k]?.length, k).toBeGreaterThan(50)
    }
  })

  it('a PoB Cobalt Jewel: its mods get tiers and rolls', () => {
    const key = tipTierKey(tiers, 'Cobalt Jewel', undefined)
    expect(key).toBe('Jewels_Cobalt')
    const found = tiersOfMods(tiers, key!, ['7% increased maximum Energy Shield', '11% increased Spell Damage', '+10% to Global Critical Strike Multiplier'])
    expect(found.map(t => t && `${t.gen === 'prefix' ? 'P' : 'S'}${t.tier}`)).toEqual(['P1', 'S1', 'S1'])
    expect(found[0]?.ranges).toEqual([[6, 8]])
    expect(found[2]?.ranges).toEqual([[9, 12]])
  })

  it('a PoB Murderous Eye Jewel: abyss life has a ladder of tiers', () => {
    const found = tiersOfMods(tiers, 'Abyss_Jewels_Murderous', ['+38 to maximum Life', 'Adds 5 to 6 Physical Damage to Attacks'])
    expect(found[0]).toMatchObject({ gen: 'prefix', tier: 1, ranges: [[36, 40]] })
    expect(found[1]?.gen).toBe('suffix')
    const lower = tiersOfMods(tiers, 'Abyss_Jewels_Murderous', ['+25 to maximum Life'])[0]
    expect(lower?.tier).toBeGreaterThan(1)
  })

  it("price check: a real Cobalt Jewel copy's crit multiplier row has its tiers (All tiers menu)", () => {
    const item = parseItem(fixture('items/rare-jewel-cobalt.txt'))
    const all = rows(initUiModFilters(item, { searchStatRange: 10 }) as StatFilter[])
    const multi = all.find(f => f.statRef.includes('Global Critical Strike Multiplier'))!
    const ladder = rowLadder(tiers, item, multi)!
    expect(ladder).not.toBeNull()
    expect(ladder.mine).toBe(1)
    expect(ladder.steps[0]).toMatchObject({ min: 9, max: 12 })
  })

  it("price check: a real Murderous Eye Jewel copy's life row has its tiers", () => {
    const item = parseItem(fixture('items/rare-murderous-eye-jewel.txt'))
    const all = rows(initUiModFilters(item, { searchStatRange: 10 }) as StatFilter[])
    const life = all.find(f => f.statRef.includes('maximum Life'))!
    const ladder = rowLadder(tiers, item, life)
    expect(ladder?.mine).toBe(1)
    expect(ladder!.steps.length).toBeGreaterThan(1)
    expect(ladder!.steps[0]).toMatchObject({ min: 36, max: 40 })
  })
})

describe('PoE 2 keeps its own tier table', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
  })

  it('a PoE 2 jewel is keyed by its own table, and no line reads Essence', async () => {
    const { loadPoe2TierData } = await import('@/web/woke/price-insight/poe2/tier-data')
    // The loader fetches; read the shipped file the way it does.
    const realFetch = globalThis.fetch
    globalThis.fetch = (async () => new Response(JSON.stringify(poe2Tiers))) as typeof fetch
    try {
      const data = await loadPoe2TierData()
      expect(data).not.toBeNull()
      const key = tipTierKey(data, 'Sapphire', undefined)
      expect(key).not.toMatch(/^Jewels_/)
      expect(essenceOnlyLines(data!, key ?? 'none', ['Socketed Gems deal 30% more Elemental Damage', '+10% to Cold Resistance'])).toEqual([false, false])
    } finally {
      globalThis.fetch = realFetch
    }
  })
})
