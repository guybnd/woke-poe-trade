// Quest items in PoE 2's Ctrl+Space (registry.ts): what each does, where it
// drops, its quest and act (quest-items/quest-items.ts, data/poe2/quest-items.json).
import { AppConfig } from '@/web/Config'
import { loadQuestItems, questItemLookup, questTables } from '../../quest-items/quest-items'
import type { QuestTable } from '../../quest-items/quest-items'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

let askedAt = 0
function load () {
  if (questTables.poe2.value || AppConfig().language !== 'en' || Date.now() - askedAt < 60_000) return
  askedAt = Date.now()
  loadQuestItems('poe2').catch(e => { console.warn('[search] PoE 2 quest items', e) })
}

let cached: { t: QuestTable | null, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'quest-items',
  order: 70,
  lookup: () => {
    const t = AppConfig().language === 'en' ? questTables.poe2.value : null
    if (!t) load()
    if (cached?.t !== t) cached = { t, lookup: questItemLookup(t) }
    const inner = cached.lookup
    return (query, ctx) => { if (!t) load(); return inner(query, ctx) }
  }
}
