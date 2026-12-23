// Reading poe.ninja's PoE 2 exchange for Ctrl+Space's Currency Exchange helper
// (exchange.ts): the currency overview (each one's detail page id, and the
// divine's rates) and one currency's detail page (its pairs). Each reply is kept
// 15 minutes by league. A failed read isn't kept, nor a reply with nothing in it (an
// overview with no rates or no currencies, a page with no pairs): the next ask
// tries again, so exchange.ts's retry a minute on isn't answered from here.
import { Host } from '@/web/background/IPC'
import { pairValues, readPairs } from './exchange-flips'
import type { Details, Overview } from './exchange-flips'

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

export function overviewFor (league: string): Promise<Overview> {
  return read(`o|${league}`, `${BASE}/overview?league=${encodeURIComponent(league)}&type=Currency`, usableOverview)
}

export function detailsFor (league: string, detailsId: string): Promise<Details> {
  return read(`d|${league}|${detailsId}`, `${BASE}/details?league=${encodeURIComponent(league)}&type=Currency&id=${encodeURIComponent(detailsId)}`, usableDetails)
}
