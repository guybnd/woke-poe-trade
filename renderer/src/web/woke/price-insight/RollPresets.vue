<template>
  <div v-if="show" :class="$style.row" data-roll-presets :data-goto-spot="showBase ? 'base-preset' : undefined">
    <w-segmented :model-value="active" :options="options"
      @update:model-value="pick" />
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch, onUnmounted } from 'vue'
import { ItemRarity, ParsedItem } from '@/parser'
import { WSegmented } from '../ui'
import type { FilterOrGroup, ItemFilters } from '@/web/price-check/filters/interfaces'
import { applyRollPreset, activeRollPreset, canUseHighRolls, canUseRollPresets, RollPreset } from './roll-presets'
import { estimateWorth, valueChanges, applyValueChanges } from './mod-worth'
import { driverSeed } from './drivers'
import { checkedFair, modWorth } from './check-state'
import { isValuableBasetype } from '@/web/price-check/trends/getDetailsId'
import type { BaseState } from './base-preset'

const props = defineProps<{ stats: FilterOrGroup[], item: ParsedItem, filters?: ItemFilters, asBase?: boolean }>()
const emit = defineEmits<{ (e: 'apply', preset: RollPreset | 'value' | 'base'): void }>()

const showValue = computed(() => props.item.rarity === ItemRarity.Rare)

// Gear that isn't unique (base-preset.ts, loaded on the first click). The Base item search is one already.
const showBase = computed(() => !props.asBase && props.filters != null && !props.item.isUnidentified && isValuableBasetype(props.item))
const BASE_TITLE = 'Price it as its base: base, item level, influence, quality over 20; mods off. Click again to undo.'

const VALUE_TITLE = 'Tight on mods that carry the price, loose on the rest: a rough guess from each mod and its roll. Runs the search.'

// One short title per button, for every ticked mod; each runs the search.
const options = computed(() => [
  ...(showBase.value ? [{ value: 'base', label: 'Base', title: BASE_TITLE, attrs: { 'data-base-preset': '' } }] : []),
  { value: 'low', label: 'Any', title: 'Any roll of each ticked mod. Runs the search.' },
  { value: 'current', label: 'Near', title: 'Close to this item\'s rolls (map stats: this roll or better). Runs the search.' },
  ...(canUseHighRolls(props.stats) ? [{ value: 'high', label: 'Top', title: 'The best quarter of each ticked mod\'s range. Runs the search.' }] : []),
  ...(showValue.value ? [{ value: 'value', label: 'By value ≈', title: VALUE_TITLE }] : [])
])

const show = computed(() => showBase.value || canUseRollPresets(props.stats))

const worth = computed(() => {
  if (!showValue.value) return null
  const it = props.item
  const fair = checkedFair.value
  return estimateWorth(props.stats, {
    seed: driverSeed.value,
    fair: fair?.item === it ? fair.chaos : null
  })
})

watch(worth, (map) => {
  modWorth.value = map ? { item: props.item, map } : null
}, { immediate: true })
onUnmounted(() => {
  if (modWorth.value?.item === props.item) modWorth.value = null
})

// "By value" stays highlighted until a box or tick is changed by hand.
const valueSig = shallowRef<string | null>(null)
const sig = () => JSON.stringify(props.stats)
watch(() => props.item, () => { valueSig.value = null; base.value = null })

// "Base" stays lit until a box or tick is changed by hand; a second click puts the old ticks back.
let baseMod: typeof import('./base-preset') | undefined
const base = shallowRef<BaseState | null>(null)
const baseOn = computed(() => !!(base.value && props.filters && baseMod?.isBaseOn(base.value, props.filters, props.stats)))

const active = computed(() => {
  if (baseOn.value) return 'base'
  if (valueSig.value && valueSig.value === sig()) return 'value'
  return activeRollPreset(props.stats)
})

let baseBusy = false
async function pickBase (keepOn = false) {
  const { filters, item } = props
  if (!filters || baseBusy) return
  baseBusy = true
  try {
    baseMod ??= await import('./base-preset')
    // Another item or preset came up while the code loaded.
    if (props.item !== item || props.filters !== filters) return
    if (!(keepOn && baseOn.value)) base.value = baseMod.toggleBase(base.value, item, filters, props.stats)
    valueSig.value = null
    emit('apply', 'base')
  } finally { baseBusy = false }
}

// The base price chip's click: turn the Base step on (never off) and search. The Base item search only has to run.
defineExpose({ runBase: () => props.asBase ? emit('apply', 'base') : pickBase(true).catch(() => {}) })

function pick (value: string) {
  if (value === 'base') {
    pickBase().catch(() => {})
    return
  }
  // On the Base item search, the state kept is the Pseudo search's.
  if (!props.asBase) base.value = null
  if (value === 'value') {
    if (!worth.value) return
    applyValueChanges(props.stats, valueChanges(props.stats, worth.value))
    valueSig.value = sig()
    emit('apply', 'value')
    return
  }
  valueSig.value = null
  applyRollPreset(props.stats, value as RollPreset)
  emit('apply', value as RollPreset)
}
</script>

<style module>
.row {
  display: flex;
  align-items: center;
  margin-left: auto;
}
</style>
