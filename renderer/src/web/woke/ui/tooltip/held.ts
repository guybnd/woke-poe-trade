// How many of an item the last stash read holds, for the tooltip's "You have
// 34" (Guy's pick I9 in the tooltip audit, 2026-11-25). From Net worth's
// cached read: no request to the game's site. Nothing without a read.
// PoE 2 (pick "youhave"): stash sync's public tabs, the file main keeps (no
// site call either), so it counts only what your public tabs hold.
import { AppConfig } from '@/web/Config'
import { isPoe2Data } from '@/assets/data'
import { hostRequest } from '../../shared/host'

interface CachedTabs { tabs: Array<{ items: Array<{ name: string, typeLine: string, baseType?: string, frame: number, stack: number }> }> }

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
    }
  }
  return counts
}

interface Poe2Synced { league?: string, items?: Array<{ name: string, typeLine: string, baseType?: string, frameType: number, stack: number }> }

// PoE 2 stash sync's items as one tab (null: sync off, or not synced).
export function poe2Held (reply: unknown, league: string): CachedTabs | null {
  const r = reply as Poe2Synced | null
  if (!r || typeof r !== 'object' || !Array.isArray(r.items) || r.league !== league) return null
  return { tabs: [{ items: r.items.map(i => ({ name: i.name, typeLine: i.typeLine, baseType: i.baseType, frame: i.frameType, stack: i.stack })) }] }
}

// The stash sync reply Net worth already holds for that league, else main's
// file (no site call either way).
async function poe2Reply (league: string): Promise<unknown> {
  const { poe2Stash } = await import('../../net-worth/poe2-stash-store')
  const held = poe2Stash.value
  if (held?.league === league && held.readAt != null) return held
  return await hostRequest('poe2-stash', { league })
}

/** The count held, or null with none or no read. */
export async function heldCount (name: string): Promise<number | null> {
  const poe2 = isPoe2Data()
  const league = poe2 ? AppConfig().woke?.poe2?.leagueId : AppConfig().leagueId
  if (!league) return null
  const now = Date.now()
  if (!cache || cache.league !== league || now - cache.at > FRESH_MS) {
    cache = {
      league,
      at: now,
      counts: poe2
        ? poe2Reply(league).then(r => countHeld(poe2Held(r, league)))
        : (hostRequest('stash-cache', { league }) as Promise<CachedTabs | null>).then(countHeld)
    }
    // A failed read is tried again on the next hover.
    const mine = cache
    mine.counts.catch(() => { if (cache === mine) cache = null })
  }
  return (await cache.counts).get(name) || null
}
