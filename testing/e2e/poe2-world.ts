// What the PoE 2 specs (poe2-*.spec.ts) share: PoE 2's trade league list,
// poe.ninja's PoE 2 prices from real replies (fixtures/poe2-ninja), the PoE 2
// trade site's search, fetch and exchange, and a PoE 2 league picked in the
// saved config. Everything is answered in the page, so nothing reaches the net.
import fs from 'fs'
import path from 'path'
import type { Route } from '@playwright/test'
import { FIXTURES } from './harness'
import type { Overlay } from './harness'
import { liveNinjaPoe2, siteDir } from './site-snap'

export const POE2_LEAGUE = 'Dawn of the Hunt'

// Item text as PoE 2 copies it (Ctrl+Alt+C), from fixtures/poe2 or inline.
export const poe2Item = (name: string) => fs.readFileSync(path.join(FIXTURES, 'poe2', `${name}.txt`), 'utf8').replace(/\r\n/g, '\n')

// A ring whose Mana an 18% catalyst raised. The game writes a raised mod as
// "— 51% Increased" (RareRubyInstilled); the saved ring's copy lacks it.
export const CATALYSED_RING = poe2Item('RareRingResLife').replace('(Tier: 1) — Mana }', '(Tier: 1) — Mana — 18% Increased }')

export const DIVINE = `Item Class: Stackable Currency
Rarity: Currency
Divine Orb
--------
Stack Size: 3/20
--------
Randomises the numeric values of the random modifiers on an item
--------
Right click this item then left click a magic, rare or unique item to apply it.
`

export const ANNUL = `Item Class: Stackable Currency
Rarity: Currency
Orb of Annulment
--------
Stack Size: 3/20
--------
Removes a random modifier from an item
--------
Right click this item then left click a magic or rare item to apply it.
`

// For boot({ patch }): PoE 2's own league pick (config.woke.poe2, never PoE 1's leagueId).
export function poe2League (config: any): void { // eslint-disable-line @typescript-eslint/no-explicit-any
  config.woke = { ...(config.woke ?? {}), poe2: { ...(config.woke?.poe2 ?? {}), leagueId: POE2_LEAGUE } }
}

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const ninja = (name: string) => fs.readFileSync(path.join(FIXTURES, 'poe2-ninja', `${name}.json`), 'utf8')
const CORE = JSON.parse(ninja('Currency')).core
const EXCHANGE: Record<string, string> = { Currency: 'Currency', Runes: 'Runes' }
const UNIQUES: Record<string, string> = {
  UniqueAccessories: 'UniqueAccessories',
  UniqueWeapons: 'UniqueWeapons',
  UniqueFlasks: 'UniqueFlasks',
  UniqueSanctumRelics: 'UniqueSanctumRelics'
}

// A type the fixtures don't have: an empty list, or today's in a run for the website's pictures.
const noPrices = async (route: Route, empty: Record<string, unknown>) => {
  const live = siteDir ? await liveNinjaPoe2(route.request().url()).catch(() => null) : null
  await (live ? route.fulfill({ contentType: 'application/json', body: live }) : route.fulfill({ json: empty }))
}

// `fee`: an instant buyout (trade2 sends its gold fee; the seller shows offline, as the real ones do).
// `pass: false`: no hideout_token on it, as the site sends when signed out.
// `item`: more of the listed item, as the site sends it (a gem's frameType and sockets).
export interface Poe2Listing { amount: number, currency: string, seller?: string, ageDays?: number, fee?: number, pass?: false, item?: Record<string, unknown>, whisper?: string }
export interface Poe2Offer { pay: string, amount: number, stock: number, seller?: string }

export interface Poe2Trade {
  // Bodies posted to the search and the exchange, in order.
  searches: Array<{ url: string, body: any }> // eslint-disable-line @typescript-eslint/no-explicit-any
  exchanges: Array<{ url: string, body: any }> // eslint-disable-line @typescript-eslint/no-explicit-any
  fetches: string[][]
}

// The PoE 2 world the specs play in. `listings`: what a search finds;
// `offers`: the Currency Exchange's sellers, by what they ask to be paid in.
export async function routePoe2 (overlay: Overlay, opts: { listings?: Poe2Listing[], offers?: Poe2Offer[] } = {}): Promise<Poe2Trade> {
  const page = overlay.page
  const trade: Poe2Trade = { searches: [], exchanges: [], fetches: [] }
  const listings = opts.listings ?? [
    { amount: 3, currency: 'exalted' }, { amount: 4, currency: 'exalted' }, { amount: 5, currency: 'exalted' },
    { amount: 8, currency: 'exalted' }, { amount: 1, currency: 'divine' }
  ]
  // The website's pictures: a list like a real one, priced as poe.ninja has the item (site-dress.ts).
  const siteDefault = Boolean(siteDir) && !opts.listings
  if (siteDefault) listings.splice(0, listings.length, ...[45, 50, 50, 60, 65, 70, 80, 90, 100, 120].map((amount, ageDays) => ({ amount, currency: 'exalted', ageDays })))
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({
    json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }, { id: POE2_LEAGUE, realm: 'poe2', text: POE2_LEAGUE }, { id: 'Hardcore', realm: 'poe2', text: 'Hardcore' }] }
  }))
  await page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', (route: Route) => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    return EXCHANGE[type]
      ? route.fulfill({ contentType: 'application/json', body: ninja(EXCHANGE[type]) })
      : noPrices(route, { core: CORE, items: [], lines: [] })
  })
  await page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', (route: Route) => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    return UNIQUES[type]
      ? route.fulfill({ contentType: 'application/json', body: ninja(UNIQUES[type]) })
      : noPrices(route, { core: CORE, lines: [] })
  })
  await page.route('**/poe.ninja/poe2/api/economy/exchange/current/details*', route => route.fulfill({ status: 404, json: {} }))
  await page.route('**/api/trade2/search/poe2/**', (route: Route) => {
    trade.searches.push({ url: route.request().url(), body: JSON.parse(route.request().postData() ?? '{}') })
    return route.fulfill({
      contentType: 'application/json',
      headers: LIMITS,
      body: JSON.stringify({ id: 'p2q', complexity: 4, total: listings.length, result: listings.map((_, i) => `p2r${i}`) })
    })
  })
  await page.route('**/api/trade2/fetch/**', (route: Route) => {
    const ids = decodeURIComponent(new URL(route.request().url()).pathname.split('/').pop()!).split(',')
    trade.fetches.push(ids)
    return route.fulfill({
      contentType: 'application/json',
      headers: LIMITS,
      body: JSON.stringify({
        ...(siteDefault ? { siteDefault } : {}),
        result: ids.map(id => {
          const i = Number(id.replace('p2r', ''))
          const l = listings[i]
          return {
            id,
            item: { ilvl: 81, corrupted: false, verified: true, realm: 'poe2', ...l.item },
            listing: {
              indexed: new Date(Date.now() - (l.ageDays ?? i) * 86400_000).toISOString(),
              price: { type: '~price', amount: l.amount, currency: l.currency },
              account: { name: `${l.seller ?? `exile${i}`}#1234`, lastCharacterName: `${l.seller ?? `Exile${i}`}Char`, ...(l.fee != null ? {} : { online: { league: POE2_LEAGUE } }) },
              ...(l.fee != null ? { fee: l.fee, method: 'psapi', ...(l.pass === false ? {} : { hideout_token: `token${i}` }) } : {}),
              ...(l.whisper ? { whisper: l.whisper } : {})
            }
          }
        })
      })
    })
  })
  await page.route('**/api/trade2/exchange/poe2/**', (route: Route) => {
    const body = JSON.parse(route.request().postData() ?? '{}')
    trade.exchanges.push({ url: route.request().url(), body })
    const want: string = body.query?.want?.[0] ?? 'annul'
    const have: string[] = body.query?.have ?? []
    const rows = (opts.offers ?? []).filter(o => have.includes(o.pay)).map((o, i) => ({
      id: `x${i}`,
      item: null,
      listing: {
        indexed: new Date().toISOString(),
        account: { name: `${o.seller ?? `trader${i}`}#1`, lastCharacterName: `${o.seller ?? `Trader${i}`}c`, online: { league: POE2_LEAGUE } },
        offers: [{ exchange: { currency: o.pay, amount: o.amount, whisper: '' }, item: { currency: want, amount: 1, stock: o.stock, id: `x${i}`, whisper: '' } }],
        whisper: ''
      }
    }))
    return route.fulfill({
      contentType: 'application/json',
      headers: LIMITS,
      body: JSON.stringify({ id: 'p2x', total: rows.length, result: Object.fromEntries(rows.map(r => [r.id, r])) })
    })
  })
  return trade
}

// Records the pages the app opens in the browser (window.open), instead of opening them.
export async function catchOpens (overlay: Overlay): Promise<() => Promise<string[]>> {
  await overlay.page.addInitScript(() => {
    const w = window as unknown as { __opened: string[] }
    w.__opened = []
    window.open = ((url?: string | URL) => { w.__opened.push(String(url)); return null }) as typeof window.open
  })
  return async () => await overlay.page.evaluate(() => (window as unknown as { __opened: string[] }).__opened)
}

// A Client.txt line stamped now (Death recap and Session story read times).
export function stamp (d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
}

// PoE 2's own line shapes (fixtures/client-logs/poe2-lines.txt): an area is
// generated, then its scene is set by name. No "You have entered" line.
export function enter (areaId: string, name: string, level: number, seed = 1, at = new Date()): string[] {
  return [
    `${stamp(at)} 1786135000 2caa1afc [DEBUG Client 443804] Generating level ${level} area "${areaId}" with seed ${seed}`,
    `${stamp(at)} 1786135100 775aed1e [INFO Client 443804] [SCENE] Set Source [${name}]`
  ]
}
export const info = (text: string, at = new Date()) => `${stamp(at)} 1786354000 3ef232c2 [INFO Client 443804] ${text}`
