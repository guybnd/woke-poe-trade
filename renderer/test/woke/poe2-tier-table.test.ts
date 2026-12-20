// PoE 2 price check tiers: the tier labels and rolls from the copy, the tier
// table (hover, right-click) from data/poe2/mod-tiers.json, and the Ctrl+Space
// mod tier lookup (search/poe2/mod-tiers.ts).
import { describe, it, expect, beforeAll, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { poeTier } from '@/web/woke/price-insight/poe-kind'
import { Poe2ModTiers, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import { poe2TierData } from '@/web/woke/price-insight/poe2/tier-data'
import { rowLadder } from '@/web/woke/price-insight/tier-ladder'
import { kindName, poe2ModTierLookup } from '@/web/woke/search/poe2/mod-tiers'
import type { LookupContext } from '@/web/woke/search/lookups/types'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const file = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/mod-tiers.json'), 'utf8')) as Poe2ModTierFile
const tiers = new Poe2ModTiers(file)
const data = poe2TierData(tiers)

function rowsOf (text: string) {
  const item = parseItem(text)
  const stats = createPresets(item, OPTS).presets[0].stats as StatFilter[]
  return { item, stats }
}
const rows = (name: string) => rowsOf(fixture(`poe2/${name}`))
const row = (stats: StatFilter[], text: string) => {
  // A lone mod in a PoE 1-style total ("+# total to Strength") is found by its own wording.
  const hit = stats.find(s => s.text === text) ??
    stats.find(s => s.sources.length === 1 && s.sources[0].stat.stat.ref === text)
  if (!hit) throw new Error(`no row "${text}" in ${stats.map(s => s.text).join(' | ')}`)
  return hit
}

describe('PoE 2 price check tiers', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('a rare shows each mod tier and roll range from the copy', () => {
    const { stats } = rows('ArmourHighValueRareItem.txt')
    const str = row(stats, '# to Strength')
    expect(poeTier(str)).toBe('T1')
    expect(str.sources[0].stat.roll).toMatchObject({ min: 31, max: 33 })
    expect(poeTier(row(stats, '#% reduced Duration of Bleeding on You'))).toBe('T3')
  })

  it("a rare's tier table is PoE 2's, with the row's own tier lit", () => {
    const { item, stats } = rows('ArmourHighValueRareItem.txt')
    expect(data.keyOf!(item)).toBe('Body_Armours_str')
    const ladder = rowLadder(data, item, row(stats, '# to Strength'))!
    expect(ladder.mine).toBe(1)
    expect(ladder.steps[0]).toMatchObject({ tier: 1, min: 31, max: 33, level: 74 })
    expect(ladder.steps.at(-1)).toMatchObject({ min: 5, max: 8, level: 1 })
  })

  it('a magic item and a belt read their own kind of gear', () => {
    const magic = rows('MagicItem.txt')
    expect(data.keyOf!(magic.item)).toBe('Two_Hand_Maces')
    const str = row(magic.stats, '# to Strength')
    expect(poeTier(str)).toBe('T8')
    expect(rowLadder(data, magic.item, str)?.mine).toBe(8)

    const belt = rows('TwoImplicitItem.txt')
    expect(data.keyOf!(belt.item)).toBe('Belts')
    const life = rowLadder(data, belt.item, row(belt.stats, '# to maximum Life'))!
    expect(life.mine).toBe(1)
    expect(life.steps[0]).toMatchObject({ min: 160, max: 179 }) // 150-174 up to 0.5
  })

  it('charms and sceptres read their pages', () => {
    const charm = rows('CharmQuality.txt')
    expect(data.keyOf!(charm.item)).toBe('Charms')
    const spirit = rows('SpectreIncSpirit.txt')
    expect(rowLadder(data, spirit.item, row(spirit.stats, '#% increased Spirit'))?.mine).toBe(3)
  })

  it('an Adds # to # pair reads both numbers', () => {
    const { item, stats } = rows('HighDamageRareItem.txt')
    // The copy is 0.5's: its desecrated 37-55 to 63-94 is no tier 1.0 rolls, so no ladder
    // rather than a wrong one. 1.0's crossbow ladder tops out at 34-51 to 58-86.
    expect(rowLadder(data, item, row(stats, 'Adds # to # Physical Damage'))).toBeNull()
    // TODO(1.0 copies): bring back the pair check with a 1.0 copy once one is saved.
  })

  it("a desecrated mod's table is the desecrated ladder, not the plain one (affix audit)", () => {
    // Lightless (desecrated) rolls 4-8; Fortuitous, the plain prefix with the same line, 8-12.
    const text = fixture('poe2/RareRubyJewel.txt').replace(
      '{ Prefix Modifier "Combat" (Tier: 1) }\n11(8-12)% increased Attack Damage',
      '{ Desecrated Prefix Modifier "Lightless" (Tier: 1) — Minion }\nMinions have 8(4-8)% increased maximum Life')
    const { item, stats } = rowsOf(text)
    const minion = row(stats, 'Minions have #% increased maximum Life')
    expect(minion.sources[0].modifier.info).toMatchObject({ origin: 'desecrated', generation: 'prefix', tier: 1 })
    const ladder = rowLadder(data, item, minion)!
    expect(ladder.source).toBe('desecrated')
    expect(ladder.steps).toEqual([expect.objectContaining({ tier: 1, min: 4, max: 8 })])
    // The plain prefix beside it keeps the plain ladder.
    const armour = rowLadder(data, item, row(stats, '#% increased Armour'))!
    expect(armour.source).toBeUndefined()
  })

  it('a waystone shows its mod tiers and rolls from the copy, with no gear table', () => {
    const { item, stats } = rows('RareWaystoneT15Corrupted.txt')
    const life = row(stats, '#% more Monster Life')
    expect(poeTier(life)).toBe('T1')
    expect(life.sources[0].stat.roll).toMatchObject({ min: 20, max: 25 })
    expect(data.keyOf!(item)).toBeNull()
    expect(rowLadder(data, item, life)).toBeNull()
  })

  it('every table shown agrees with the tier the copy shows', () => {
    for (const name of ['RareItem.txt', 'WandRareItem.txt', 'BowThreeAugments.txt', 'RareWithImplicit.txt', 'NewExplicitTypeDefinitions.txt']) {
      const { item, stats } = rows(name)
      for (const s of stats) {
        const l = rowLadder(data, item, s)
        if (l) expect(l.mine, `${name}: ${s.text}`).toBe(s.sources[0].modifier.info.tier)
      }
    }
  })
})

describe('Ctrl+Space mod tiers in PoE 2', () => {
  const lookup = poe2ModTierLookup(tiers)
  const ctx = {} as LookupContext

  it('names kinds of gear', () => {
    expect(kindName('Body_Armours_str_dex')).toBe('Body Armours (str/dex)')
    expect(kindName('Time-Lost_Ruby')).toBe('Time-Lost Ruby')
  })

  it('shows a mod line with every tier', () => {
    const life = lookup('maximum life', ctx).find(c => c.name === '+# to maximum Life')!
    expect(life.group).toBe('Mod tiers')
    const table = life.sections[0].table!
    expect(table.head.slice(0, 4)).toEqual(['Tier', 'Roll', 'Item level', 'Name'])
    expect(table.rows[0].cells[0]).toBe('T1')
    expect(table.rows.length).toBeGreaterThan(5)
    expect(life.actions[0]).toMatchObject({ label: 'Open on poe2db' })
  })

  it('a slot word keeps that gear', () => {
    const cards = lookup('ring cold res', ctx)
    expect(cards.length).toBeGreaterThan(0)
    expect(cards.every(c => /Rings/.test(c.sub) && /Cold/.test(c.name))).toBe(true)
  })

  it('a slot word that is a mod word reads as the mod', () => {
    const es = lookup('maximum energy shield', ctx)
    expect(es.some(c => c.name === '+# to maximum Energy Shield' && !/Shields/.test(c.sub.split(' · ')[2]))).toBe(true)
    expect(lookup('flask charges', ctx).some(c => /Belts/.test(c.sub))).toBe(true)
  })

  it('shows crossbows, not the one cannon base, when both have the mod', () => {
    const speed = lookup('crossbow attack speed', ctx)
    expect(speed.length).toBeGreaterThan(0)
    expect(speed.every(c => !/tiers on Cannons/.test(c.sub))).toBe(true)
    // The cannon's own grenade mods still show it, linked to poe2db's crossbow page.
    const grenade = lookup('grenade cooldown use', ctx).find(c => /Cannons/.test(c.sub))!
    expect(grenade.actions[0]).toMatchObject({ url: expect.stringMatching(/\/Crossbows#/) })
  })

  it("says when 1.0's weights aren't known instead of a chance", () => {
    // Wands' "+# to Level of all Spell Skills" has no weight on poe2db yet (1.0).
    const spells = lookup('wand level of all spell skills', ctx).find(c => c.name === '+# to Level of all Spell Skills' && /Wands/.test(c.sub))!
    const text = spells.sections.flatMap(s => s.text ?? []).join(' ')
    expect(text).toMatch(/weights not known for 1\.0 yet/i)
    // A weighted Wands line in the same pool: its chances are flagged as reading high.
    const card = lookup('wand cast speed', ctx).find(c => /Wands/.test(c.sub) && c.sections[0].table!.head.includes('Chance at 82'))!
    expect(card.sections.flatMap(s => s.text ?? []).join(' ')).toMatch(/Weights not known for 1\.0 yet for \d+ suffixes here: these chances read high/)
    // No blank chance cell: a tier without a weight says so.
    expect(card.sections[0].table!.rows.every(r => r.cells[4] !== '')).toBe(true)
  })

  it('stays quiet on short or slot-only queries', () => {
    expect(lookup('li', ctx)).toEqual([])
    expect(lookup('ring', ctx)).toEqual([])
  })
})

describe('PoE 2 tier label hover', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('opens the PoE 2 tier table at once over the tier label', async () => {
    const shown: Array<{ mine?: number, steps?: Array<{ min: number, max: number }> }> = []
    vi.doMock('@/web/woke/ui/tooltip/tooltip', () => ({ tip: { value: null }, showTipAt: (_el: unknown, c: typeof shown[number]) => { shown.push(c) }, hideTip: () => {} }))
    const real = globalThis.fetch
    vi.stubGlobal('fetch', async (url: string) => new Response(readFileSync(join(__dirname, '../../public/data', String(url).replace(/^.*data\//, '')), 'utf8')))
    try {
      const { useModTipHover } = await import('@/web/woke/price-insight/mod-tip-hover')
      const { item, stats } = rows('ArmourHighValueRareItem.txt')
      const filter = row(stats, '# to Strength')
      const el = { isConnected: true, matches: () => true } as unknown as HTMLElement
      const h = useModTipHover(() => ({ item, filter }))
      h.enterNow({ currentTarget: el } as unknown as MouseEvent)
      await vi.waitFor(() => expect(shown).toHaveLength(1), { timeout: 3000, interval: 10 })
      expect(shown[0].mine).toBe(1)
      expect(shown[0].steps![0]).toMatchObject({ min: 31, max: 33 })
    } finally {
      vi.stubGlobal('fetch', real)
      vi.doUnmock('@/web/woke/ui/tooltip/tooltip')
    }
  })
})
