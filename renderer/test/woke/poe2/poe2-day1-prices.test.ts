// PoE 2 day-one prices: in a new PoE 2 league's first week, the last league's
// first-days prices (and NeverSink 2 tier estimates) stand in for what
// poe.ninja doesn't price yet, marked as estimates, and poe.ninja's own rows
// always win. PoE 1's prices are untouched.
import { describe, expect, it } from 'vitest'
import zlib from 'node:zlib'
import fs from 'node:fs'
import path from 'node:path'
import { fixture, FIXTURES } from '../../helpers/game-data'
import { loadPoe2Overviews, POE2_NOT_LIVE, POE2_EXCHANGE_TYPES, POE2_ITEM_TYPES, type DaysStore } from '@/web/background/poe2/ninja'
import { day1Applies2, day1Rows, DAY1_DAYS2, type Day1Table2 } from '@/web/background/poe2/day1'
import { POE2_LEAGUE_STARTS, poe2LeagueStart } from '@/web/background/poe2/league-dates'
import { poe2LeagueStart as fromFilter } from '@/web/woke/loot-filter/poe2/league-start2'
import { splitJsonBlob } from '@/web/background/price-blob'
import { ninjaDoubt } from '@/web/woke/shared/price-trust'
import { doubtText } from '@/web/woke/price-insight/ninja-trust'
import type { PriceDays } from '@/web/background/poe2/price-days'
import realTable from '../../../public/data/poe2/day1-prices.json'

const SCRIPT = '../../../../scripts/gen-poe2-day1-prices.mjs'
const LEAGUE = 'Conquerors of Wraeclast'
const START = POE2_LEAGUE_STARTS[LEAGUE]
const DAY = 86400e3

const table: Day1Table2 = {
  league: 'Forbidden Rites',
  made: '2026-12-11',
  divineChaos: 50,
  items: [
    ['Currency', 'Divine Orb', '', 1, 0],
    ['Currency', 'Exalted Orb', '', 0.02, 0],
    ['Runes', 'Greater Rune of Leadership', '', 0.5, 0],
    ['UniqueAccessory', 'Mageblood', 'Utility Belt', 400, 0],
    ['Currency', 'Brand New Orb', '', 0.1, 1]
  ]
}

function memoryStore (): DaysStore & { saved: Map<string, PriceDays> } {
  const saved = new Map<string, PriceDays>()
  return { saved, load: l => saved.get(l) ?? null, save: (l, d) => { saved.set(l, JSON.parse(JSON.stringify(d))) } }
}

// Answers the categories in `replies` (by poe.ninja type) from the real poe.ninja fixtures, fails the rest.
function server (replies: Record<string, string>) {
  return async (url: string) => {
    const type = new URL(`https://${url}`).searchParams.get('type')!
    const file = replies[type]
    return file ? new Response(fixture(`poe2-ninja/${file}.json`)) : new Response('', { status: 404 })
  }
}

function find (blob: string, name: string, variant?: string) {
  const db = splitJsonBlob(blob)
  const key = JSON.stringify({ name, variant, chaos: 0 }).replace(':0}', ':')
  for (const chunk of db) {
    const at = chunk.lines.indexOf(key)
    if (at !== -1) return { ...JSON.parse(chunk.lines.slice(at, chunk.lines.indexOf('}', at) + 1)) as { chaos: number, est?: string, graph: unknown[] }, lookupOnly: !!chunk.lookupOnly }
  }
  return null
}

describe('when the day-one table applies', () => {
  it('in a new PoE 2 league\'s first week only, hardcore too, never in the table\'s own league', () => {
    expect(day1Applies2(LEAGUE, 'Forbidden Rites', START + 3600e3)).toBe(true)
    expect(day1Applies2(`HC ${LEAGUE}`, 'Forbidden Rites', START + 2 * DAY)).toBe(true)
    expect(day1Applies2(LEAGUE, 'Forbidden Rites', START + DAY1_DAYS2 * DAY)).toBe(false)
    expect(day1Applies2(LEAGUE, LEAGUE, START + 3600e3)).toBe(false)
    expect(day1Applies2('Standard', 'Forbidden Rites', START + 3600e3)).toBe(false)
    expect(day1Applies2(LEAGUE, undefined, START + 3600e3)).toBe(false)
  })

  it('the start dates moved out of the loot filter read the same', () => {
    expect(fromFilter(LEAGUE)).toBe(poe2LeagueStart(LEAGUE))
    expect(fromFilter('HC Runes of Aldur')).toBeNull()
  })
})

describe('day-one rows in the PoE 2 price download', () => {
  const day1 = async () => table

  it('poe.ninja has nothing yet: every price is a marked stand-in, kept out of the Market', async () => {
    const blob = await loadPoe2Overviews(LEAGUE, async () => new Response('', { status: 404 }), memoryStore(), START + 3600e3, day1)
    const divine = find(blob, 'Divine Orb')!
    expect(divine.chaos).toBe(50)
    expect(divine.est).toBe('day1')
    expect(divine.lookupOnly).toBe(true)
    expect(find(blob, 'Exalted Orb')!.chaos).toBe(1)
    expect(find(blob, 'Mageblood', 'Utility Belt')!.chaos).toBe(20000)
    expect(find(blob, 'Brand New Orb')!.est).toBe('tier')
    expect(splitJsonBlob(blob).every(c => c.lookupOnly)).toBe(true)
    // Not a price download: Prices.ts asks poe.ninja again soon and keeps it out of the Market.
    expect(blob.startsWith(`{${POE2_NOT_LIVE}`)).toBe(true)
    // No made-up week of prices: an empty line.
    expect(divine.graph).toEqual([])
  })

  it('poe.ninja\'s own rows win, and stand-ins price at its divine', async () => {
    const store = memoryStore()
    const blob = await loadPoe2Overviews(LEAGUE, server({ Currency: 'Currency', UniqueAccessories: 'UniqueAccessories' }), store, START + DAY, day1)
    expect(blob.startsWith(`{${POE2_NOT_LIVE}`)).toBe(false)
    const divine = find(blob, 'Divine Orb')!
    expect(divine.est).toBeUndefined()
    expect(divine.lookupOnly).toBe(false)
    // Mageblood is in the real Unique Accessories reply: the live row, no stand-in for it at all.
    const mb = find(blob, 'Mageblood', 'Utility Belt')!
    expect(mb.est).toBeUndefined()
    expect(blob.match(/"name":"Mageblood","variant":"Utility Belt"/g)).toHaveLength(1)
    // A rune the live replies lack: the stand-in, at the live divine.
    const rune = find(blob, 'Greater Rune of Leadership')!
    expect(rune.est).toBe('day1')
    expect(rune.chaos).toBeCloseTo(0.5 * divine.chaos, 3)
    // Stand-ins aren't recorded as prices of the day.
    expect(Object.keys(store.saved.get(LEAGUE)!.prices).some(k => k.includes('Greater Rune of Leadership'))).toBe(false)
  })

  it('a unique poe.ninja prices on any base gets no stand-in on another; a thin one keeps it (Alpha\'s Howl, Redblade Banner, 15 Dec)', async () => {
    const t: Day1Table2 = {
      ...table,
      items: [...table.items,
        ['UniqueArmour', 'Alpha\'s Howl', 'Armoured Cap', 5.61, 0],
        ['UniqueArmour', 'Alpha\'s Howl', 'Runemastered Armoured Cap', 12, 0],
        ['UniqueArmour', 'Redblade Banner', 'Runemastered Heraldric Tower Shield', 0.11, 0],
        ['UniqueArmour', 'Kingsguard', 'Full Plate', 0.5, 0]]
    }
    // 1.0's live replies: Alpha's Howl only on its new base, Redblade Banner from two listings.
    const armour = {
      core: { rates: { exalted: 145, chaos: 23 }, primary: 'divine' },
      lines: [
        { name: 'Alpha\'s Howl', baseType: 'Plumed Cap', primaryValue: 2, listingCount: 40 },
        { name: 'Redblade Banner', baseType: 'Runemastered Heraldric Tower Shield', primaryValue: 10.5, listingCount: 2 }
      ]
    }
    const get = async (url: string) => new URL(`https://${url}`).searchParams.get('type') === 'UniqueArmours'
      ? new Response(JSON.stringify(armour))
      : await server({ Currency: 'Currency' })(url)
    const blob = await loadPoe2Overviews(LEAGUE, get, memoryStore(), START + DAY, async () => t)
    expect(find(blob, 'Alpha\'s Howl', 'Plumed Cap')!.est).toBeUndefined()
    expect(find(blob, 'Alpha\'s Howl', 'Armoured Cap')).toBeNull()
    expect(find(blob, 'Alpha\'s Howl', 'Runemastered Armoured Cap')).toBeNull()
    // One or two listings aren't a price (MIN_LISTINGS): the stand-in stays, marked.
    expect(find(blob, 'Redblade Banner', 'Runemastered Heraldric Tower Shield')!.est).toBe('day1')
    // A unique poe.ninja doesn't list yet keeps its stand-in.
    expect(find(blob, 'Kingsguard', 'Full Plate')!.est).toBe('day1')
  })

  it('a unique poe.ninja prices only on a Runemastered copy keeps its plain base\'s stand-in', async () => {
    const t: Day1Table2 = {
      ...table,
      items: [...table.items,
        ['UniqueArmour', 'Constricting Command', 'Viper Cap', 3, 0],
        ['UniqueArmour', 'Constricting Command', 'Runemastered Viper Cap', 9, 0]]
    }
    const armour = {
      core: { rates: { exalted: 145, chaos: 23 }, primary: 'divine' },
      lines: [{ name: 'Constricting Command', baseType: 'Runemastered Viper Cap', primaryValue: 1, listingCount: 40 }]
    }
    const get = async (url: string) => new URL(`https://${url}`).searchParams.get('type') === 'UniqueArmours'
      ? new Response(JSON.stringify(armour))
      : await server({ Currency: 'Currency' })(url)
    const blob = await loadPoe2Overviews(LEAGUE, get, memoryStore(), START + DAY, async () => t)
    // The runic copy: poe.ninja's own row, no stand-in beside it.
    expect(find(blob, 'Constricting Command', 'Runemastered Viper Cap')!.est).toBeUndefined()
    expect(blob.match(/"name":"Constricting Command","variant":"Runemastered Viper Cap"/g)).toHaveLength(1)
    // The plain base: last league's guess stays (on master the copy's row dropped it).
    expect(find(blob, 'Constricting Command', 'Viper Cap')!.est).toBe('day1')
  })

  it('outside the first week, nothing changes: no table read, nothing loads still throws', async () => {
    const blob = await loadPoe2Overviews('Standard', server({ Currency: 'Currency' }), memoryStore(), START + DAY)
    expect(blob).not.toContain('"est"')
    await expect(loadPoe2Overviews('Hardcore', async () => new Response('', { status: 500 }), memoryStore(), START + DAY)).rejects.toThrow()
  })

  it('day1Rows leaves out what poe.ninja prices', () => {
    const rows = day1Rows(table, 100, (name) => name === 'Divine Orb')
    expect(rows.get('Currency')!.map(r => r.name)).toEqual(['Exalted Orb', 'Brand New Orb'])
    expect(rows.get('Runes')![0]).toEqual({ name: 'Greater Rune of Leadership', chaos: 50, est: 'day1' })
  })
})

describe('the price check says it\'s an estimate', () => {
  it('a stand-in reads as an estimate in both kinds; poe.ninja rows are judged as before', () => {
    const d = ninjaDoubt({ chaos: 10, est: 'day1' })
    expect(d).toEqual({ kind: 'estimate', from: 'day1' })
    expect(doubtText(d!, c => `${c}c`)).toContain("last league's first days")
    expect(doubtText({ kind: 'estimate', from: 'tier' }, c => `${c}c`)).toContain("NeverSink's tier")
    // PoE 1 (the test default): a real 7-day line, no estimate.
    expect(ninjaDoubt({ chaos: 10, graph: [0, 0, 0, 0, 0, 0, 0], days: 7 })).toBeNull()
  })
})

describe('PoE 1 prices are untouched', () => {
  it('a PoE 1 dense blob splits as before: listed, no stand-ins', () => {
    const blob = '{"currencyOverviews":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":200,"graph":[0,0,0,0,0,0,0]}]}]}'
    const db = splitJsonBlob(blob)
    expect(db).toHaveLength(1)
    expect(db[0].lookupOnly).toBeUndefined()
  })
})

describe('the generator script', () => {
  it('lists the same poe.ninja PoE 2 categories as the app', async () => {
    const s = await import(/* @vite-ignore */ SCRIPT) as { EXCHANGE_TYPES: string[], ITEM_TYPES: Record<string, string> }
    expect(s.EXCHANGE_TYPES).toEqual(POE2_EXCHANGE_TYPES)
    expect(s.ITEM_TYPES).toEqual(POE2_ITEM_TYPES)
  })

  it('takes the middle of the first three days', async () => {
    const { firstDays, historyPoints, pairPoints, exchangePoints, divineRates, early } = await import(/* @vite-ignore */ SCRIPT)
    expect(firstDays([{ at: 5, value: 9 }, { at: 1, value: 4 }, { at: 2, value: 2 }, { at: 3, value: 3 }])).toBe(3)
    // poe.ninja's exchange history is newest first.
    expect(firstDays(pairPoints({ pairs: [{ id: 'divine', history: [{ timestamp: '2026-12-07T00:00:00Z', rate: 0.003 }, { timestamp: '2026-09-05T00:00:00Z', rate: 0.0149 }, { timestamp: '2026-09-04T00:00:00Z', rate: 0.02125 }] }] }, 'divine'))).toBe(0.0149)
    expect(firstDays(historyPoints([{ daysAgo: 91, value: 1369 }, { daysAgo: 90, value: 1793 }, { daysAgo: 0, value: 7000 }], 0))).toBe(1793)
    // Days priced from under 3 listings don't count (Temporalis's first day, from 2).
    expect(firstDays(historyPoints([{ daysAgo: 91, value: 1369, count: 2 }, { daysAgo: 90, value: 1793, count: 8 }, { daysAgo: 89, value: 1973, count: 7 }], 0))).toBe(1973)
    // Only the league's first weeks.
    expect(early([{ at: 0, value: 1 }, { at: 30 * DAY, value: 2 }], 0)).toEqual([{ at: 0, value: 1 }])
  })

  it('reads each day on its busiest pair (Orb of Alchemy, 0.5 first days: chaos, not the thin divine pair)', async () => {
    const { exchangePoints, divineRates, firstDays } = await import(/* @vite-ignore */ SCRIPT)
    const day = (d: number) => `2026-09-0${d}T00:00:00Z`
    const per = divineRates({ pairs: [{ id: 'chaos', history: [4, 5, 6].map(d => ({ timestamp: day(d), rate: 20 })) }, { id: 'exalted', history: [4, 5, 6].map(d => ({ timestamp: day(d), rate: 50 })) }] })
    const alch = { pairs: [
      { id: 'divine', history: [4, 5, 6].map(d => ({ timestamp: day(d), rate: 0.0235, volumePrimaryValue: 0.3 })) },
      { id: 'chaos', history: [4, 5, 6].map(d => ({ timestamp: day(d), rate: 0.28, volumePrimaryValue: 4.7 })) }
    ] }
    expect(firstDays(exchangePoints(alch, per))).toBeCloseTo(0.014, 6)
  })

  it('NeverSink 2 tier estimates: the tier\'s middle day-one price, only for stackables with 3+ priced', async () => {
    const { neverSinkTiers, tierEstimates } = await import(/* @vite-ignore */ SCRIPT)
    const text = zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink2/2-SEMI-STRICT.filter.gz'))).toString('utf8')
    const groups = neverSinkTiers(text) as Map<string, Set<string>>
    expect([...groups.keys()].some(k => k.startsWith('currency'))).toBe(true)
    // Leveling, supplies (supplieslow too) and the hide tiers that lump many tiers together: none.
    expect([...groups.keys()].some(k => /leveling|suppl|hide/.test(k) || k.startsWith('uniques'))).toBe(false)
    const g = new Map([['currency|t1', new Set(['A', 'B', 'C', 'New'])], ['currency|t9', new Set(['D', 'Lonely'])]])
    const priced = new Map([['A', { type: 'Currency', divines: 1 }], ['B', { type: 'Currency', divines: 3 }], ['C', { type: 'Fragments', divines: 2 }], ['D', { type: 'Currency', divines: 1 }]])
    const est = tierEstimates(g, priced) as Map<string, { type: string, divines: number }>
    expect(est.get('New')).toEqual({ type: 'Currency', divines: 2 })
    expect(est.has('Lonely')).toBe(false)
  })

  it('no tier estimate for a Precursor tablet: graded by rarity, not a stackable (Abyss Tablet read 129 ex)', async () => {
    const { neverSinkTiers } = await import(/* @vite-ignore */ SCRIPT)
    const tiered = (text: string) => [...(neverSinkTiers(text) as Map<string, Set<string>>).values()].flatMap(s => [...s])
    const real = tiered(zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink2/2-SEMI-STRICT.filter.gz'))).toString('utf8'))
    expect(real.filter(n => / Tablet$/.test(n))).toEqual([])
    // The reference filter files them with the fragments, beside real stackables.
    const block = 'Show # $type->fragments->generic $tier->a !fragments_a\n\tBaseType == "Abyss Tablet" "Breach Tablet" "Breachstone" "Idol of Estazunti"\n'
    expect(tiered(block)).toEqual(['Breachstone', 'Idol of Estazunti'])
  })
})

describe('the committed table (0.5\'s first days on poe.ninja)', () => {
  const t = realTable as unknown as Day1Table2
  it('is the last PoE 2 league, with real items of each kind', () => {
    expect(t.league).toBe('Forbidden Rites')
    expect(t.divineChaos).toBeGreaterThan(0)
    const by = (name: string) => t.items.find(r => r[1] === name)
    expect(by('Divine Orb')?.[3]).toBe(1)
    expect(by('Exalted Orb')?.[3]).toBeGreaterThan(0)
    expect(t.items.some(r => r[0] === 'Runes')).toBe(true)
    expect(t.items.some(r => r[0].startsWith('Unique') && r[2])).toBe(true)
    expect(t.items.filter(r => r[4] === 0).length).toBeGreaterThan(300)
  })
  it('has no Precursor tablet base: only unique tablets, by their own name', () => {
    expect(t.items.filter(r => !r[0].startsWith('Unique') && / Tablet$/.test(r[1]))).toEqual([])
    expect(t.items.some(r => r[0] === 'UniqueTablet' && r[2] === 'Abyss Tablet')).toBe(true)
  })
})
