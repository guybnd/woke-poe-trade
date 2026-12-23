// Every finished price check, saved on this PC: what was searched and what
// the verdict said. Feeds "your last check" as a price source and the
// "My checks" history, for rares too (poe.ninja has no history for those).

import { watch } from 'vue'
import { docStore } from '../shared/doc-store'

export interface PriceLogEntry {
  /** Same search, same key: league + the trade request. */
  key: string
  league: string
  label: string
  ts: number
  fair: number
  low: number
  high: number
  /** Trusted listings behind the verdict. */
  n: number
  /** Made in PoE 2; left out: PoE 1 (both have a Standard league). */
  game?: 'poe2'
}

const MAX_ENTRIES = 2000
// A new check of the same search this soon replaces the last one, so
// re-opening the same item a few times does not flood the history.
const MERGE_MS = 10 * 60 * 1000

// Kept as a file in the app's user data folder (woke-docs/price-log). It used
// to be in the overlay's localStorage, which belongs to the overlay's port;
// that copy is brought over once.
const OLD_STORAGE_KEY = 'woke.priceLog'

function valid (v: unknown): PriceLogEntry[] {
  return Array.isArray(v) ? v.filter(e => e && typeof e.key === 'string' && typeof e.fair === 'number') : []
}

// One file for both games: each entry says its game.
const store = docStore<PriceLogEntry[]>({ collection: () => 'price-log', key: 'checks', parse: valid, empty: () => [] })
export const priceLog = store.value

async function bringOver () {
  if (!store.ready.value) return
  const old = localStorage.getItem(OLD_STORAGE_KEY)
  if (old == null) return
  const fromOld = valid(JSON.parse(old))
  const add = (list: PriceLogEntry[]) => {
    const have = new Set(list.map(e => `${e.key}|${e.ts}`))
    return [...list, ...fromOld.filter(e => !have.has(`${e.key}|${e.ts}`))].sort((a, b) => a.ts - b.ts).slice(-MAX_ENTRIES)
  }
  // Couldn't be written: it stays there for the next start.
  if (await store.update(add)) localStorage.removeItem(OLD_STORAGE_KEY)
}
watch(store.ready, () => { bringOver().catch(() => {}) })
store.load().catch(() => {})

/** Short stable hash, so keys don't store whole trade requests. */
export function hashKey (text: string): string {
  let h1 = 0x811c9dc5
  let h2 = 0
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i)
    h1 = Math.imul(h1 ^ c, 0x01000193)
    h2 = (Math.imul(h2, 31) + c) | 0
  }
  return (h1 >>> 0).toString(36) + (h2 >>> 0).toString(36)
}

export function addLogEntry (entry: PriceLogEntry, list = priceLog.value): PriceLogEntry[] {
  const out = list.slice()
  const lastIdx = out.map(e => e.key).lastIndexOf(entry.key)
  if (lastIdx !== -1 && entry.ts - out[lastIdx].ts < MERGE_MS) {
    out[lastIdx] = { ...entry, ts: out[lastIdx].ts }
  } else {
    out.push(entry)
  }
  while (out.length > MAX_ENTRIES) out.shift()
  return out
}

export function logPriceCheck (entry: PriceLogEntry) {
  store.update(list => addLogEntry(entry, list)).catch(() => {})
}

export function entriesFor (key: string, list = priceLog.value): PriceLogEntry[] {
  return list.filter(e => e.key === key)
}

/**
 * The newest earlier check of this search that is not the one running now
 * (anything older than the merge window counts as earlier).
 */
export function previousCheck (key: string, now: number, list = priceLog.value): PriceLogEntry | null {
  const own = entriesFor(key, list)
  for (let i = own.length - 1; i >= 0; i--) {
    if (now - own[i].ts >= MERGE_MS) return own[i]
  }
  return null
}
