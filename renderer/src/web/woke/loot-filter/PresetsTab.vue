<template>
  <div :class="$style.wrap">
    <div v-if="shown('chaosRecipe')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.chaosRecipe.on">Chaos recipe: unidentified item level 60-74 rares</WToggle>
        <WInfo text="One colour per slot. Click a slot to drop it once you have enough." />
      </div>
      <div class="flex flex-wrap gap-1">
        <WChip v-for="s in RECIPE_SLOTS" :key="s.key" clickable :active="p.chaosRecipe.slots.includes(s.key)"
          :title="p.chaosRecipe.slots.includes(s.key) ? `Stop showing ${s.label.toLowerCase()} (that slot is full)` : `Show ${s.label.toLowerCase()} again`"
          @click="toggleSlot(s.key)">
          <span :class="$style.swatch" :style="{ background: `rgb(${s.colour.join(',')})` }" /> {{ s.label }}
        </WChip>
      </div>
    </div>

    <div v-if="shown('bigger')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.bigger.on">Bigger labels: never smaller than</WToggle>
        <WField v-model.number="biggerSize" type="number" style="width: 4.5rem;" aria-label="Smallest label font size" />
        <LabelPreview text="Orb of Augmentation" :style-override="{ fontSize: p.bigger.size }" :extras="false" />
      </div>
    </div>

    <div v-if="shown('colourBlind')" :class="$style.card">
      <WToggle v-model="p.colourBlind.on">Colour-blind safe beams and map icons</WToggle>
      <div class="flex items-center gap-2 text-xs w-dim">
        <span v-for="(to, from) in SWAPS" :key="from" class="flex items-center gap-1">
          <span :class="$style.dot" :style="{ background: poeColour(from) }" /> {{ from }} <i class="fas fa-arrow-right w-faint" />
          <span :class="$style.dot" :style="{ background: poeColour(to) }" /> {{ to }}
        </span>
      </div>
    </div>

    <div v-if="shown('msBoots')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.msBoots.on">Highlight boots with movement speed while levelling</WToggle>
        <WInfo text="Magic and rare boots with Runner's or better, with a border and a sound." />
      </div>
    </div>

    <div v-if="shown('volume')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.volume.on">Drop sound volume</WToggle>
        <WField v-model.number="volumePercent" type="number" suffix="%" style="width: 5rem;" aria-label="Drop sound volume" />
        <WInfo text="Every alert sound at this share of its volume. Works with quiet mode." />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WChip, WField, WInfo, WToggle } from '../ui'
import LabelPreview from './LabelPreview.vue'
import type { LootFilterWidget } from './widget'
import type { Presets } from './presets'
import { RECIPE_SLOTS } from './presets'
import { poeColour } from './colours'

const props = defineProps<{
  config: LootFilterWidget
  // The presets to show, as a section of a Loot page (Look & sound, Recipes,
  // Levelling).
  only: ReadonlyArray<keyof Presets>
}>()
const shown = (k: keyof Presets) => props.only.includes(k)

const p = computed(() => props.config.presets)
const SWAPS: Record<string, string> = { Green: 'Blue', Brown: 'Yellow', Red: 'Orange', Pink: 'Purple' }

const volumePercent = computed({
  get: () => p.value.volume.percent,
  set: (v: number) => { if (Number.isFinite(v) && v >= 5 && v <= 100) p.value.volume.percent = Math.round(v) }
})
const biggerSize = computed({
  get: () => p.value.bigger.size,
  set: (v: number) => { if (Number.isInteger(v) && v >= 25 && v <= 45) p.value.bigger.size = v }
})

function toggleSlot (key: string) {
  const slots = p.value.chaosRecipe.slots
  p.value.chaosRecipe.slots = slots.includes(key) ? slots.filter(s => s !== key) : [...slots, key]
}
</script>

<style module>
.wrap { padding: 8px 0 0; display: flex; flex-direction: column; gap: 8px; }
.card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px 10px;
  background: var(--w-panel-2);
  border-radius: var(--w-r-sm);
}
.swatch {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: var(--w-r-sm);
}
.dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: 50%;
}
</style>
