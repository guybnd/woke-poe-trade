// poe.ninja's PoE 2 prices as PoE 1's dense text (background/poe2/ninja.ts),
// with lines from our own daily record (background/poe2/price-days.ts).
// Fixtures: real replies, saved 2026-11-30 and 2026-12-01 (testing/fixtures/poe2-ninja;
// the item ones cut to a few rows and the fields we read).
import { describe, it, expect } from 'vitest'
import { fixture } from '../helpers/game-data'
import {
  denseBlock, exchangeBlock, exchangeUrl, itemRows, itemUrl, loadPoe2Overviews, POE2_EXCHANGE_TYPES, POE2_ITEM_TYPES,
  type DaysStore
} from '@/web/background/poe2/ninja'
import { graphOf, judgedDays, recordDay, emptyDays, DAYS_KEPT, type PriceDays } from '@/web/background/poe2/price-days'
import { feedDays, graphGaps, pricedOnlyToday } from '@/web/woke/market/parse'
import { judgedGraph } from '@/web/woke/market/past'
import { graphChaos } from '@/web/woke/shared/price-trust'
import { namespaceForType, slugForType } from '@/web/woke/market/types'

const reply = (name: string) => JSON.parse(fixture(`poe2-ninja/${name}.json`))
const row = (block: string, name: string, variant?: string) => {
  const at = block.indexOf(JSON.stringify({ name, variant, chaos: 0 }).replace(':0}', ':'))
  return at === -1 ? null : JSON.parse(block.slice(at, block.indexOf('}', at) + 1)) as { chaos: number, variant?: string, graph: Array<number | null>, judged: number[] }
}
const DAY = 24 * 60 * 60 * 1000
const T0 = Date.UTC(2026, 11, 1, 12)

function memoryStore (): DaysStore & { saved: Map<string, PriceDays> } {
  const saved = new Map<string, PriceDays>()
  return { saved, load: l => saved.get(l) ?? null, save: (l, d) => { saved.set(l, JSON.parse(JSON.stringify(d))) } }
}

// Answers the categories in `replies` (by poe.ninja type), fails the rest.
function server (replies: Record<string, string>, asked: string[] = []) {
  return async (url: string) => {
    asked.push(url)
    const type = new URL(`https://${url}`).searchParams.get('type')!
    const file = replies[type]
    return file ? new Response(fixture(`poe2-ninja/${file}.json`)) : new Response('nope', { status: 503 })
  }
}

describe('PoE 2 exchange prices', () => {
  it('prices currency in Chaos Orbs, with the Divine Orb at its rate', () => {
    const data = reply('Currency')
    const block = exchangeBlock('Currency', data)!
    expect(block.startsWith('{"type":"Currency","lines":[')).toBe(true)
    const chaosPerDivine = data.core.rates.chaos as number
    expect(row(block, 'Divine Orb')!.chaos).toBeCloseTo(chaosPerDivine, 3)
    expect(row(block, 'Chaos Orb')!.chaos).toBeCloseTo(1, 1)
    // An Exalted Orb is worth less than a Chaos Orb in PoE 2.
    expect(row(block, 'Exalted Orb')!.chaos).toBeLessThan(1)
    expect(block.match(/"name":"Divine Orb"/g)!.length).toBe(1)
  })

  it('reads a category with a name for every row', () => {
    const block = exchangeBlock('Runes', reply('Runes'))!
    const lines = JSON.parse(block).lines as Array<{ name: string, chaos: number }>
    expect(lines.length).toBeGreaterThan(20)
    expect(lines.every(l => l.name && l.chaos > 0)).toBe(true)
  })

  it('drops a reply that isn\'t priced in divines', () => {
    expect(exchangeBlock('Runes', { core: { rates: { chaos: 10 }, primary: 'exalted' }, items: [], lines: [] })).toBeNull()
    expect(exchangeBlock('Runes', {})).toBeNull()
  })
})

describe('PoE 2 unique and item prices', () => {
  it('files a unique under its base, as PoE 1\'s rows are', () => {
    const rows = itemRows('UniqueAccessory', reply('UniqueAccessories'))!
    const chaosPerDivine = reply('UniqueAccessories').core.rates.chaos as number
    const mageblood = rows.find(r => r.name === 'Mageblood')!
    expect(mageblood.variant).toBe('Utility Belt')
    expect(mageblood.chaos).toBeCloseTo(244.5 * chaosPerDivine, 1)
    expect(namespaceForType('UniqueAccessory')).toBe('UNIQUE')
  })

  it('keeps each base of a unique apart (PoE 2\'s Runeforged bases)', () => {
    const rows = itemRows('UniqueWeapon', reply('UniqueWeapons'))!.filter(r => r.name === "Hysseg's Claw")
    expect(rows.map(r => r.variant).sort()).toEqual(['Familial Talisman', 'Runeforged Familial Talisman', 'Runemastered Familial Talisman'])
  })

  it('puts a unique\'s plain base first, so its name alone never reads a runic copy\'s price', () => {
    // A lookup by name takes the block's first row (Constricting Command's
    // hover showed a Runemastered Viper Cap's price).
    const block = denseBlock('UniqueWeapon', itemRows('UniqueWeapon', reply('UniqueWeapons'))!)
    const at = block.indexOf('{"name":"Hysseg\'s Claw"')
    expect(JSON.parse(block.slice(at, block.indexOf('}', at) + 1)).variant).toBe('Familial Talisman')
    const rows = itemRows('UniqueArmour', {
      core: { rates: { chaos: 8 }, primary: 'exalted' },
      lines: [
        { name: 'Constricting Command', baseType: 'Runemastered Viper Cap', primaryValue: 5.3, listingCount: 4 },
        { name: 'Constricting Command', baseType: 'Viper Cap', primaryValue: 23.7, listingCount: 30 }
      ]
    } as never)!
    expect(rows.map(r => r.variant)).toEqual(['Viper Cap', 'Runemastered Viper Cap'])
  })

  it('a flask by name alone, a Sanctum relic as "Relic"', () => {
    expect(itemRows('UniqueFlask', reply('UniqueFlasks'))![0]).not.toHaveProperty('variant')
    expect(itemRows('UniqueSanctumRelic', reply('UniqueSanctumRelics'))![0].variant).toBe('Relic')
  })

  it('leaves out a price from one or two listings, and a row split by its own variant', () => {
    const core = { rates: { chaos: 8 }, primary: 'divine' }
    const rows = itemRows('UniqueWeapon', {
      core,
      lines: [
        { name: 'Redbeak', baseType: 'Shortsword', primaryValue: 5601, listingCount: 2 },
        { name: 'Foo', baseType: 'Bow', variant: 'Foulborn', primaryValue: 90, listingCount: 50 },
        { name: 'Foo', baseType: 'Bow', primaryValue: 1, listingCount: 50 }
      ]
    })
    expect(rows).toEqual([{ name: 'Foo', variant: 'Bow', chaos: 8, list: 50 }])
  })

  it('names every item category with a slug and a namespace', () => {
    for (const type of Object.values(POE2_ITEM_TYPES)) {
      expect(slugForType(type)).toMatch(/^[a-z-]+s$/)
      expect(namespaceForType(type)).toBe('UNIQUE')
    }
    expect(itemUrl('Runes of Aldur', 'UniqueWeapons')).toBe('poe.ninja/poe2/api/economy/stash/current/item/overview?league=Runes%20of%20Aldur&type=UniqueWeapons')
  })
})

describe('loading every PoE 2 category', () => {
  it('asks every category and keeps the ones that answer, side by side', async () => {
    const asked: string[] = []
    const blob = await loadPoe2Overviews('Forbidden Rites', server({ Currency: 'Currency', Runes: 'Runes', UniqueAccessories: 'UniqueAccessories' }, asked), memoryStore(), T0)
    expect(asked.length).toBe(POE2_EXCHANGE_TYPES.length + Object.keys(POE2_ITEM_TYPES).length)
    expect(asked[0]).toBe(exchangeUrl('Forbidden Rites', 'Currency'))
    expect(asked[0]).toBe('poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Currency')
    const parsed = JSON.parse(blob)
    expect(parsed.overviews.map((o: { type: string }) => o.type)).toEqual(['Currency', 'Runes', 'UniqueAccessory'])
    // PoE 1's lookup text: {"name":..,"variant":..,"chaos":
    expect(row(blob, 'Mageblood', 'Utility Belt')!.chaos).toBeGreaterThan(1000)
  })

  it('throws when nothing loads, so the last prices stay', async () => {
    await expect(loadPoe2Overviews('Standard', async () => new Response('', { status: 500 }), memoryStore(), T0)).rejects.toThrow()
  })

  // The divine rate came only from the Currency reply: when that one failed
  // and the rest answered, every listing in divines lost its price.
  it('the Divine and Exalted Orb come from another reply\'s rates when Currency fails', async () => {
    const blob = await loadPoe2Overviews('NoCurrency', server({ Runes: 'Runes' }), memoryStore(), T0)
    expect(JSON.parse(blob).overviews.map((o: { type: string }) => o.type)).toEqual(['Runes', 'Currency'])
    // Runes.json: 14.05 chaos and 404.3 exalts per divine.
    expect(row(blob, 'Divine Orb')!.chaos).toBe(14.05)
    expect(row(blob, 'Exalted Orb')!.chaos).toBeCloseTo(14.05 / 404.3, 6)
  })

  it('the Currency reply\'s own Divine Orb row wins', async () => {
    const blob = await loadPoe2Overviews('WithCurrency', server({ Currency: 'Currency', Runes: 'Runes' }), memoryStore(), T0)
    expect(JSON.parse(blob).overviews.map((o: { type: string }) => o.type)).toEqual(['Currency', 'Runes'])
  })

  it('a category that fails keeps its last good prices', async () => {
    const store = memoryStore()
    await loadPoe2Overviews('Keep', server({ Currency: 'Currency' }), store, T0)
    const blob = await loadPoe2Overviews('Keep', server({ Runes: 'Runes' }), store, T0)
    expect(JSON.parse(blob).overviews.map((o: { type: string }) => o.type)).toEqual(['Currency', 'Runes'])
  })
})

describe('PoE 2 price lines from our own record', () => {
  // Net worth and the price check read PoE 2 lines with 7 days (no feed-wide
  // count in PoE 2), so each check below uses the default.
  it('a first load is a steady line, not a thin market or a one-day price', async () => {
    const blob = await loadPoe2Overviews('Day1', server({ Currency: 'Currency', UniqueAccessories: 'UniqueAccessories' }), memoryStore(), T0)
    const chunks = JSON.parse(blob).overviews.map((o: { type: string }) => ({ ns: 'ITEM', url: slugForType(o.type), lines: JSON.stringify(o) }))
    expect(feedDays(chunks)).toBe(7)
    // Shown: one price, today's. Judged: as if it had always been there.
    const r = row(blob, 'Mageblood', 'Utility Belt')!
    expect([r.graph, r.judged]).toEqual([[null, null, null, null, null, null, 0], [1, 1, 1, 1, 1, 1, 1]])
    const g = judgedGraph(r)
    expect(g).toEqual([0, 0, 0, 0, 0, 0, 0])
    expect(graphGaps(g)).toBe(0)
    expect(pricedOnlyToday(g)).toBe(false)
  })

  it('a row that turns up after the record started is priced only today', () => {
    let d = emptyDays()
    d = recordDay(d, T0, new Map([['old', 5]]))
    d = recordDay(d, T0 + DAY, new Map([['old', 5], ['new', 50]]))
    const g = graphOf(d, 'new', 50, T0 + DAY)
    expect(g).toEqual([null, null, null, null, null, null, 0])
    expect(judgedGraph({ graph: g, judged: judgedDays(d, 'new', T0 + DAY) })).toEqual(g)
    expect(pricedOnlyToday(g)).toBe(true)
    expect(graphGaps(g)).toBe(6)
  })

  it('days with prices fill the line; a day the item went unpriced is a gap', async () => {
    const store = memoryStore()
    const all = { Currency: 'Currency', UniqueAccessories: 'UniqueAccessories' }
    for (let d = 0; d < 5; d++) {
      // Day 2 and 3: the uniques page fails all day.
      await loadPoe2Overviews('Gaps', server(d === 2 || d === 3 ? { Currency: 'Currency' } : all), store, T0 + d * DAY)
    }
    const blob = await loadPoe2Overviews('Gaps', server(all), store, T0 + 4 * DAY + 60_000)
    expect(row(blob, 'Divine Orb')!.graph).toEqual([null, null, 0, 0, 0, 0, 0])
    const r = row(blob, 'Mageblood', 'Utility Belt')!
    expect(r.graph).toEqual([null, null, 0, 0, null, null, 0])
    expect(graphGaps(judgedGraph(r))).toBe(2)
  })

  it('a day the app wasn\'t run is no gap', async () => {
    const store = memoryStore()
    const all = { Currency: 'Currency', UniqueAccessories: 'UniqueAccessories' }
    await loadPoe2Overviews('Off', server(all), store, T0)
    const blob = await loadPoe2Overviews('Off', server(all), store, T0 + 3 * DAY)
    const r = row(blob, 'Mageblood', 'Utility Belt')!
    expect(r.graph).toEqual([null, null, null, 0, null, null, 0])
    expect(judgedGraph(r)).toEqual([0, 0, 0, 0, 0, 0, 0])
    expect(store.saved.get('Off')!.days).toEqual(['2026-12-01', '2026-12-04'])
  })

  it('is judged by the last 7 days the app ran, however long ago', () => {
    const run = (agos: number[], priced: number[]) => {
      let d = emptyDays()
      for (const ago of agos) d = recordDay(d, T0 - ago * DAY, new Map([['other', 1], ...(priced.includes(ago) ? [['k', 5] as [string, number]] : [])]))
      return graphGaps(judgedGraph({ judged: judgedDays(d, 'k', T0) }))
    }
    // One day missed after a week off isn't thin, nor one every other day.
    expect(run([8, 1, 0], [8, 0])).toBe(1)
    expect(run([12, 10, 8, 6, 4, 2, 0], [12, 10, 8, 4, 2, 0])).toBe(1)
    expect(run([12, 10, 8, 6, 4, 2, 0], [6, 2, 0])).toBe(4)
    expect(run([9, 8, 0], [0])).toBe(6)
  })

  it('the line is % change from the first day, as poe.ninja\'s is', () => {
    let d = emptyDays()
    d = recordDay(d, T0, new Map([['k', 10]]))
    d = recordDay(d, T0 + DAY, new Map([['k', 15]]))
    const g = graphOf(d, 'k', 20, T0 + DAY)
    expect(g).toEqual([null, null, null, null, null, 0, 100])
    expect(graphChaos(20, g)).toEqual([null, null, null, null, null, 10, 20])
  })

  it('keeps the last 7 days, the same day\'s later price wins, and dead rows go', () => {
    let d = emptyDays()
    for (let i = 0; i < 10; i++) d = recordDay(d, T0 + i * DAY, new Map(i === 0 ? [['old', 1], ['k', 1]] : [['k', i + 1]]))
    d = recordDay(d, T0 + 9 * DAY + 1000, new Map([['k', 99]]))
    expect(d.days.length).toBe(DAYS_KEPT)
    expect(d.days[6]).toBe('2026-12-10')
    expect(d.prices.k).toEqual([4, 5, 6, 7, 8, 9, 99])
    expect(d.prices).not.toHaveProperty('old')
  })

  it('a broken record starts over; a clock set back writes into the last day', () => {
    expect(recordDay({ days: 'x' }, T0, new Map([['k', 1]])).days).toEqual(['2026-12-01'])
    expect(recordDay({ days: ['2026-12-01'], prices: { k: [1, 2] } }, T0, new Map([['k', 3]])).prices).toEqual({ k: [3] })
    const d = recordDay(recordDay(emptyDays(), T0, new Map([['k', 1]])), T0 - DAY, new Map([['k', 2]]))
    expect(d).toEqual({ days: ['2026-12-01'], prices: { k: [2] } })
  })
})
