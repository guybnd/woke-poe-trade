<template>
  <!-- woke: one line in the game look (Guy's pick 4 A, 2026-12-20): a small-caps
       label, the count and the price with its coin, in the player's unit. -->
  <div v-if="show" :class="$style.row" data-stack-value>
    <span :class="$style.cell">
      <span :class="$style.label">{{ t('trade_result.you_have') }}</span>
      <span :class="$style.num">×{{ value.have.amount }}</span>
      <span :class="$style.arrow" aria-hidden="true">→</span>
      <WPriceText :class="$style.num" :text="value.have.price" />
    </span>
    <span v-if="value.oneStack" :class="$style.cell">
      <span :class="$style.label">{{ t('trade_result.stack') }}</span>
      <span :class="$style.num">×{{ value.oneStack.amount }}</span>
      <span :class="$style.arrow" aria-hidden="true">→</span>
      <WPriceText :class="$style.num" :text="value.oneStack.price" />
    </span>
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType, computed } from 'vue'
import { useI18n } from '@/web/i18n'
import { usePoeninja, displayRounding } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { getDetailsId } from '../trends/getDetailsId'
import { ParsedItem } from '@/parser'
import { ItemFilters } from '../filters/interfaces'
import { unitText } from '@/web/woke/ui/small-unit'
import WPriceText from '@/web/woke/ui/WPriceText.vue'

export default defineComponent({
  components: { WPriceText },
  props: {
    filters: {
      type: Object as PropType<ItemFilters>,
      required: true
    },
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    }
  },
  setup (props) {
    const { findPriceByQuery, autoCurrency, exaltRate } = usePoeninja()
    const { selectedId } = useLeagues()

    function getPriceFor (n: number) {
      const one = findPriceByQuery(getDetailsId(props.item)!)!

      // woke: PoE 2's small unit is the exalt (small-unit.ts): "0 chaos" said nothing there.
      // An Exalted Orb in chaos, never "N ex".
      const ex = props.item.info.refName === 'Exalted Orb' ? undefined : exaltRate.value
      const price = (props.item.info.refName === 'Divine Orb')
        ? (ex ? { min: n * one.chaos / ex, max: n * one.chaos / ex, currency: 'ex' as const } : { min: n * one.chaos, max: n * one.chaos, currency: 'chaos' as const })
        : ex || !exaltRate.value ? autoCurrency(n * one.chaos) : { min: n * one.chaos, max: n * one.chaos, currency: 'chaos' as const }

      // A few Exalted Orbs are a fraction of a chaos: "1/6", not "0".
      // The unit as a price text writes it ("15 c", "3 ex"), so WPriceText draws its coin.
      return `${displayRounding(price.min, !ex && !!exaltRate.value && price.min < 1)} ${unitText(price.currency)}`
    }

    const { t } = useI18n()

    return {
      t,
      show: computed(() => {
        // woke: poe.ninja only holds the league picked in settings.
        if (props.filters.trade.league !== selectedId.value) return false
        const id = getDetailsId(props.item)
        return Boolean(props.filters.stackSize && id && findPriceByQuery(id))
      }),
      value: computed(() => {
        return {
          have: {
            amount: props.filters.stackSize!.value,
            price: getPriceFor(props.filters.stackSize!.value)
          },
          oneStack: props.item.stackSize ? {
            amount: props.item.stackSize.max,
            price: getPriceFor(props.item.stackSize.max)
          } : null
        }
      })
    }
  }
})
</script>

<style module>
.row {
  display: flex; flex-wrap: wrap; align-items: baseline; column-gap: var(--w-s4); row-gap: var(--w-s1);
  margin-top: var(--w-s2); padding: 6px 2px 0;
  border-top: 1px solid var(--w-chip-line);
  line-height: 1.3; color: var(--w-fg);
}
.cell { display: inline-flex; align-items: baseline; gap: 5px; white-space: nowrap; }
.label {
  font-family: var(--w-caps-face); font-variant: small-caps; letter-spacing: 0.03em;
  color: var(--w-dim);
}
.num { font-family: var(--w-num); font-variant-numeric: tabular-nums; }
.arrow { font-family: var(--w-num); color: var(--w-dim); opacity: 0.7; }
</style>
