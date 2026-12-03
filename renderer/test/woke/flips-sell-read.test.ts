// Flips' Sell for reader: how often poe.ninja is asked. A refusal (429 / 5xx)
// stops the read at once and waits 5, 15, then 60 minutes; a missing page is
// counted and skipped; fresh rows aren't read again for 15 minutes. Answers
// are the real PoE 1 (Covens) and PoE 2 (Fate of the Vaal) fixtures.
import { readFileSync } from 'node:fs'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const net = vi.hoisted(() => ({ urls: [] as string[], answer: (() => ({ status: 404 })) as (url: string) => { status: number, body?: unknown } }))
vi.mock('@/web/background/IPC', () => ({
  Host: {
    proxy: async (url: string) => {
      net.urls.push(url)
      const a = net.answer(url)
      return { ok: a.status >= 200 && a.status < 300, status: a.status, json: async () => a.body }
    }
  }
}))

const { BACKOFF_MS, KEEP_MS, loadSellGaps, sellGapState } = await import('@/web/woke/scarab-flip/sell-for-read')

const fixture = (name: string) => JSON.parse(readFileSync(new URL(`../../../testing/fixtures/ninja-exchange/${name}.json`, import.meta.url), 'utf-8'))

const POE1 = {
  core: { primary: 'chaos', rates: { divine: 0.005818 } },
  items: [
    { id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' }, { id: 'fusing', name: 'Orb of Fusing', detailsId: 'orb-of-fusing' },
    { id: 'regal', name: 'Regal Orb', detailsId: 'regal-orb' }, { id: 'exalted', name: 'Exalted Orb', detailsId: 'exalted-orb' },
    { id: 'scour', name: 'Orb of Scouring', detailsId: 'orb-of-scouring' }
  ],
  lines: [
    { id: 'divine', volumePrimaryValue: 9e6 }, { id: 'fusing', volumePrimaryValue: 29607 }, { id: 'exalted', volumePrimaryValue: 47942 },
    { id: 'regal', volumePrimaryValue: 3750 }, { id: 'scour', volumePrimaryValue: 100 }
  ]
}
const POE1_PAGES: Record<string, string> = { 'divine-orb': 'poe1-covens-divine', 'orb-of-fusing': 'poe1-covens-orb-of-fusing', 'regal-orb': 'poe1-covens-regal-orb', 'exalted-orb': 'poe1-covens-exalted-orb' }
const POE2 = {
  core: { primary: 'divine', rates: { exalted: 161.3, chaos: 33.03 } },
  items: [{ id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' }, { id: 'annul', name: 'Orb of Annulment', detailsId: 'orb-of-annulment' }],
  lines: [{ id: 'annul', volumePrimaryValue: 2825 }]
}

const idOf = (url: string) => new URL(`https://${url}`).searchParams.get('id')
// PoE 1 answered, except a page that answers `refuse` (429 etc.) and Scouring, which has no page.
function poe1 (refuse?: { id: string, status: number }) {
  net.answer = url => {
    if (url.includes('/overview')) return { status: 200, body: POE1 }
    const id = idOf(url)!
    if (refuse && id === refuse.id) return { status: refuse.status }
    return POE1_PAGES[id] ? { status: 200, body: fixture(POE1_PAGES[id]) } : { status: 404 }
  }
}
const details = () => net.urls.filter(u => u.includes('/details')).length

beforeEach(() => {
  net.urls = []
  sellGapState.value = null
})

describe('Sell for reader (PoE 1)', () => {
  it('reads each page once, counts a missing one, and keeps the rows 15 minutes', async () => {
    poe1()
    const t = Date.now()
    await loadSellGaps('poe1', 'Covens', 'chaos', {}, t)
    // Overview, the divine, 4 currencies.
    expect(net.urls).toHaveLength(6)
    expect(net.urls[0]).toBe('poe.ninja/poe1/api/economy/exchange/current/overview?league=Covens&type=Currency')
    const s = sellGapState.value!
    expect(s.rows.map(r => r.name).sort()).toEqual(['Exalted Orb', 'Orb of Fusing', 'Regal Orb'])
    expect(s.missed).toBe(1)
    expect(s.strikes).toBe(0)
    // Asked again within 15 minutes: nothing read.
    await loadSellGaps('poe1', 'Covens', 'chaos', {}, t + KEEP_MS - 1000)
    expect(net.urls).toHaveLength(6)
    await loadSellGaps('poe1', 'Covens', 'chaos', {}, s.retryAt + 1)
    expect(net.urls).toHaveLength(12)
  })

  it('a 429 on a page stops the read there and waits 5, 15, then 60 minutes', async () => {
    poe1({ id: 'exalted-orb', status: 429 })
    let t = Date.now()
    await loadSellGaps('poe1', 'Covens', 'chaos', {}, t)
    // The overview, the divine, then Exalted (the busiest) said no: nothing after it.
    expect(net.urls).toHaveLength(3)
    let s = sellGapState.value!
    expect(s.strikes).toBe(1)
    expect(s.failed).toBe(true)
    expect(s.retryAt - s.at).toBe(BACKOFF_MS[0])
    expect(BACKOFF_MS).toEqual([5 * 60_000, 15 * 60_000, 60 * 60_000])

    // A minute on (the tab's clock ticks every minute): not asked.
    await loadSellGaps('poe1', 'Covens', 'chaos', {}, t + 60_000)
    expect(net.urls).toHaveLength(3)

    for (const [i, wait] of [[2, BACKOFF_MS[1]], [3, BACKOFF_MS[2]], [4, BACKOFF_MS[2]]] as const) {
      t = sellGapState.value!.retryAt + 1
      await loadSellGaps('poe1', 'Covens', 'chaos', {}, t)
      s = sellGapState.value!
      expect(s.strikes).toBe(i)
      expect(s.retryAt - s.at).toBe(wait)
    }
    expect(net.urls).toHaveLength(12)

    // poe.ninja answers again: a full read, and the strikes reset.
    poe1()
    await loadSellGaps('poe1', 'Covens', 'chaos', {}, sellGapState.value!.retryAt + 1)
    expect(sellGapState.value!.strikes).toBe(0)
    expect(sellGapState.value!.rows).toHaveLength(3)
  })

  it('a 503 halfway keeps the rows read before it', async () => {
    poe1({ id: 'regal-orb', status: 503 })
    await loadSellGaps('poe1', 'Covens', 'chaos')
    // Exalted and Fusing are busier than Regal: read; Scouring after it isn't asked.
    expect(details()).toBe(4)
    expect(sellGapState.value!.rows.map(r => r.name)).toEqual(['Exalted Orb', 'Orb of Fusing'])
    expect(sellGapState.value!.strikes).toBe(1)
    expect(net.urls.some(u => u.includes('orb-of-scouring'))).toBe(false)
  })

  it('a refused overview asks for nothing else', async () => {
    net.answer = () => ({ status: 429 })
    await loadSellGaps('poe1', 'Covens', 'chaos')
    expect(net.urls).toHaveLength(1)
    expect(sellGapState.value!.retryAt - sellGapState.value!.at).toBe(BACKOFF_MS[0])
  })
})

describe('Sell for reader (PoE 2)', () => {
  it('reads PoE 2 pages in exalts', async () => {
    net.answer = url => {
      if (url.includes('/overview')) return { status: 200, body: POE2 }
      const id = idOf(url)
      return id === 'divine-orb' ? { status: 200, body: fixture('poe2-fotv-divine-orb') } : id === 'orb-of-annulment' ? { status: 200, body: fixture('poe2-fotv-orb-of-annulment') } : { status: 404 }
    }
    await loadSellGaps('poe2', 'Fate of the Vaal', 'exalted')
    expect(net.urls[0]).toContain('poe.ninja/poe2/api/economy/exchange/current/overview?league=Fate%20of%20the%20Vaal')
    const [annul] = sellGapState.value!.rows
    expect(annul.name).toBe('Orb of Annulment')
    expect(annul.sellFor).toBe('exalted')
  })

  it('a 500 from PoE 2 stops the read too', async () => {
    net.answer = url => url.includes('/overview') ? { status: 200, body: POE2 } : { status: 500 }
    await loadSellGaps('poe2', 'Fate of the Vaal', 'exalted')
    // The divine's page said no: no currency page asked.
    expect(net.urls).toHaveLength(2)
    expect(sellGapState.value!.strikes).toBe(1)
  })
})
