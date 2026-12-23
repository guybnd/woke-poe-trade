<template>
  <!-- What a corrupting currency can do, one row each; a row with a list of enchantments unfolds. -->
  <div v-for="o in outcomes" :key="o.id" :class="css.rowWrap" :data-craft-corrupt="unique ? undefined : ''" :data-craft-vaal-outcome="unique ? o.id : undefined">
    <div :class="[css.row, lit === o.id && css.hoverRow]" @click="o.list && emit('toggle', o.id)" @mouseenter="emit('hover', o.id)" @mouseleave="emit('hover', null)">
      <span><WFoldCaret v-if="o.list" :open="isOpen(o.id)" /></span>
      <span :class="[css.badge, css.chip]" style="--tone: var(--w-mod-corrupted)">{{ OUTCOME_WORD[o.id] ?? badge }}</span>
      <span :class="css.rowText">{{ o.label }}<span v-if="o.list" class="w-dim" :class="css.small"> {{ o.list.length }} · each {{ pct(1 / o.list.length) }}</span></span>
      <span />
    </div>
    <div v-if="o.list && isOpen(o.id)" :class="css.tiers" data-craft-vaal-list>
      <div v-for="e in o.list" :key="e" :class="$style.vaalLine"><CraftText :text="e" /></div>
    </div>
  </div>
</template>

<script setup lang="ts">
import WFoldCaret from '../ui/WFoldCaret.vue'
import CraftText from './CraftText.vue'
import { OUTCOME_WORD, type CorruptOutcome } from './corrupting'
import { pct } from './sim'
import css from './craft-lists.module.css'

defineProps<{
  outcomes: CorruptOutcome[]
  /** The word for an outcome that has none of its own. */
  badge: string
  isOpen: (id: string) => boolean
  /** The outcome hovered in the odds strip. */
  lit?: string | null
  /** In a unique's Corruption section, not under the held currency. */
  unique?: boolean
}>()
const emit = defineEmits<{ toggle: [string], hover: [string | null] }>()
</script>

<style module>
.vaalLine + .vaalLine { border-top: 1px solid rgba(255, 255, 255, 0.04); }
/* A Vaal outcome's enchantments: words alone, so they take the whole width of the held orb's narrow box. */
.vaalLine { min-width: 0; overflow-wrap: anywhere; font-size: var(--w-fs-sm); padding: 2px 0; }
</style>
