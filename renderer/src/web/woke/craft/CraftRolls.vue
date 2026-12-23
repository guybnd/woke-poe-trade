<template>
  <!-- A unique's rolls in its one view: the totals, then each number in its range -->
  <CraftTotals v-if="stats.length" :stats="stats" />
  <section :class="[css.group, isShut('rolls') && css.shut]">
    <CraftGroupHead fold="rolls" tone="var(--w-accent)" title="Each number in its range" :count="rolls.length" />
    <CraftRollRows :rolls="rolls" />
  </section>
</template>

<script setup lang="ts">
import CraftGroupHead from './CraftGroupHead.vue'
import CraftRollRows from './CraftRollRows.vue'
import CraftTotals from './CraftTotals.vue'
import type { RollRow, StatOutcome } from './divine'
import { isShut } from './folds'
import css from './craft-lists.module.css'

defineProps<{ stats: StatOutcome[], rolls: RollRow[] }>()
</script>
