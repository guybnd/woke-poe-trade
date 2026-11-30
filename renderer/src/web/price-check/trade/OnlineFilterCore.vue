<template>
  <div class="flex gap-x-8">
    <div class="flex flex-col gap-y-1">
      <div class="mb-1">
        <UiToggle
          :disabled="context === 'settings'"
          :modelValue="filters.offline"
          @update:modelValue="onOfflineUpdate">{{ t(':offline_toggle') }}</UiToggle>
      </div>
      <template v-if="api === 'trade'">
        <UiRadio v-model="filters.listed" :disabled="context === 'settings'" :value="null">{{ t(':listed_any_time') }}</UiRadio>
        <UiRadio v-model="filters.listed" :disabled="context === 'settings'" value="1day">{{ t(':listed_1day') }}</UiRadio>
        <UiRadio v-model="filters.listed" :disabled="context === 'settings'" value="3days">{{ t(':listed_3days') }}</UiRadio>
        <UiRadio v-model="filters.listed" :disabled="context === 'settings'" value="1week">{{ t(':listed_1week') }}</UiRadio>
        <UiRadio v-model="filters.listed" :disabled="context === 'settings'" value="2weeks">{{ t(':listed_2weeks') }}</UiRadio>
        <UiRadio v-model="filters.listed" :disabled="context === 'settings'" value="1month">{{ t(':listed_1month') }}</UiRadio>
        <UiRadio v-model="filters.listed" :disabled="context === 'settings'" value="2months">{{ t(':listed_2months') }}</UiRadio>
      </template>
    </div>
    <div class="flex flex-col gap-y-1">
      <div class="mb-1">
        <UiToggle v-if="api === 'bulk'" :class="{ 'invisible': filters.offline }"
          v-model="filters.onlineInLeague">{{ t(':in_league_toggle') }}</UiToggle>
        <UiToggle v-if="api === 'trade'" :class="{ 'invisible': filters.offline }"
          v-model="filters.merchantOnly">{{ t(':merchant_toggle') }}</UiToggle>
      </div>
      <UiRadio v-for="league of tradeLeagues" :key="league.id"
        v-model="filters.league" :value="league.id" :disabled="context === 'settings'">{{ league.id }}</UiRadio>
      <!-- woke: PoE 2's own price options (trade2 trade_filters.price; Guy's pick P2 A). PoE 1's
           "Both Orbs" (chaos_divine) means any currency there (poe2-trade.ts), so Any shows it. -->
      <template v-if="api === 'trade' && poe2">
        <UiRadio class="mt-3" v-model="poe2Currency" :value="null">{{ t(':currency_any') }}</UiRadio>
        <UiRadio v-for="o in POE2_PRICE_OPTIONS" :key="o.id" data-no-item-tip="a trade filter choice: which currency listings ask for" v-model="poe2Currency" :value="o.id">{{ o.label }}</UiRadio>
      </template>
      <template v-else-if="api === 'trade'">
        <UiRadio class="mt-3" v-model="filters.currency" :value="null">{{ t(':currency_any') }}</UiRadio>
        <UiRadio data-no-item-tip="a trade filter choice: which currency listings ask for" v-model="filters.currency" value="chaos">{{ t(':currency_only_chaos') }}</UiRadio>
        <UiRadio data-no-item-tip="a trade filter choice: which currency listings ask for" v-model="filters.currency" value="divine">{{ t(':currency_only_div') }}</UiRadio>
        <UiRadio data-no-item-tip="a trade filter choice: which currency listings ask for" v-model="filters.currency" value="chaos_divine">{{ t(':currency_chaos_div') }}</UiRadio>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { PropType, computed } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { useI18nNs } from '@/web/i18n'
import type { ItemFilters } from '../filters/interfaces'
import { useLeagues } from '@/web/background/Leagues'

import UiRadio from '@/web/ui/UiRadio.vue'
import UiToggle from '@/web/ui/UiToggle.vue'

const props = defineProps({
  filters: {
    type: Object as PropType<ItemFilters['trade']>,
    required: true
  },
  api: {
    type: String as PropType<'trade' | 'bulk'>,
    required: true
  },
  context: {
    type: String as PropType<'price-check' | 'settings'>,
    default: 'price-check'
  }
})

const { list: tradeLeagues } = useLeagues()

const poe2 = isPoe2Data()
// trade2's own ids (static filters.json, 2026-12-01).
const POE2_PRICE_OPTIONS = [
  { id: 'exalted', label: 'Exalted Orb' },
  { id: 'divine', label: 'Divine Orb' },
  { id: 'chaos', label: 'Chaos Orb' },
  { id: 'exalted_divine', label: 'Exalted or Divine Orbs' }
]
const poe2Currency = computed({
  get: () => props.filters.currency === 'chaos_divine' ? null : props.filters.currency,
  set: (v: string | null) => { props.filters.currency = v }
})
const { t } = useI18nNs('online_filter')

function onOfflineUpdate (offline: boolean) {
  const { filters } = props
  filters.offline = offline
  if (props.api === 'trade') {
    filters.listed = (offline) ? '2months' : null
  }
}
</script>
