// The tier table on every mod row of a Manifold Ring (Guy, 2026-12-01): an
// "Adds # to #" pair, an unveiled hybrid, a bench craft, and prefixes raised
// 70% by the ring's magnitude implicit and quality.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadGameData, parseItem } from '../helpers/game-data'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import type { ModTip } from '@/web/woke/ui/tooltip/tooltip'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}'), onEvent: () => {}, sendEvent: () => {} } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({}), saveConfig: () => {}, saveConfigQuietly: () => {}, poeWebApi: () => 'www.pathofexile.com' }))

const file = (name: string) => readFileSync(join(__dirname, '../../public/data', name), 'utf8')

const RING = `Item Class: Rings
Rarity: Rare
Death Loop
Manifold Ring
--------
Quality (Prefix Modifiers): +20% (augmented)
--------
Requirements:
Level: 64
--------
Item Level: 85
--------
{ Implicit Modifier }
+1 Prefix Modifier allowed
-2 Suffix Modifiers allowed
Implicit Modifiers Cannot Be Changed — Unscalable Value
50% increased Prefix Modifier magnitudes — Unscalable Value
--------
{ Prefix Modifier "Arcing" (Tier: 4) — Damage, Elemental, Lightning, Attack  — 70% Increased }
Adds 2(1-4) to 41(40-43) Lightning Damage to Attacks
{ Prefix Modifier "Virile" (Tier: 1) — Life  — 70% Increased }
+107(100-114) to maximum Life
{ Prefix Modifier "Chosen" (Tier: 1) — Mana  — 70% Increased }
+51(51-55) to maximum Mana
8(7-8)% of Damage taken Recouped as Mana
(Only Damage from Hits can be Recouped, over 4 seconds following the Hit)
{ Master Crafted Prefix Modifier "Upgraded" — Mana  — 70% Increased }
Non-Channelling Skills have -7(-7--6) to Total Mana Cost
{ Suffix Modifier "of Bameth" (Tier: 1) — Chaos, Resistance }
+33(31-35)% to Chaos Resistance
`

describe('Manifold Ring tier tables', () => {
  const real = globalThis.fetch
  let rows: StatFilter[]
  let tipOf: (text: string) => Promise<ModTip | null>
  let item: ReturnType<typeof parseItem>
  beforeAll(async () => {
    await loadGameData()
    vi.stubGlobal('fetch', async (url: string) => new Response(file(String(url).replace(/^.*data\//, ''))))
    item = parseItem(RING)
    rows = initUiModFilters(item, { searchStatRange: 10 }).filter((f): f is StatFilter => !f.group)
    const { modTipFor } = await import('@/web/woke/price-insight/mod-tip')
    tipOf = async (text) => {
      const f = rows.find(r => r.sources.length === 1 && r.sources[0].stat.translation.string === text)
      if (!f) throw new Error(`no row ${text}: ${rows.map(r => r.text).join(' | ')}`)
      return await modTipFor(item, f)
    }
  })
  afterAll(() => { vi.stubGlobal('fetch', real) })

  it('an Adds # to # pair lists both ranges per tier, its own lit', async () => {
    const tip = (await tipOf('Adds # to # Lightning Damage to Attacks'))!
    expect(tip.title).toBe('Adds 2 to 41 Lightning Damage to Attacks')
    expect(tip.mine).toBe(4)
    expect(tip.steps[3]).toMatchObject({ text: '1–4 to 40–43', level: 44 })
    // The line's own order, even where the low number is fixed.
    expect(tip.steps.find(s => s.level === 13)?.text).toBe('1 to 14–15')
  })

  it("an unveiled hybrid shows Jun's tier of each line", async () => {
    const mana = (await tipOf('# to maximum Mana'))!
    expect(mana.sub).toBe('Unveiled · Prefix · Ring')
    expect(mana.steps).toEqual([{ tier: 1, min: 51, max: 55, level: 60 }])
    expect(mana.mine).toBe(1)
    const recoup = (await tipOf('#% of Damage taken Recouped as Mana'))!
    expect(recoup.steps[0]).toMatchObject({ min: 7, max: 8 })
  })

  it("a bench craft lists the bench's tiers on this class", async () => {
    const tip = (await tipOf('Non-Channelling Skills have # to Total Mana Cost'))!
    expect(tip.sub).toBe('Crafted · Ring')
    expect(tip.steps.map(s => [s.min, s.max])).toEqual([[6, 7], [5, 5], [4, 4]])
    expect(tip.mine).toBe(1)
  })

  it('a raised prefix says what its tier reads on this item', async () => {
    const life = (await tipOf('# to maximum Life'))!
    expect(life.mine).toBe(1)
    expect(life.steps[0]).toMatchObject({ min: 100, max: 114 })
    expect(life.raised).toBe('Raised 70% on this item: 170–193')
    const chaos = (await tipOf('#% to Chaos Resistance'))!
    expect(chaos.mine).toBe(1)
    expect(chaos.raised).toBeUndefined()
  })

  // Every copy at the tier, raised or not (pseudo-split.test.ts's catalysed belt).
  it('Min from tier stays the tier as rolled', async () => {
    const { boundAt } = await import('@/web/woke/price-insight/pseudo-split')
    const life = rows.find(r => r.sources.length === 1 && r.sources[0].stat.translation.string === '# to maximum Life')!
    expect(boundAt(life, 100, 114)).toBe(100)
    const chaos = rows.find(r => r.sources.length === 1 && r.sources[0].stat.translation.string === '#% to Chaos Resistance')!
    expect(boundAt(chaos, 31, 35)).toBe(31)
  })

  it("a mod the tier list doesn't know still shows the copy's own range", async () => {
    // Tier 6 at 100-114: newer than the data, which has 100-114 as T1.
    const odd = parseItem(RING.replace('"Virile" (Tier: 1)', '"Virile" (Tier: 6)'))
    const f = initUiModFilters(odd, { searchStatRange: 10 }).filter((x): x is StatFilter => !x.group)
      .find(r => r.sources.length === 1 && r.sources[0].stat.translation.string === '# to maximum Life')!
    const { modTipFor } = await import('@/web/woke/price-insight/mod-tip')
    const tip = (await modTipFor(odd, f))!
    expect(tip.steps).toEqual([{ tier: 6, min: 100, max: 114, text: undefined }])
    expect(tip.mine).toBe(6)
    expect(tip.note).toMatch(/tier list doesn't have this mod/)
  })
})

describe('plain mods keep their own tiers', () => {
  it("two ordinary lines don't read as one of Jun's hybrids", async () => {
    const data = JSON.parse(file('mod-tiers.json'))
    const { tiersOfMods } = await import('@/web/woke/ui/tooltip/mod-tiers')
    const [armour, life] = tiersOfMods(data, 'Helmets_str', ['25% increased Armour', '+20 to maximum Life'])
    expect(armour?.ranges).toEqual([[15, 26]])
    expect(life?.ranges).toEqual([[10, 24]])
  })
})
