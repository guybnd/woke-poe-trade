// Guy's price check of Crimson Leather (PoE 2 1.0, 2026-12-12) showed only the
// bulk sellers: poe.ninja files 1.0's Forgemarks & Bloodmarks in a category we
// didn't ask for then, so the item had no poe.ninja price, and with none the price
// check skips its currency view (poe.ninja card, chart, held search). The trade
// site's exchange groups now name the categories (poe2/exchange-groups.ts). The whole
// path a price check takes, on a real copy of the item: its row, Prices.ts's
// lookup, and the hold that shows poe.ninja's card instead of searching.
// Patch 1.0.1 (2026-12-17) renamed it Sanguar Thread; poe.ninja's reply (the
// fixture, as on 1.0's first day) still names it Crimson Leather, so the row is
// priced under the game's new name (poe2/ninja.ts NINJA_RENAMED).
// PoE 1: a currency still prices from its one dense overview, no PoE 2 asks.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import { nextTick, shallowRef } from 'vue'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

const asked: string[] = []
vi.mock('@/web/background/IPC', () => ({
  Host: {
    proxy: async (url: string) => {
      asked.push(url)
      if (url.startsWith('poe.ninja/poe1/')) return new Response('{"currencyOverviews":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":180,"graph":[]}]}],"itemOverviews":[]}')
      if (url.includes('type=Forgemarks')) return new Response(fixture('poe2-ninja/Forgemarks.json'))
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

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { exactDetailsId } from '@/web/price-check/trends/getDetailsId'
import { holdBulkSearch } from '@/web/woke/price-insight/ninja-first'
import { tradeTag } from '@/web/price-check/trade/common'
/* eslint-enable import-x/first */

async function settle () {
  for (let i = 0; i < 20; i++) { await Promise.resolve(); await nextTick() }
  await new Promise(resolve => setTimeout(resolve, 0))
}

async function freshPrices (game: 'poe1' | 'poe2') {
  vi.resetModules()
  // Prices.ts reads the game from its own (fresh) copy of the data module.
  ;(await import('@/assets/data')).useGameData(game)
  const { usePoeninja } = await import('@/web/background/Prices')
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  // PoE 2's loader is a dynamic import: give it time to load.
  await vi.waitFor(() => { if (ninja.updatedAt.value == null) throw new Error('prices not loaded') }, { timeout: 10_000, interval: 20 })
  await settle()
  return ninja
}

describe('PoE 2: Sanguar Thread (was Crimson Leather) gets the currency view', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  it('a real copy reads as an exchange item with a poe.ninja price, so the card shows', async () => {
    const item = parseItem(fixture('poe2/SanguarThread.txt'))
    expect(item.info.refName).toBe('Sanguar Thread')
    expect(tradeTag(item)).toBe('crimson-leather')
    const q = exactDetailsId(item)!
    expect(q).toEqual({ ns: 'ITEM', name: 'Sanguar Thread', variant: undefined })

    asked.length = 0
    const ninja = await freshPrices('poe2')
    expect(asked.some(u => u.includes('type=Forgemarks'))).toBe(true)
    const price = ninja.findPriceByQuery(q)
    // 0.4486 exalts at 0.4506 chaos an exalt (the real reply, 1.0's first day).
    expect(price?.chaos).toBeCloseTo(0.4486 * 0.4506, 3)
    // poe.ninja's own page for it, as PoE 1's currency rows link.
    expect(price?.url).toContain('/poe2/economy/')
    // poe.ninja's page keeps the old id while it keeps the old name.
    expect(price?.url).toContain('/forgemarks/crimson-leather')
    // The price check holds the bulk search and shows poe.ninja's card.
    expect(holdBulkSearch({ api: 'bulk', enabled: true, live: false, chaos: price?.chaos ?? null })).toBe(true)
  })
})

describe('PoE 1: a currency prices as before', () => {
  it('one dense overview, none of PoE 2\'s categories', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    const item = parseItem(fixture('items/currency-divine.txt'))
    const q = exactDetailsId(item)!
    asked.length = 0
    const ninja = await freshPrices('poe1')
    expect(asked).toHaveLength(1)
    expect(asked[0]).toMatch(/^poe\.ninja\/poe1\/api\/economy\/current\/dense\/overviews/)
    expect(ninja.findPriceByQuery(q)?.chaos).toBe(180)
  })
})
