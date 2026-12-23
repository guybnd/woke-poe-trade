<template>
  <!-- The held currency in one bar (Guy, 17 Dec, pick A): the orb, its omens
       beside it, its price and Use. -->
  <div :class="$style.pickedTop">
    <WIcon :item="action.name" size="lg" title="" />
    <span :class="$style.pickedName">
      <span v-item-tip="{ name: action.name }">{{ action.name }}</span>
      <span v-if="action.minLevel" :class="[css.chip, css.badge]" style="--tone: var(--w-accent)">lvl {{ action.minLevel }}+</span>
      <span v-if="outcome.ok && outcome.says.length" :class="[css.chip, css.badge]" style="--tone: var(--w-gold, #d9b25a)" :title="outcome.notes.join('\n')" data-craft-says>{{ outcome.says.join(', ') }}</span>
      <i v-if="outcome.notes.length" :class="css.help" :title="outcome.notes.join('\n')" data-craft-notes>?</i>
    </span>
    <!-- Omens keep their tooltips while a currency is held: you pick them with it in hand. -->
    <span v-if="omens.length" :class="$style.omens" data-tip-while-quiet>
      <button
        v-for="o in omens" :key="o.name"
        v-item-tip="{ name: o.name }"
        :class="[$style.omen, { [css.on]: on.includes(o.name) }]"
        :data-craft-omen="o.name"
        @click="emit('omen', o.name)">
        <WIcon :item="o.name" size="md" :fallback="'fas fa-eye'" title="" />
      </button>
    </span>
    <span class="grow" />
    <WPrice :chaos="chaos" :unit="action.name === 'Divine Orb' ? 'chaos' : 'auto'" />
    <span v-if="action.op === 'forgemark'" class="w-dim" :class="css.small" data-craft-use-hint>Click a modifier on the item</span>
    <button v-else class="w-btn w-btn--primary" :disabled="!canUse" data-craft-use @mouseenter="emit('hoverUse', true)" @mouseleave="emit('hoverUse', false)" @click="emit('use')">Use</button>
  </div>
</template>

<script setup lang="ts">
import { WIcon, WPrice, vItemTip } from '../ui'
import type { CraftAction, CraftOmen } from './actions'
import type { Outcome } from './engine'
import css from './craft-lists.module.css'

defineProps<{
  action: CraftAction
  outcome: Outcome
  /** The omens that change it, and the names of those on. */
  omens: CraftOmen[]
  on: string[]
  chaos: number | null
  canUse: boolean
}>()
const emit = defineEmits<{ omen: [string], use: [], hoverUse: [boolean] }>()
</script>

<style module>
.pickedTop { display: flex; gap: var(--w-s2); align-items: center; }
.pickedName { font-size: var(--w-fs-md); font-weight: 600; display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; }
.omens { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; }
.omen { width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); opacity: 0.6; }
.omen img { width: 24px; height: 24px; object-fit: contain; }
.omen:hover { opacity: 1; }
</style>
