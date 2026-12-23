<template>
  <!-- What a corrupting currency can do, one row each. In a unique's Corruption
       section (isOpen given) a row with a list of enchantments unfolds in place. -->
  <div v-for="o in outcomes" :key="o.id" :class="css.rowWrap" data-craft-corrupt :data-craft-vaal-outcome="o.id">
    <div :class="[css.row, lit === o.id && css.hoverRow]" @click="isOpen && o.list && emit('toggle', o.id)" @mouseenter="emit('hover', o.id)" @mouseleave="emit('hover', null)">
      <span v-if="isOpen"><WFoldCaret v-if="o.list" :open="isOpen(o.id)" /></span>
      <span :class="[css.badge, css.chip]" :style="{ '--tone': OUTCOME_TONE[o.id] ?? 'var(--w-mod-corrupted)' }">{{ OUTCOME_WORD[o.id] ?? badge }}</span>
      <span :class="css.rowText">{{ o.label }}<span v-if="isOpen && o.list" class="w-dim" :class="[css.small, $style.count]" data-craft-list-count>{{ o.list.length }}<template v-if="!o.chances"> · each {{ pct(1 / o.list.length) }}</template></span></span>
    </div>
    <div v-if="o.list && isOpen?.(o.id)" :class="css.tiers" data-craft-vaal-list>
      <div v-for="(e, n) in o.list" :key="e" :class="$style.vaalLine"><CraftText :text="e.replace(/\n/g, ' / ')" /><span v-if="o.chances" class="w-num w-dim"> {{ pct(o.chances[n]) }}</span></div>
    </div>
  </div>
</template>

<script setup lang="ts">
import WFoldCaret from '../ui/WFoldCaret.vue'
import CraftText from './CraftText.vue'
import { OUTCOME_TONE, OUTCOME_WORD, type CorruptOutcome } from './corrupting'
import { pct } from './sim'
import css from './craft-lists.module.css'

defineProps<{
  outcomes: CorruptOutcome[]
  /** The word for an outcome that has none of its own. */
  badge: string
  /** Which lists are unfolded; left out, the lists show elsewhere. */
  isOpen?: (id: string) => boolean
  /** The outcome hovered. */
  lit?: string | null
}>()
const emit = defineEmits<{ toggle: [string], hover: [string | null] }>()
</script>

<style module>
.count { margin-left: 0.5em; white-space: nowrap; }
.vaalLine + .vaalLine { border-top: 1px solid rgba(255, 255, 255, 0.04); }
.vaalLine { min-width: 0; overflow-wrap: anywhere; font-size: var(--w-fs-sm); padding: 2px 0; }
</style>
