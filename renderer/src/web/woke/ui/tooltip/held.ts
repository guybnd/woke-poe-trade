// How many of an item the last stash read holds, for the tooltip's "You have
// 34". From Net worth's cached read: no request to the game's site. Nothing
// without a read. PoE 2 (pick "youhave"): stash sync's public tabs, the file
// main keeps (no site call either), so it counts only what your public tabs
// hold.
import { AppConfig } from '@/web/Config'
import { isPoe2Data } from '@/assets/data'
import { hostRequest } from '../../shared/host'
import { wombgiftLevel } from '../../shared/price-row'

export interface CachedTabs { tabs: Array<{ items: Array<{ name: string, typeLine: string, baseType?: string, frame: number, stack: number, ilvl?: number }> }> }

const FRESH_MS = 30_000
let cache: { league: string, at: number, counts: Promise<Map<string, number>> } | null = null

// A unique by its name; normal, magic and rare items by their base, so a
// "Superior Strand Map" or a magic one counts as a Strand Map ("Blighted
// Strand Map" stays its own); the rest by type line ("Orb of Annulment").
export function countHeld (read: CachedTabs | null): Map<string, number> {
  const counts = new Map<string, number>()
  for (const tab of read?.tabs ?? []) {
    for (const item of tab.items) {
      const blight = /^(Blighted|Blight-ravaged) /.exec(item.typeLine)?.[0] ?? ''
      const key = (item.frame === 3 || item.frame === 9 || item.frame === 10) && item.name
        ? item.name
        : item.frame <= 2 && item.baseType ? blight + item.baseType : item.typeLine
      counts.set(key, (counts.get(key) ?? 0) + (item.stack || 1))
      // A Wombgift by its level too: each has its own price.
      const level = item.ilvl ? wombgiftLevel(item.typeLine, item.ilvl) : null
      if (level) counts.set(`${key}|${level}`, (counts.get(`${key}|${level}`) ?? 0) + (item.stack || 1))
    }
  }
  return counts
}

/** The count held (a Wombgift's of one level, with `level`), or null with none or no read. */
export async function heldCount (name: string, level?: string): Promise<number | null> {
  const poe2 = isPoe2Data()
  const league = poe2 ? AppConfig().woke?.poe2?.leagueId : AppConfig().leagueId
  if (!league) return null
  const now = Date.now()
  if (!cache || cache.league !== league || now - cache.at > FRESH_MS) {
    cache = {
      league,
      at: now,
      counts: poe2
        ? import('./held-poe2').then(async ({ poe2Reply, poe2Held }) => countHeld(poe2Held(await poe2Reply(league), league)))
        : (hostRequest('stash-cache', { league }) as Promise<CachedTabs | null>).then(countHeld)
    }
    // A failed read is tried again on the next hover.
    const mine = cache
    mine.counts.catch(() => { if (cache === mine) cache = null })
  }
  return (await cache.counts).get(level ? `${name}|${level}` : name) || null
}

// The tooltip's line: "You have 34 · 1.2 div". PoE 2 counts only what stash
// sync sees, so it says so: "You have 3 in public tabs".
export function heldParts (n: number, worth: string | null, poe2: boolean): Array<{ text: string, tone: 'label' | 'value' }> {
  return [
    { text: 'You have ', tone: 'label' },
    { text: n.toLocaleString('en-US'), tone: 'value' },
    ...(poe2 ? [{ text: ' in public tabs', tone: 'label' as const }] : []),
    ...(worth ? [{ text: ` · ${worth}`, tone: 'label' as const }] : [])
  ]
}
