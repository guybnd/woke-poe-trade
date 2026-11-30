<template>
  <!-- woke: a divination card on the instant card: what its full set gives, in the
       game's colours, and the set's price against the reward's (Guy, 2026-11-28). -->
  <section v-if="tip" :class="$style.root" data-testid="instant-card-set" data-goto-spot="card-set">
    <div :class="$style.head">Full set of {{ tip.n }} gives</div>
    <template v-for="(line, l) in lines" :key="l">
      <!-- Click: check the reward, as its row in the side list did (Guy's pick B, 2026-11-29). -->
      <button v-if="l === 0 && reward && checkable" type="button" :class="[$style.reward, $style.check]" v-item-tip="{ name: reward.name, count: reward.count > 1 ? reward.count : undefined }" data-testid="instant-card-set-reward" @click="check">
        <span v-for="(p, i) in line" :key="i" :class="$style[`t-${p.tone}`]">{{ p.text }}</span>
      </button>
      <div v-else :class="$style.reward">
        <span v-for="(p, i) in line" :key="i" :class="$style[`t-${p.tone}`]">{{ p.text }}</span>
      </div>
    </template>
    <div v-if="setText" :class="$style.sum" data-testid="instant-card-set-sum">
      <span>{{ tip.n }} cards <w-price-text :text="setText" /></span>
      <template v-if="rewardText">
        <span :class="$style.dot">·</span><span :title="rewardPrice?.approx" :data-reward-approx="rewardPrice?.approx ? '' : undefined">reward <w-price-text :text="rewardText" /></span>
        <span v-if="gain" :class="gain.up ? 'w-up' : 'w-down'" data-testid="instant-card-set-gain">{{ gain.text }}</span>
      </template>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import { loadTipItems } from '../ui/tooltip/item-tip'
import { parseMarkup } from '../ui/tooltip/tip-content'
import { cardReward } from '../ui/tooltip/card-tip-extras'
import { usePrice } from '../shared/price'
import { formatChaos } from '../ui/format'
import { WPriceText, vItemTip } from '../ui'
import type { PriceCheckInput } from '../ui/tooltip/item-menu-logic'

const props = defineProps<{
  name: string
  /** The card's own price in chaos (poe.ninja's), if it has one. */
  chaos: number | null
}>()
const emit = defineEmits<{
  /** A price check of the reward, for the price check window to open. */
  check: [input: PriceCheckInput]
}>()

const tip = shallowRef<{ d: string, n: number } | null>(null)
watch(() => props.name, (name) => {
  tip.value = null
  loadTipItems().then(items => {
    const t = items?.[name]
    if (props.name === name && t?.d && t.n) tip.value = { d: t.d, n: t.n }
  }).catch(() => {})
}, { immediate: true })

const lines = computed(() => tip.value ? parseMarkup(tip.value.d, 'text') : [])
const reward = computed(() => cardReward(tip.value ?? undefined))
// A random unique ("Weapon", "Ring") names no item: nothing to check.
const checkable = computed(() => !!reward.value && !!ITEM_BY_REF(reward.value.ns, reward.value.name)?.length)
const price = usePrice()
const fmt = (c: number) => formatChaos(c, price.divine.value)
const setChaos = computed(() => tip.value && props.chaos != null && props.chaos > 0 ? props.chaos * tip.value.n : null)
// A unique at a random roll, or corrupted, is an estimate (reward-price.ts): "~".
const rewardPrice = computed(() => {
  const r = reward.value
  return r ? price.rewardOf(r.name, r.ns, r.corrupted) : null
})
const rewardChaos = computed(() => rewardPrice.value && reward.value ? rewardPrice.value.chaos * reward.value.count : null)
const about = computed(() => rewardPrice.value?.approx ? '~' : '')
const setText = computed(() => setChaos.value != null ? fmt(setChaos.value) : null)
const rewardText = computed(() => rewardChaos.value != null ? about.value + fmt(rewardChaos.value) : null)
const gain = computed(() => {
  if (setChaos.value == null || rewardChaos.value == null) return null
  const pct = Math.round((rewardChaos.value / setChaos.value - 1) * 100)
  if (pct === 0) return { text: `${about.value}even`, up: true }
  return { text: `${about.value}${pct > 0 ? '+' : '−'}${Math.abs(pct)}%`, up: pct > 0 }
})

// Loaded on the click: the price check path isn't needed until then.
let seq = 0
async function check () {
  const r = reward.value
  if (!r) return
  const mine = ++seq
  const { priceCheckRequest } = await import('../ui/tooltip/item-price-check')
  const input = await priceCheckRequest({ name: r.name, rarity: r.ns === 'UNIQUE' ? 'unique' : undefined }).catch(() => null)
  if (input && mine === seq && reward.value === r) emit('check', input)
}
</script>

<style module>
.root { display: flex; flex-direction: column; align-items: center; gap: 2px; font-size: calc(15px * var(--w-text-scale, 1)); text-align: center; }
.head { color: var(--w-dim); }
.reward { font-size: calc(17px * var(--w-text-scale, 1)); line-height: 1.3; }
.check { font: inherit; font-size: calc(17px * var(--w-text-scale, 1)); background: none; border: 0; padding: 0; cursor: pointer; text-align: center; }
.check:hover span, .check:focus-visible span { text-decoration: underline; text-underline-offset: 3px; }
.sum { display: flex; flex-wrap: wrap; justify-content: center; gap: 0 6px; color: var(--w-dim); margin-top: 2px; }
.dot { color: var(--w-faint); }
.t-label { color: var(--w-faint); }
.t-value { color: #fff; }
.t-text { color: var(--w-r-normal); }
.t-mod { color: var(--w-r-magic); }
.t-dim { color: var(--w-dim); }
.t-gem { color: var(--w-r-gem); }
.t-corrupted { color: var(--w-down); }
.t-mutated { color: var(--w-corrupt); }
.t-unique { color: var(--w-r-unique); }
.t-rare { color: var(--w-r-rare); }
.t-currency { color: var(--w-r-currency); }
.t-card { color: var(--w-r-divination); }
</style>
