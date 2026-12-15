// Alt+F on an unidentified PoE 2 unique lists what it can be, each with its
// poe.ninja price (poe2/Loot2Card.vue, card2.ts uniquePrice2). The price was
// read with findPriceByName, which only finds rows with a variant: a unique
// flask (poe.ninja lists it by name alone) read as unpriced. Bug hunt
// follow-up to WOKEPOET-1009. Prices load through usePoeninja from rows made
// by poe2/ninja.ts itemRows, as poe.ninja's replies are; PoE 1's real reply
// is loaded too, to show its uniques read as before.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, vi, afterAll } from 'vitest'
import { nextTick, shallowRef } from 'vue'

const state = { poe2: true, blob: '' }
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => state.poe2 }))
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response(state.blob) } }))
vi.mock('@/web/background/Leagues', () => ({
  useLeagues: () => ({
    selected: shallowRef({ id: 'Mirage', isPopular: true, realm: 'pc-ggg' }),
    selectedId: shallowRef('Mirage')
  })
}))
vi.mock('@/web/background/poe2/ninja', async (orig) => ({ ...await orig<object>(), loadPoe2Overviews: async () => state.blob }))

const { usePoeninja } = await import('@/web/background/Prices')
const { denseBlock, itemRows } = await import('@/web/background/poe2/ninja')
const { canBe2, uniquePrice2 } = await import('@/web/woke/loot-filter/poe2/card2')

afterAll(() => { vi.restoreAllMocks() })

const FIXTURES = path.join(__dirname, '../../../../testing/fixtures/http/poe.ninja')
let clock = Date.UTC(2026, 11, 15, 10)
vi.spyOn(Date, 'now').mockImplementation(() => clock)
async function load (blob: string, poe2: boolean) {
  state.blob = blob
  state.poe2 = poe2
  clock += 32 * 60_000
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  for (let i = 0; i < 10; i++) {
    await Promise.resolve()
    await nextTick()
  }
  await new Promise(resolve => setTimeout(resolve, 0))
  return ninja
}

describe('Alt+F: what an unidentified unique can be, priced', () => {
  it('PoE 2: a unique flask (no variant on poe.ninja) gets its price', async () => {
    // The real 1.0 Breach reply's rates: 1 of poe.ninja's unit (exalts) in chaos.
    const core = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2/1.0-breach.json'), 'utf8')).core
    const flasks = itemRows('UniqueFlask', { core, lines: [{ name: 'Olroth\'s Resolve', baseType: 'Ultimate Life Flask', primaryValue: 90, listingCount: 12 }] })!
    const caps = itemRows('UniqueArmour', {
      core,
      lines: [
        { name: 'Constricting Command', baseType: 'Runemastered Viper Cap', primaryValue: 5.3, listingCount: 6 },
        { name: 'Constricting Command', baseType: 'Viper Cap', primaryValue: 24, listingCount: 40 }
      ]
    })!
    const ninja = await load(`{"overviews":[${denseBlock('UniqueFlask', flasks)},${denseBlock('UniqueArmour', caps)}]}`, true)
    const flask = flasks[0].chaos
    expect(flask).toBeGreaterThan(0)
    const rows = canBe2(['Olroth\'s Resolve', 'Not Priced'], uniquePrice2('Ultimate Life Flask', ninja))
    expect(rows).toEqual([{ name: 'Olroth\'s Resolve', chaos: flask }, { name: 'Not Priced', chaos: null }])
    // A unique on a base: that base's row, never the Runemastered copy.
    const viper = caps.find(r => r.variant === 'Viper Cap')!.chaos
    expect(uniquePrice2('Viper Cap', ninja)('Constricting Command')).toBe(viper)
  })

  it('PoE 1: uniques read as before, by base and by name', async () => {
    const ninja = await load(fs.readFileSync(path.join(FIXTURES, 'poe1/api/economy/current/dense/overviews.json'), 'utf8'), false)
    expect(uniquePrice2('Formless Ring', ninja)('Lost Unity')).toBe(ninja.findPriceByName('UNIQUE', 'Lost Unity')?.chaos)
    expect(uniquePrice2('Formless Ring', ninja)('Lost Unity')).toBe(900)
    expect(uniquePrice2('Leather Belt', ninja)('Headhunter')).toBe(9000)
  })
})
