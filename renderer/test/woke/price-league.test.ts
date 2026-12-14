// poe.ninja holds one league's prices. Searching another league must not use
// them, and listings that can't be converted must be called out.
import { describe, expect, it, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { ref, shallowRef } from 'vue'

const selectedId = shallowRef<string | undefined>('Mirage')
const xchgRate = shallowRef<number | undefined>(180)
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId }) }))
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    xchgRate,
    findPriceByQuery: ({ name }: { name: string }) => name === 'Exalted Orb' ? { chaos: 10 } : null
  })
}))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import/first */
import { useInsight } from '@/web/woke/price-insight/useInsight'
import { buildInsight } from '@/web/woke/price-insight/insight'
import type { InsightListing } from '@/web/woke/price-insight/insight'
import { isOwnAccount } from '@/web/price-check/trade/common'
/* eslint-enable import/first */

const NOW = Date.parse('2026-11-05T12:00:00Z')

function row (id: string, amount: number, currency = 'chaos', over: Partial<InsightListing> = {}): InsightListing {
  return {
    id,
    priceAmount: amount,
    priceCurrency: currency,
    indexedAt: new Date(NOW - 30 * 3600e3).toISOString(),
    hasNote: true,
    hasFee: true,
    isMine: false,
    accountName: 's-' + id,
    accountStatus: 'online',
    listedTimes: 1,
    ...over
  }
}

describe('searching a league', () => {
  it('uses the rates when it is the league poe.ninja holds', () => {
    const { divine, options } = useInsight(ref([]), ref('Mirage'))
    expect(divine.value).toBe(180)
    expect(options.value.otherRates).toEqual({ exalted: 10 })
  })

  it('uses no rates for any other league', () => {
    const { divine, options, insight } = useInsight(ref([row('a', 2, 'divine')]), ref('Standard'))
    expect(divine.value).toBeUndefined()
    expect(options.value.otherRates).toEqual({})
    expect(insight.value.range).toBeNull()
    expect(insight.value.signals.map(s => s.kind)).toContain('norate')
  })
})

describe('listings with no divine rate', () => {
  const opts = { divine: undefined, now: NOW }

  it('say how many were left out, and lower confidence', () => {
    const rows = [...['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'].map(id => row(id, 40)), row('x', 1, 'divine'), row('y', 2, 'divine')]
    const insight = buildInsight(rows, opts)
    expect(insight.confidence).toBe('low')
    expect(insight.signals.find(s => s.kind === 'norate')?.text).toContain('2 listings')
  })

  it('stay quiet when there is a rate or nothing in divines', () => {
    expect(buildInsight([row('a', 1, 'divine')], { divine: 180, now: NOW }).signals.map(s => s.kind)).not.toContain('norate')
    expect(buildInsight([row('a', 40)], opts).signals.map(s => s.kind)).not.toContain('norate')
  })

  it('do not count your own listing', () => {
    expect(buildInsight([row('a', 1, 'divine', { isMine: true })], opts).signals.map(s => s.kind)).not.toContain('norate')
  })
})

describe('isOwnAccount', () => {
  it('matches with or without the number', () => {
    expect(isOwnAccount('Guy#1234', 'Guy#1234')).toBe(true)
    expect(isOwnAccount('Guy#1234', ' Guy ')).toBe(true)
  })

  it('does not match others or a blank setting', () => {
    expect(isOwnAccount('Guy#1234', 'Guy#9999')).toBe(false)
    expect(isOwnAccount('Guyver#1234', 'Guy')).toBe(false)
    expect(isOwnAccount('Guy#1234', '')).toBe(false)
  })
})

// A friend's PoE 2 sceptre (14 Dec): all four listings in divines, no divine
// rate, every row greyed out though there was nothing to convert.
describe('every listing in one currency with no rate', () => {
  const opts = { divine: undefined, now: NOW }
  const sceptre = [row('a', 10, 'divine'), row('b', 15, 'divine'), row('c', 20, 'divine'), row('d', 800, 'divine')]

  it('shows them as they are: none left out', () => {
    const insight = buildInsight(sceptre, opts)
    expect([...insight.dropped.keys()]).toEqual([])
    expect(insight.range).toBeNull()
    const note = insight.signals.find(s => s.kind === 'norate')!.text
    expect(note).toContain('No price estimate')
    expect(note).not.toContain('left out')
  })

  it('still leaves out the odd ones when currencies mix', () => {
    const insight = buildInsight([...sceptre, row('e', 40)], opts)
    expect(insight.dropped.get('a')).toBe('currency')
    expect(insight.signals.find(s => s.kind === 'norate')!.text).toContain('4 listings in divines left out')
  })

  it('your own listing in another currency does not split them', () => {
    expect([...buildInsight([...sceptre, row('m', 3, 'chaos', { isMine: true })], opts).dropped.values()]).toEqual(['mine'])
  })
})

// PoE 2's real trade2 listings (testing/fixtures/poe2-trade2/fetch-gold-rings.json):
// asks in Orbs of Transmutation, Augmentation and Regal Orbs.
describe('PoE 2 listings with no rates', () => {
  const raw = JSON.parse(readFileSync(join(__dirname, '../../../testing/fixtures/poe2-trade2/fetch-gold-rings.json'), 'utf8')) as { result: Array<{ id: string, listing: { price: { amount: number, currency: string } } }> }
  const listings = raw.result.map(r => row(r.id, r.listing.price.amount, r.listing.price.currency))
  const opts = { divine: undefined, otherRates: {}, now: NOW }

  it('mixed currencies stay left out, as before', () => {
    const insight = buildInsight(listings, opts)
    expect(insight.dropped.size).toBe(listings.length)
  })

  it('only the Regal Orb ones: shown as they are', () => {
    const regals = listings.filter(l => l.priceCurrency === 'regal')
    expect(regals.length).toBe(7)
    const insight = buildInsight(regals, opts)
    expect(insight.dropped.size).toBe(0)
    expect(insight.signals.find(s => s.kind === 'norate')!.text).toBe('No price estimate: there\'s no rate for regal in this league')
  })
})
