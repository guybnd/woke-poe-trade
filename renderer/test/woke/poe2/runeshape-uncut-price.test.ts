// Guy's Runeshape scan (PoE 2, 2026-12-18) showed no price on "1x Uncut Skill
// Gem (Level 19)": the read's key drops the level, the Combinations table keeps
// it ("Uncut Skill Gem (Level 19)"), so the reward was never named and its chip
// never drawn. poe.ninja prices uncut gems by that same leveled name
// (UncutGems), so naming the reward as the table does prices it. The whole path:
// the row text as read, rewardOf, and the poe.ninja lookup the chip makes.
// PoE 1: Runeshape is PoE 2 only; a PoE 1 currency still prices as before.
import { describe, it, expect, afterAll, vi } from 'vitest'
import { nextTick, shallowRef } from 'vue'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { fixture } from '../../helpers/game-data'

// A cut-down UncutGems reply in poe.ninja's PoE 2 shape (core from the Runes fixture).
const RUNES = JSON.parse(fixture('poe2-ninja/Runes.json'))
const UNCUT = JSON.stringify({
  core: RUNES.core,
  lines: [
    { id: 'uncut-skill-gem-level-19', primaryValue: 0.05 },
    { id: 'uncut-skill-gem-level-20', primaryValue: 0.4 }
  ],
  items: [
    { id: 'uncut-skill-gem-level-19', name: 'Uncut Skill Gem (Level 19)', category: 'UncutGems', detailsId: 'uncut-skill-gem-level-19' },
    { id: 'uncut-skill-gem-level-20', name: 'Uncut Skill Gem (Level 20)', category: 'UncutGems', detailsId: 'uncut-skill-gem-level-20' }
  ]
})

vi.mock('@/web/background/IPC', () => ({
  Host: {
    proxy: async (url: string) => {
      if (url.startsWith('poe.ninja/poe1/')) return new Response('{"currencyOverviews":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":180,"graph":[]}]}],"itemOverviews":[]}')
      if (url.includes('type=UncutGems')) return new Response(UNCUT)
      if (url.includes('type=Currency')) return new Response(fixture('poe2-ninja/Currency.json'))
      return new Response('nope', { status: 503 })
    }
  }
}))
vi.mock('@/web/background/Leagues', () => ({
  useLeagues: () => ({
    selected: shallowRef({ id: 'Conquerors of Wraeclast', isPopular: true, realm: 'pc-ggg' }),
    selectedId: shallowRef('Conquerors of Wraeclast')
  })
}))
vi.mock('@/web/woke/market/hook', () => ({ emitWokePricesLoaded: () => {}, setWokeStandIns: () => {} }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

async function freshPrices (game: 'poe1' | 'poe2') {
  vi.resetModules()
  ;(await import('@/assets/data')).useGameData(game)
  const { usePoeninja } = await import('@/web/background/Prices')
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  await vi.waitFor(() => { if (ninja.updatedAt.value == null) throw new Error('prices not loaded') }, { timeout: 10_000, interval: 20 })
  for (let i = 0; i < 20; i++) { await Promise.resolve(); await nextTick() }
  return ninja
}

async function runes () {
  const r = await import('@/web/woke/runeshape/runes')
  r.setCombinations(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/runeshape-combinations.json'), 'utf8')))
  return r
}

describe('PoE 2: a leveled uncut gem reward gets its poe.ninja price', () => {
  afterAll(() => { Data.useGameData('poe1') })

  it('"1x Uncut Skill Gem (Level 19)" names the leveled gem, and poe.ninja prices it', async () => {
    const ninja = await freshPrices('poe2')
    const { rewardOf } = await runes()
    const r19 = rewardOf('1x Uncut Skill Gem (Level 19)')
    expect(r19).toEqual({ name: 'Uncut Skill Gem (Level 19)', quantity: 1 })
    const r20 = rewardOf('Uncut Skill Gem (Level 20)')
    expect(r20).toEqual({ name: 'Uncut Skill Gem (Level 20)', quantity: 1 })
    const p19 = ninja.findPriceByQuery({ ns: 'ITEM', name: r19!.name, variant: undefined })?.chaos
    const p20 = ninja.findPriceByQuery({ ns: 'ITEM', name: r20!.name, variant: undefined })?.chaos
    expect(p19).toBeGreaterThan(0)
    // Each level its own price: 0.4 / 0.05 divines.
    expect(p20! / p19!).toBeCloseTo(8, 5)
  })

  it('a misread gem still finds its level; a gem with no level read is not taken for one', async () => {
    const { rewardOf, lookupCombination } = await runes()
    expect(rewardOf('1x Uncut Skil Gem (Level 19)')).toEqual({ name: 'Uncut Skill Gem (Level 19)', quantity: 1 })
    // The table's level 19 row: Momentum, Fire, Electrocuting, Cold, Prismatic.
    expect(lookupCombination('1x Uncut Skill Gem (Level 19)', 5, 0)).toBe('momentum')
    expect(lookupCombination('1x Uncut Skill Gem (Level 19)', 5, 2)).toBe('electrocuting')
    // A level the table lacks isn't priced as another level or as the plain gem
    // (it matches levels 19 and 20 both, so no one name).
    expect(rewardOf('Uncut Skill Gem (Level 3)')).toBeNull()
  })
})

describe('PoE 1: a currency prices as before', () => {
  it('Divine Orb from the one dense overview', async () => {
    const ninja = await freshPrices('poe1')
    expect(ninja.findPriceByQuery({ ns: 'ITEM', name: 'Divine Orb', variant: undefined })?.chaos).toBe(180)
  })
})
