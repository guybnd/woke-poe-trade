// Market's answers in PoE 2's Ctrl+Space (registry.ts): "market", "movers" or
// "watchlist" shows your PoE 2 watchlist with prices in exalts and the day's
// biggest moves, with a button that opens the Market window.
import { AppConfig } from '@/web/Config'
import { usePoeninja } from '@/web/background/Prices'
import { isWidgetTypeOn } from '../../modules'
import { MARKET_TRACKER_TYPE, marketState } from '../../market/widget'
import type { MarketTrackerWidget } from '../../market/widget'
import { lastWokePrices } from '../../market/hook'
import { findDivinePrice, findExaltPrice, parseDenseChunks } from '../../market/parse'
import type { DenseChunk } from '../../market/parse'
import { itemKey, namespaceForType } from '../../market/types'
import type { PriceItem } from '../../market/types'
import { asksForMarket, dayMovers, exaltText, pct } from './market-answers'
import type { Lookup, LookupCard, LookupRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

// One read of the loaded prices per load.
let parsed: { chunks: DenseChunk[], items: PriceItem[] } | null = null
function loadedItems (): PriceItem[] {
  const last = lastWokePrices()
  if (!last) return []
  if (parsed?.chunks !== last.chunks) parsed = { chunks: last.chunks, items: parseDenseChunks(last.chunks) }
  return parsed.items
}

function tracker (): MarketTrackerWidget | undefined {
  const config = AppConfig()
  if (!isWidgetTypeOn(config, MARKET_TRACKER_TYPE)) return undefined
  return config.widgets.find(w => w.wmType === MARKET_TRACKER_TYPE) as MarketTrackerWidget | undefined
}

function makeLookup (): Lookup {
  const ninja = usePoeninja()
  // Read here, so the card follows new prices.
  const loaded = ninja.updatedAt.value != null
  return (query) => {
    if (!asksForMarket(query)) return []
    const win = tracker()
    if (!win) return []
    const items = loaded ? loadedItems() : []
    const byKey = new Map(items.map(i => [itemKey(i), i]))
    const exalt = findExaltPrice(items)
    const divine = findDivinePrice(items)
    const watch = marketState(win).watchlist
    const watchRows: LookupRow[] = watch.map(w => {
      const live = byKey.get(itemKey(w)) ??
        (() => { const r = ninja.findPriceByQuery({ ns: namespaceForType(w.type), name: w.name, variant: w.variant || undefined }); return r ? { chaos: r.chaos } : null })()
      return {
        label: w.variant ? `${w.name} ${w.variant}` : w.name,
        item: { name: w.name, type: w.type },
        value: !live ? 'No price' : w.name === 'Exalted Orb' && divine ? `1 div / ${Math.round(divine / live.chaos)}` : exaltText(live.chaos, exalt, divine)
      }
    })
    const movers = dayMovers(items)
    const card: LookupCard = {
      id: 'poe2-market',
      group: 'Tools',
      name: 'Market',
      sub: watch.length ? `${watch.length} watched${exalt ? ' · prices in exalts' : ''}` : 'Every poe.ninja price, movers and a watchlist',
      icon: 'fas fa-chart-line',
      sections: [
        watchRows.length
          ? { label: 'Watchlist', rows: watchRows }
          : { label: 'Watchlist', text: ['Nothing watched yet. Star an item in Market, or Watch it from any item tooltip.'] },
        ...(movers.length
          ? [{
              label: 'Moved most today',
              rows: movers.map(m => ({
                label: m.item.variant ? `${m.item.name} ${m.item.variant}` : m.item.name,
                item: { name: m.item.name, type: m.item.type },
                note: pct(m.change),
                value: exaltText(m.item.chaos, exalt, divine)
              }))
            }]
          : []),
        ...(exalt && divine ? [{ text: [`Divine ${Math.round(divine / exalt)} ex · poe.ninja`] }] : [])
      ],
      actions: [{ label: 'Open Market', tool: MARKET_TRACKER_TYPE }]
    }
    return [card]
  }
}

export const provider: Poe2SearchProvider = { id: 'market', order: 22, lookup: makeLookup }
