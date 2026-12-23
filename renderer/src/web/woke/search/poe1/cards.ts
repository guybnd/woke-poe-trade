// PoE 1's divination cards in Ctrl+Space: a card's full set against its
// reward, and a map's cards (Divcord).
import { shallowRef } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { loadCardDrops } from '../../card-drops/card-drops'
import type { CardDropData } from '../../card-drops/card-drops'
import type { PriceItem } from '../../market/types'
import { loadTipItems } from '../../ui/tooltip/item-tip'
import type { TipItem } from '../../ui/tooltip/tip-content'
import { mapCardsLookup } from '../lookups/card-drops'
import { cardLookup } from '../lookups/cards'
import type { CardInfo } from '../lookups/cards'
import { madeOnce } from '../provider'
import type { SearchProvider } from '../provider'

// Rewards and stack sizes, from the tooltips' file.
const tips = shallowRef<Record<string, TipItem> | null>(null)
onSharedDataChange(() => { tips.value = null })

export const knownItem = (ns: string, name: string) => !!ITEM_BY_REF(ns as BaseType['namespace'], name)?.length

export function cardsIn (items: readonly PriceItem[], tips: Record<string, TipItem>): Map<string, CardInfo> {
  const out = new Map<string, CardInfo>()
  for (const i of items) {
    const tip = i.type === 'DivinationCard' ? tips[i.name] : undefined
    if (tip?.n && tip.d && !out.has(i.name)) out.set(i.name, { stack: tip.n, lines: tip.d.split('\n') })
  }
  return out
}
const lookupIn = madeOnce((file: Record<string, TipItem>) =>
  madeOnce((items: readonly PriceItem[]) => cardLookup(cardsIn(items, file), knownItem)))

export const divCards: SearchProvider = {
  id: 'div-cards',
  lookup: () => {
    const file = tips.value
    return file ? (q, ctx) => lookupIn(file)(ctx.items)(q, ctx) : () => []
  },
  open: () => {
    if (!tips.value) loadTipItems().then(items => { if (items) tips.value = items })
  }
}

const drops = shallowRef<CardDropData | null>(null)
export const mapCards: SearchProvider = {
  id: 'map-cards',
  lookup: () => mapCardsLookup(drops.value),
  open: () => {
    if (!drops.value) loadCardDrops().then(d => { if (d) drops.value = d }).catch(() => {})
  }
}
