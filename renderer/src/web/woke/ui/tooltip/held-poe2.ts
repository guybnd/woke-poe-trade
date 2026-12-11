// PoE 2's "You have N" (pick "youhave"): stash sync's items, loaded on first
// use so startup code doesn't grow (held.ts).
import { hostRequest } from '../../shared/host'
import type { CachedTabs } from './held'

interface Poe2Synced { league?: string, items?: Array<{ name: string, typeLine: string, baseType?: string, frameType: number, stack: number }> }

// PoE 2 stash sync's items as one tab (null: sync off, or not synced).
export function poe2Held (reply: unknown, league: string): CachedTabs | null {
  const r = reply as Poe2Synced | null
  if (!r || typeof r !== 'object' || !Array.isArray(r.items) || r.league !== league) return null
  return { tabs: [{ items: r.items.map(i => ({ name: i.name, typeLine: i.typeLine, baseType: i.baseType, frame: i.frameType, stack: i.stack })) }] }
}

// The stash sync reply Net worth already holds for that league, else main's
// file (no site call either way).
export async function poe2Reply (league: string): Promise<unknown> {
  const { poe2Stash } = await import('../../net-worth/poe2-stash-store')
  const held = poe2Stash.value
  if (held?.league === league && held.readAt != null) return held
  return await hostRequest('poe2-stash', { league })
}
