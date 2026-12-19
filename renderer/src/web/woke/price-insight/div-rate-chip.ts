// DivRateChip.vue's state: the rate in the player's unit (div-rate.ts) and its
// hover card. The chip has no left-click: the unit is the player's one pick,
// switched by right-click (the price unit menu every price has) or in
// Settings › General, never by a toggle of the chip's own.
import { computed, shallowRef } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { activeGame } from '../game'
import { offerPriceMenu } from '../ui/layer'
import { tipZoom } from '../ui/popup-zoom'
import { exaltRateRaw, priceUnit } from '../ui/small-unit'
import { divRateView } from './div-rate'

/** The hover card's anchor: the chip's box and zoom, or null when hidden. One price check window, one card. */
export const divRateCard = shallowRef<{ anchor: DOMRect, zoom: number } | null>(null)

export function useDivRateChip () {
  const { xchgRate, initialLoading } = usePoeninja()
  const view = computed(() => divRateView({ game: activeGame.value, unit: priceUnit.value, divine: xchgRate.value, exalt: exaltRateRaw.value }))
  const loading = computed(() => initialLoading())

  function show (e: MouseEvent) {
    const el = e.currentTarget as HTMLElement | null
    if (!el) return
    divRateCard.value = { anchor: el.getBoundingClientRect(), zoom: tipZoom(el) }
  }
  function hide () { divRateCard.value = null }
  function onMenu (e: MouseEvent) {
    hide()
    offerPriceMenu(e)
  }
  return { view, loading, card: divRateCard, show, hide, onMenu }
}
