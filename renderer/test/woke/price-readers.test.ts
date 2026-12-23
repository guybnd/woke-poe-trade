// Every tool that turns a name into a poe.ninja price, over whole frozen price
// loads from both games (helpers/price-feeds.ts): each keeps giving the number
// it gave. testing/fixtures/price-readers/<feed>.json holds, per name, the
// tooltip's price and every reader that answers something else, so the file is
// also the list of where they disagree. After a change on purpose:
//   WOKE_PRICES_ACCEPT=1 npx vitest run test/woke/price-readers.test.ts
// PoE 1 checks every name with several rows and 1 in 4 of the rest (and of
// gems). WOKE_PRICES_ALL=<folder> takes every name, with its answers in there.
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { afterAll, describe, expect, it, vi } from 'vitest'
import { shallowRef } from 'vue'
import * as Data from '@/assets/data'
import { FEEDS, type FeedId } from '../helpers/price-feeds'

let blob = ''
vi.mock('@/web/background/IPC', () => ({
  Host: { proxy: async () => new Response(blob), onEvent: () => {}, sendEvent: () => {} }
}))
// PoE 2's blob is put together by the helper: one ready-made answer.
vi.mock('@/web/background/poe2/ninja', async (real) => ({ ...await real<object>(), loadPoe2Overviews: async () => blob }))
vi.mock('@/web/background/Leagues', () => {
  const league = { selected: shallowRef({ id: 'Covens', isPopular: true, realm: 'pc-ggg' }), selectedId: shallowRef('Covens') }
  return { useLeagues: () => league }
})
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ leagueId: 'Covens', language: 'en', widgets: [] }),
  poeWebApi: () => 'www.pathofexile.com'
}))
// Some tools style the page as they load: a page that takes anything.
vi.hoisted(() => {
  const g = globalThis as Record<string, unknown>
  const any: unknown = new Proxy(function () {}, {
    get: (_t, k) => k === Symbol.toPrimitive ? () => '' : k === 'then' ? undefined : any,
    apply: () => any,
    construct: () => any as object
  })
  for (const k of ['document', 'window', 'localStorage', 'matchMedia']) if (!(k in g)) g[k] = any
})

const ALL = process.env.WOKE_PRICES_ALL
const GOLDEN = ALL ?? join(__dirname, '../../../testing/fixtures/price-readers')

// null: asked and found nothing. undefined: not a name this tool asks for.
type Answer = string | number | null | undefined
type Reader = (ns: string, name: string) => Answer

async function readers (feed: FeedId): Promise<{ names: Array<[string, string]>, read: Record<string, Reader> }> {
  vi.resetModules()
  const game = feed === 'poe2' ? 'poe2' : 'poe1'
  ;(await import('@/assets/data')).useGameData(game)
  const { usePoeninja } = await import('@/web/background/Prices')
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  await vi.waitFor(() => { if (ninja.updatedAt.value == null) throw new Error('prices not loaded') }, { timeout: 10_000, interval: 20 })

  const { splitJsonBlob } = await import('@/web/background/price-blob')
  const db = splitJsonBlob(blob)
  const names = new Map<string, { ns: string, name: string, rows: number }>()
  for (const { ns, lines } of db) {
    for (const m of lines.matchAll(/\{"name":("(?:[^"\\]|\\.)*")/g)) {
      const name = JSON.parse(m[1]) as string
      const seen = names.get(`${ns}|${name}`)
      if (seen) seen.rows++
      else names.set(`${ns}|${name}`, { ns, name, rows: 1 })
    }
  }

  const { usePrice } = await import('@/web/woke/shared/price')
  const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')
  const { kitPrice } = await import('@/web/woke/net-worth/run-kit')
  const { useDeckPrices } = await import('@/web/woke/stacked-decks/prices')
  const { useUniquePrice } = await import('@/web/woke/pob-builds/unique-price')
  const { poe2Prices } = await import('@/web/woke/boss-runs/poe2/runtime')
  const { poe2PriceLookup } = await import('@/web/woke/trade/poe2/prices')
  const { priceResolver } = await import('@/web/woke/boss-runs/calc')
  const { priceGroup } = await import('@/web/woke/mechanics/data')
  const { cheapestPrices } = await import('@/web/woke/disenchant/calc')
  const { priceLines } = await import('@/web/woke/atlas/loadout')
  const { gemPrices, thinGems } = await import('@/web/woke/lab-gems/font')
  const { parseDenseChunks, countedPrices } = await import('@/web/woke/market/parse')

  const tip = usePrice()
  const netWorth = ninjaPriceOf()
  const deck = useDeckPrices()
  const build = useUniquePrice()
  const kit = kitPrice([])
  const bossLive = poe2Prices(ninja)
  const tradeLive = poe2PriceLookup()
  // The Market's saved prices, as the price index hands them out.
  const items = countedPrices(parseDenseChunks(db.filter(c => !c.lookupOnly)))
  const byName = new Map<string, typeof items>()
  for (const i of items) byName.set(i.name, [...(byName.get(i.name) ?? []), i])
  const resolver = priceResolver(items)
  const dust = cheapestPrices(items)
  const gems = gemPrices(items, '20/20')
  const gemsThin = thinGems(items, '20/20')
  const asked = [...names.values()].filter((n, i) => ALL || feed !== 'poe1' || (n.rows > 1 && n.ns !== 'GEM') || i % 4 === 0)
  const atlas = new Map(priceLines(asked.map(n => ({ qty: 1, name: n.name })), items).map(l => [l.name, l.item?.chaos ?? null]))

  const FRAME: Record<string, number> = { UNIQUE: 3, GEM: 4, DIVINATION_CARD: 6, ITEM: 5 }
  const stash = (ns: string, name: string, more = {}) => {
    const unique = ns === 'UNIQUE'
    const p = netWorth({ name: unique ? name : '', typeLine: unique ? 'Some Base' : name, baseType: unique ? 'Some Base' : name, frame: FRAME[ns], stack: 1, icon: '', ...(ns === 'GEM' ? { gemLevel: 20, quality: 20 } : {}), ...more } as Parameters<typeof netWorth>[0])
    if (!p) return null
    const over = p.cap != null && p.chaos > p.cap
    return [p.chaos, p.thin && 'thin', p.oneDay && 'one day', over && 'over cap', p.variant].filter(Boolean).join(' ')
  }
  return {
    names: asked.map(n => [n.ns, n.name]),
    read: {
      tip: (ns, name) => tip.priceOf(name, { ns })?.chaos ?? null,
      // poe.ninja's own price, where the tooltip counts another.
      tipNinja: (ns, name) => tip.priceOf(name, { ns })?.row.chaos ?? null,
      lootFilter: (ns, name) => ninja.findRowByName(ns, name)?.chaos ?? null,
      cardReward: (ns, name) => tip.rewardOf(name, ns)?.chaos ?? null,
      netWorth: (ns, name) => ns in FRAME ? stash(ns, name) : undefined,
      netWorth6L: (ns, name) => {
        const linked = ns === 'UNIQUE' ? stash(ns, name, { links: 6 }) : null
        return linked === stash(ns, name) || ns !== 'UNIQUE' ? undefined : linked
      },
      deck: (ns, name) => ns === 'DIVINATION_CARD' ? deck.price.value(name) : undefined,
      build: (ns, name) => {
        const p = ns === 'UNIQUE' ? build.priceOf({ name } as Parameters<typeof build.priceOf>[0], null) : undefined
        return p?.high ? `${p.chaos} to ${p.high}` : p && p.chaos
      },
      runKit: (ns, name) => ns === 'ITEM' ? kit(null as never, name) : undefined,
      bossLive: (ns, name) => game === 'poe2' && ns !== 'GEM' ? bossLive.price(name) : undefined,
      tradeLive: (ns, name) => game === 'poe2' && ns === 'ITEM' ? tradeLive.price(name) : undefined,
      bossRuns: (_ns, name) => game === 'poe1' ? resolver.price(name) : undefined,
      bossSpread: (_ns, name) => {
        const v = resolver.variants(name)
        return v && v.count > 1 ? `${v.min} ${v.median} ${v.max}` : undefined
      },
      mechanics: (_ns, name) => priceGroup({ label: '' }, byName.get(name) ?? [])[0]?.chaos ?? null,
      disenchant: (ns, name) => ns === 'UNIQUE' ? dust.get(name)?.chaos ?? null : undefined,
      atlas: (ns, name) => game === 'poe1' && ns === 'ITEM' ? atlas.get(name) : undefined,
      labFont: (ns, name) => ns === 'GEM' && gems.has(name) ? `${gems.get(name)}${gemsThin.has(name) ? ' thin' : ''}` : undefined
    }
  }
}

// The tooltip's price again: left out of the file.
const same = (answer: Answer, chaos: Answer) => answer === undefined || answer === chaos || answer === String(chaos)

describe('every price reader keeps its answers', () => {
  afterAll(() => { Data.useGameData('poe1') })

  it.each<[FeedId, number]>([['poe1', 1000], ['poe1-lines', 25], ['poe2', 1000]])('%s', async (feed, atLeast) => {
    blob = await FEEDS[feed]()
    const { names, read } = await readers(feed)
    expect(names.length).toBeGreaterThan(atLeast)
    const got: Record<string, Answer | Record<string, Answer>> = {}
    for (const [ns, name] of names) {
      const chaos = read.tip(ns, name)
      const row: Record<string, Answer> = { tip: chaos }
      for (const [id, of] of Object.entries(read)) {
        const answer = of(ns, name)
        if (!same(answer, chaos)) row[id] = answer
      }
      got[`${ns} ${name}`] = Object.keys(row).length > 1 ? row : chaos
    }
    const file = join(GOLDEN, `${feed}.json`)
    if (process.env.WOKE_PRICES_ACCEPT) {
      writeFileSync(file, `{\n${Object.entries(got).map(([k, v]) => `${JSON.stringify(k)}: ${JSON.stringify(v)}`).join(',\n')}\n}\n`)
    }
    expect(got).toEqual(JSON.parse(readFileSync(file, 'utf8')))
  }, 60_000)
})
