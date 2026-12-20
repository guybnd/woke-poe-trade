// PoE 1 exchange items the trade site no longer lists: 3.30's old scarabs, the
// Sacrifice and Mortal fragments and a few others (items.ndjson tradeRetired,
// scripts/trade-retired.mjs). The price check says "Retired item" for them
// instead of sending an exchange query with an id the site no longer knows
// (Guy's pick B, 2026-12-20). PoE 2's data never carries the flag; the check
// is by game too, so a stray flag can't stop a PoE 2 search.
import { isPoe2Data } from '@/assets/data'
import type { ParsedItem } from '@/parser'

export function isRetiredItem (item: Pick<ParsedItem, 'info'>): boolean {
  return !isPoe2Data() && item.info.tradeRetired === true
}
