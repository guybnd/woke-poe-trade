<template>
  <!-- woke: gear steps its rarity: Any, Magic (bases to craft or recombine), Rare.
       Every label stays in the grid cell, so the chip keeps its width under the mouse. -->
  <button type="button" data-rarity-chip data-caption="Rarity"
    class="filter-name-corrupted filter-name-rarity" :data-step="now" :class="{ clash: !!clash, on: now !== 'nonunique' }"
    :title="title"
    @click="nextRarity(rarity)">
    <w-icon item="Orb of Transmutation" size="sm" title="" />
    <span class="filter-name-corrupted-labels">
      <span v-for="step of RARITY_STEPS" :key="step.value"
        :class="{ shown: step.value === now }">{{ step.label }}</span>
    </span>
  </button>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon } from '@/web/woke/ui'
import type { FilterOrGroup, ItemFilters } from './interfaces'
import { RARITY_STEPS, rarityStep, nextRarity, magicAffixClash } from './rarity-chip'
import { isPoe2Data } from '@/assets/data'

const props = defineProps<{
  rarity: NonNullable<ItemFilters['rarity']>
  stats?: FilterOrGroup[]
}>()

const now = computed(() => rarityStep(props.rarity))
const clash = computed(() => now.value === 'magic' ? magicAffixClash(props.stats) : null)
const title = computed(() => {
  const step = RARITY_STEPS.find(s => s.value === now.value)!
  // PoE 2 has no Recombinator: magic bases are for crafting.
  const magic = isPoe2Data() ? 'bases to craft' : 'bases to craft or recombine'
  const base = `Rarity filter: searching ${step.what}. Click to change: Any, Magic (${magic}), Rare.`
  return clash.value ? `${clash.value} ${base}` : base
})
</script>

<style>
/* The chip takes the rarity's colour; amber when Magic can't match the ticked mods. */
.filter-name-rarity.on[data-step="magic"] { border-color: var(--w-r-magic); color: var(--w-r-magic); background: color-mix(in srgb, var(--w-r-magic) 14%, transparent); }
.filter-name-rarity.on[data-step="rare"] { border-color: var(--w-r-rare); color: var(--w-r-rare); background: color-mix(in srgb, var(--w-r-rare) 10%, transparent); }
.filter-name-rarity.on.clash { border-color: var(--w-warn); color: var(--w-warn); background: color-mix(in srgb, var(--w-warn) 12%, transparent); }
</style>
