// PoE 2's trade search from words in Ctrl+Space ("trade ring 70 life 30 fire
// res"): lookups/trade-words.ts, shared with PoE 1. A provider of registry.ts.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { appTradeUrl, forgetNames, namedItem, statTradeId, tradeWordsLookup } from '../lookups/trade-words'
import type { Poe2SearchProvider } from './registry'

onSharedDataChange(forgetNames)

export const provider: Poe2SearchProvider = {
  id: 'trade-words',
  order: 58,
  lookup: () => tradeWordsLookup(statTradeId, namedItem, appTradeUrl(getTradeEndpoint()))
}
