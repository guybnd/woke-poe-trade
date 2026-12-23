// What the trade site's search and its bulk exchange have in common.
import type { ParsedItem } from '@/parser'
import type { FilterOrGroup, ItemFilters } from '../filters/interfaces'

export { poeWebApi as getTradeEndpoint } from '@/web/Config'
export { RATE_LIMIT_RULES, adjustRateLimits, preventQueueCreation, restrictedMs } from './rate-limits'

/** A seller, as both list them. */
export interface Account {
  name: string
  lastCharacterName: string
  online?: { status?: 'afk' } | null
}

export type AccountStatus = 'offline' | 'online' | 'afk'

export function statusOf (account: Account): AccountStatus {
  if (!account.online) return 'offline'
  return account.online.status === 'afk' ? 'afk' : 'online'
}

/** Listings name accounts as `Name#1234`; settings may hold it with or without the number. */
export function isOwnAccount (listed: string, configured: string): boolean {
  const mine = (configured ?? '').trim()
  return mine !== '' && (listed === mine || listed.split('#')[0] === mine)
}

/** The item's id on the bulk exchange; undefined for what isn't traded there. */
export function tradeTag (item: ParsedItem): string | undefined {
  return item.info.tradeTag
}

/** Where to look an item up: a ticked mod can only be searched for on the trade site. */
export function apiToSatisfySearch (item: ParsedItem, stats: FilterOrGroup[], filters: ItemFilters): 'trade' | 'bulk' {
  const anyTicked = stats.some(row => !(row.group ? row.meta : row).disabled) ||
    filters.addedMods?.some(mod => !mod.disabled)
  return (anyTicked || tradeTag(item) == null) ? 'trade' : 'bulk'
}
