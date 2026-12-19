<template>
  <div class="m-4 flex flex-col gap-2" data-testid="new-item-search">
    <div :class="$style.head" data-no-item-tip="the heading of the item being searched, which the player is hovering in game">
      <div class="min-w-0">
        <div v-if="query.name" class="text-base w-trunc" :class="$style.unique">{{ query.name }}</div>
        <div class="text-base w-trunc" :class="{ 'w-dim': query.name }">{{ query.type }}</div>
      </div>
      <span v-if="state === 'done' && !query.transfigured" class="w-count" :title="`${total.toLocaleString('en-US')} listed on the trade site`" data-new-item-count>{{ total.toLocaleString('en-US') }}</span>
    </div>
    <div><span class="w-chip" :title="note" data-new-item-note><i class="fas fa-info-circle" /> {{ noteShort }}</span></div>
    <!-- A new transfigured gem: the trade site can't find it by this name, so no search. -->
    <template v-if="query.transfigured" />
    <WSkeleton v-else-if="state === 'loading'" :rows="3" />
    <WBanner v-else-if="state === 'error'" :title="error" data-new-item-error>
      Trade search failed
      <template #actions>
        <WButton size="sm" icon="fas fa-redo" @click="search">Try again</WButton>
      </template>
    </WBanner>
    <div v-else>
      <div v-for="row in rows" :key="row.id" class="w-row" :class="$style.row" data-new-item-row>
        <span :class="$style.price" class="w-num">
          {{ row.priceAmount.toLocaleString('en-US', { maximumFractionDigits: 2 }) }}<img v-if="coinOf(row.priceCurrency)" :src="coinSrc(coinOf(row.priceCurrency)!)" :class="$style.coin" :alt="row.priceCurrency"><span :class="$style.word">{{ listingUnitWord(row.priceCurrency) }}</span>
        </span>
        <WPriceText :text="yourUnit(row)" class="w-num w-faint" :class="$style.yours" />
        <span class="w-num w-faint text-right" :title="row.relativeDate">{{ listingAge(row, nowMinute) }}</span>
      </div>
    </div>
    <div v-if="!query.transfigured"><WButton icon="fas fa-external-link-alt" @click="openTrade">Open on trade site</WButton></div>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import { AppConfig, poeWebApi } from '@/web/Config'
import { requestResults, requestTradeResultList } from '@/web/price-check/trade/pathofexile-trade'
import type { PricingResult, TradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { newItemNote, newItemNoteShort, newItemTradeBody, newItemTradeUrl } from './query'
import { listingAge, listingCoin, listingUnitWord } from './rows'
import { WBanner, WButton, WPriceText, WSkeleton } from '../ui'
import { coinSrc } from '../ui/coins'
import { nowMinute } from '../ui/format'
import { useInsight } from '@/web/woke/price-insight/useInsight'
import { toChaos, yourUnitText } from '@/web/woke/price-insight/insight'
import { sortByValue } from '@/web/woke/price-insight/listing-rows'
import type { NewItemQuery } from './query'

const props = defineProps<{ query: NewItemQuery, league: string }>()

const note = computed(() => newItemNote(props.query))
const noteShort = computed(() => newItemNoteShort(props.query))
const state = shallowRef<'loading' | 'error' | 'done'>('loading')
const error = shallowRef('')
const total = shallowRef(0)
const rows = shallowRef<PricingResult[]>([])
let run = 0
// Only the poe.ninja rates: the trade site's order mixes chaos and divine by its own ratios.
const { options: rates } = useInsight(shallowRef([]), computed(() => props.league))

async function search () {
  const mine = ++run
  if (props.query.transfigured) return
  state.value = 'loading'
  try {
    const body = newItemTradeBody(props.query) as unknown as TradeRequest
    const found = await requestTradeResultList(body, props.league)
    const listed = found.result.length
      ? await requestResults(found.id, found.result.slice(0, 10), { accountName: AppConfig().accountName })
      : []
    if (mine !== run) return
    total.value = found.total
    const opts = rates.value
    const chaosOf = opts.divine ? (row: PricingResult) => toChaos(row.priceAmount, row.priceCurrency, opts) : null
    rows.value = sortByValue(listed.filter(row => !row.isMine), chaosOf).slice(0, 6)
    state.value = 'done'
  } catch (e) {
    if (mine !== run) return
    error.value = (e as Error).message
    state.value = 'error'
  }
}

const coinOf = listingCoin
// The price in your unit, dim beside one asked in another ("≈ 180c").
function yourUnit (row: PricingResult): string | null {
  return yourUnitText(row.priceAmount, row.priceCurrency, rates.value)
}

function openTrade () {
  window.open(newItemTradeUrl(props.league, props.query, poeWebApi()))
}

watch(() => [props.query, props.league], () => { search() }, { immediate: true })
</script>

<style module>
.head { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--w-s2); }
.unique { color: var(--w-r-unique); }
.row { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; }
.price { display: inline-flex; align-items: center; gap: 3px; white-space: nowrap; }
.coin { width: 16px; height: 16px; object-fit: contain; flex: none; }
.word { color: var(--w-dim); font-size: var(--w-fs-sm); font-family: var(--w-label); }
.yours { font-size: var(--w-fs-sm); white-space: nowrap; }
</style>
