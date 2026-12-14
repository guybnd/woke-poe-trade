<template>
  <div :class="$style.wrap" class="w-scroll" data-price-review>
    <div :class="$style.head">
      <WToggle :model-value="on" data-price-review-toggle data-goto-spot="price-review" @update:model-value="setOn">Review price moves before they apply</WToggle>
      <span class="w-dim text-xs w-num">
        <template v-if="updatedAt">prices from {{ agoPhrase(updatedAt) }}</template>
        <template v-else>waiting for prices</template>
      </span>
    </div>

    <div v-if="!on" :class="$style.note" class="text-sm w-dim">
      Off: when poe.ninja's price moves an item to another step on the Loot tab, it moves by itself once the price has held past the step's line for a day.
      Turn this on to see each move here first and Apply or Keep it.
    </div>

    <template v-else>
      <div :class="$style.bar">
        <span><b>{{ waiting.length ? `${waiting.length} item${waiting.length > 1 ? 's' : ''}` : 'Nothing' }}</b> {{ waiting.length ? 'would move' : 'waiting' }}</span>
        <span class="grow" />
        <WButton v-if="waiting.length" size="sm" variant="ghost" data-price-review-keep-all @click="answer(waiting, 'keep')">Keep all where they are</WButton>
        <WButton v-if="waiting.length" size="sm" variant="primary" data-price-review-apply-all @click="answer(waiting, 'apply')">Apply all</WButton>
      </div>
      <div v-if="!waiting.length" :class="$style.note" class="text-sm w-dim">
        No price moves are waiting. A price that would put an item on another step shows up here, and the item stays where it is until you answer.
      </div>
      <div v-for="m in waiting" :key="m.key" :class="$style.row" data-price-review-row>
        <span v-item-tip="itemRefFromName(m.name)" :class="$style.name" class="w-trunc">{{ m.name }}</span>
        <span class="w-faint text-xs w-trunc" :class="$style.cat">{{ catName(m.cat) }}</span>
        <span class="w-num text-sm" :class="$style.price">{{ priceText(m.ref) }} <span class="w-faint">→</span> <span :class="m.live > m.ref ? $style.up : $style.down">{{ priceText(m.live) }}</span></span>
        <span class="text-sm" :class="$style.steps">{{ stepName(m.from) }} <span class="w-faint">→</span> <b :class="m.to > m.from ? $style.up : $style.down">{{ stepName(m.to) }}</b></span>
        <WButton size="sm" variant="ghost" icon="fas fa-lock" :title="`Keep ${m.name} at ${stepName(m.from)}. It asks again if the price moves it to other steps.`" data-price-review-keep @click="answer([m], 'keep')">Keep</WButton>
        <WButton size="sm" variant="ghost" icon="fas fa-check" :title="`Move ${m.name} to ${stepName(m.to)}`" data-price-review-apply @click="answer([m], 'apply')">Apply</WButton>
      </div>

      <template v-if="kept.length">
        <div class="w-group-label" :class="$style.label">Kept by you</div>
        <div v-for="m in kept" :key="m.key" :class="$style.row" data-price-review-kept>
          <span v-item-tip="itemRefFromName(m.name)" :class="$style.name" class="w-trunc">{{ m.name }}</span>
          <span class="w-faint text-xs w-trunc" :class="$style.cat">{{ catName(m.cat) }}</span>
          <span class="w-num text-sm" :class="$style.price">{{ priceText(m.ref) }} <span class="w-faint">· now</span> {{ priceText(m.live) }}</span>
          <span class="text-sm" :class="$style.steps">stays {{ stepName(m.from) }}</span>
          <WButton size="sm" variant="ghost" icon="fas fa-unlock" :title="`Ask about ${m.name} again`" @click="answer([m], 'unkeep')">Let it move</WButton>
        </div>
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WButton, WToggle, agoPhrase, vItemTip, itemRefFromName } from '../ui'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { PriceReview } from './step-hold'
import { ALL_CATEGORIES } from './currency-weights'
import { CSTEP_NAMES } from './currency-settings'
import { lootPriceText } from './loot-game'

const props = defineProps<{ store: LootFilterStore, config: LootFilterWidget }>()

const on = computed(() => props.config.presets.currency.review === true)
function setOn (v: boolean) {
  if (v) props.config.presets.currency.review = true
  else delete props.config.presets.currency.review
}
const updatedAt = computed(() => props.store.prices.updatedAt?.value ?? null)

// Biggest price change first: what the market did most.
const swing = (m: PriceReview) => Math.abs(Math.log(m.live / m.ref))
const waiting = computed(() => props.store.priceReview.value.filter(m => !m.kept).sort((a, b) => swing(b) - swing(a)))
const kept = computed(() => props.store.priceReview.value.filter(m => m.kept))

function answer (list: readonly PriceReview[], how: 'apply' | 'keep' | 'unkeep') {
  props.store.answerPrices(list.map(m => ({ key: m.key, live: m.live })), how)
}

const catName = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.name ?? id
const stepName = (s: number) => CSTEP_NAMES[s] ?? 'Hidden'
const priceText = lootPriceText
</script>

<style module>
.wrap {
  max-height: min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  flex: 1 1 auto;
  min-height: 0;
  padding: 6px 0 10px;
  display: flex;
  flex-direction: column;
}
.head {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 4px var(--w-pad) 8px;
  border-bottom: 1px solid var(--w-line-soft);
}
.bar {
  position: sticky;
  top: 0;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px var(--w-pad);
  background: var(--w-panel);
  border-bottom: 1px solid var(--w-line-soft);
}
.note { padding: 8px var(--w-pad); }
.label { padding: 10px var(--w-pad) 4px; }
.row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 4px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
  min-width: 0;
}
.name { flex: 1 1 10rem; min-width: 0; }
.cat { flex: 0 1 9rem; min-width: 0; }
.price { flex: 0 0 auto; }
.steps { flex: 0 0 9rem; }
.up { color: var(--w-up); }
.down { color: var(--w-down); }
</style>
