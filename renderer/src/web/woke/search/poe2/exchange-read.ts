// Reading poe.ninja's PoE 2 exchange: a category's overview (each currency's
// detail page id, and the divine's rates) and one currency's detail page (its
// pairs). Each reply is kept 15 minutes by league, so Ctrl+Space's Currency
// Exchange helper (exchange.ts) and the instant price card (pairsFor) share
// them. A failed read isn't kept, nor a reply with nothing in it (an
// overview with no rates or no currencies, a page with no pairs): the next ask
// tries again, so exchange.ts's retry a minute on isn't answered from here.
import { Host } from '@/web/background/IPC'
import { POE2_EXCHANGE_TYPES } from '@/web/background/poe2/ninja'
import { slugForType } from '../../market/types'
import { cardPairs, divPerPrimary, pairValues, readPairs } from './exchange-flips'
import type { CardPair, Details, ExchangeItem, Overview, PairValues } from './exchange-flips'

export const KEEP_MS = 15 * 60_000
const BASE = 'poe.ninja/poe2/api/economy/exchange/current'

const kept = new Map<string, { at: number, reply: Promise<unknown> }>()

function read<T> (key: string, url: string, usable: (reply: T | null) => boolean): Promise<T> {
  const hit = kept.get(key)
  if (hit && Date.now() - hit.at < KEEP_MS) return hit.reply as Promise<T>
  const reply = (async () => {
    const res = await Host.proxy(url)
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    return await res.json() as T
  })()
  kept.set(key, { at: Date.now(), reply })
  const drop = () => { if (kept.get(key)?.reply === reply) kept.delete(key) }
  reply.then(r => { if (!usable(r)) drop() }, drop)
  return reply
}

const usableOverview = (o: Overview | null) => !!o?.items?.length && pairValues(o.core?.rates, o.core?.primary) !== null
const usableDetails = (d: Details | null) => !!d && readPairs(d).length > 0

export function overviewFor (league: string, type = 'Currency'): Promise<Overview> {
  return read(`o|${league}|${type}`, `${BASE}/overview?league=${encodeURIComponent(league)}&type=${type}`, usableOverview)
}

// poe.ninja answers a detail page only under the currency's own category.
export function detailsFor (league: string, detailsId: string, type = 'Currency'): Promise<Details> {
  return read(`d|${league}|${type}|${detailsId}`, `${BASE}/details?league=${encodeURIComponent(league)}&type=${type}&id=${encodeURIComponent(detailsId)}`, usableDetails)
}

// The exchange category of a poe.ninja price row's page (its slug), or none
// for a category the exchange doesn't have (uniques).
export function exchangeTypeOfSlug (slug: string | undefined): string | undefined {
  return slug ? POE2_EXCHANGE_TYPES.find(t => slugForType(t) === slug) : undefined
}

// One currency's pairs, for the price card: null when its category or the
// currency isn't on the exchange, or poe.ninja doesn't answer.
export async function pairsFor (league: string, slug: string | undefined, name: string): Promise<{ item: ExchangeItem, values: PairValues | null } | null> {
  const type = exchangeTypeOfSlug(slug)
  if (!type) return null
  try {
    const o = await overviewFor(league, type)
    const detailsId = o.items?.find(i => i.name === name)?.detailsId
    if (!detailsId) return null
    const pairs = readPairs(await detailsFor(league, detailsId, type), divPerPrimary(o))
    return pairs.length ? { item: { name, pairs }, values: pairValues(o.core?.rates, o.core?.primary) } : null
  } catch (e) {
    console.warn('[price-check] PoE 2 exchange pairs', e)
    return null
  }
}

// The instant price card's Exchange block (InstantNinjaCard.vue loads this
// file on demand): null when there's nothing to show.
export async function cardExchange (league: string, slug: string | undefined, name: string): Promise<{ pairs: CardPair[], flip: string | null } | null> {
  const got = await pairsFor(league, slug, name)
  const block = got ? cardPairs(got.item, got.values) : null
  return block?.pairs.length ? block : null
}
