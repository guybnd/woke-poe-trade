<template>
  <!-- woke: gear steps its rarity: Any, Normal (white bases), Magic (bases to craft or recombine), Rare.
       Maps, waystones, tablets, flasks, charms and relics step the same way (no Rare where none exist).
       Every label stays in the grid cell, so the chip keeps its width under the mouse.
       On a magic or rare item, Normal prices its base as a white (white-route.ts, Guy's pick C1). -->
  <button type="button" data-rarity-chip data-caption="Rarity" data-goto-spot="rarity-chip"
    class="filter-name-corrupted filter-name-rarity" :data-step="now" :class="{ clash: !!clash, on: now !== 'nonunique' }"
    :title="title"
    @click="step">
    <w-icon :item="icon" size="sm" title="" />
    <span class="filter-name-corrupted-labels">
      <span v-for="step of steps" :key="step.value"
        :class="{ shown: step.value === now }">{{ step.label }}</span>
    </span>
  </button>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon } from '@/web/woke/ui'
import type { FilterOrGroup, ItemFilters } from './interfaces'
import { rarityStepsFor, rarityStep, rarityStepIcon, magicAffixClash, normalModClash } from './rarity-chip'
import { stepRarityChip } from '@/web/woke/price-insight/white-route'
import { ItemRarity, type ParsedItem } from '@/parser'
import { isValuableBasetype } from '@/web/price-check/trends/getDetailsId'
import { isPoe2Data } from '@/assets/data'

const props = defineProps<{
  rarity: NonNullable<ItemFilters['rarity']>
  filters: ItemFilters
  item: ParsedItem
  stats?: FilterOrGroup[]
}>()

function step () {
  stepRarityChip(props.item, props.filters, props.stats ?? [])
}

const steps = computed(() => rarityStepsFor(props.item))
const now = computed(() => rarityStep(props.rarity))
const icon = computed(() => rarityStepIcon(now.value, isPoe2Data()))
const clash = computed(() => now.value === 'magic' ? magicAffixClash(props.stats) : now.value === 'normal' ? normalModClash(props.stats) : null)
const title = computed(() => {
  const step = steps.value.find(s => s.value === now.value) ?? steps.value[0]
  const pick = steps.value.map(s => s.label).join(', ')
  const base = `Rarity filter: searching ${step.what}. Click to change: `
  let text: string
  if (isValuableBasetype(props.item)) {
    // PoE 2 has no Recombinator: magic bases are for crafting.
    const magic = isPoe2Data() ? 'bases to craft' : 'bases to craft or recombine'
    // On a magic or rare item, Normal prices this base as a white.
    const normal = props.item.rarity === ItemRarity.Normal ? 'white bases' : 'this base as a white: mods off, item level and influence on'
    text = `${base}Any, Normal (${normal}), Magic (${magic}), Rare.`
  } else {
    text = `${base}${pick}.`
  }
  return clash.value ? `${clash.value} ${text}` : text
})
</script>

<style>
/* The chip takes the rarity's colour; amber when Normal or Magic can't match the ticked mods. */
.filter-name-rarity.on[data-step="normal"] { border-color: var(--w-r-normal); color: var(--w-r-normal); background: color-mix(in srgb, var(--w-r-normal) 12%, transparent); }
.filter-name-rarity.on[data-step="magic"] { border-color: var(--w-r-magic); color: var(--w-r-magic); background: color-mix(in srgb, var(--w-r-magic) 14%, transparent); }
.filter-name-rarity.on[data-step="rare"] { border-color: var(--w-r-rare); color: var(--w-r-rare); background: color-mix(in srgb, var(--w-r-rare) 10%, transparent); }
.filter-name-rarity.on.clash { border-color: var(--w-warn); color: var(--w-warn); background: color-mix(in srgb, var(--w-warn) 12%, transparent); }
</style>
