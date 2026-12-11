<template>
  <!-- A rule's conditions with a tick, cross or "?" each (rule-conds.ts):
       the Alt+F card's "why", PoE 1's and PoE 2's alike. -->
  <div :class="$style.conds" data-cond-list>
    <div v-for="(c, i) in conditions" :key="i" class="w-trunc" :title="hover ? `${tri(c.result).title}: ${conditionText(c.condition, base)}` : undefined">
      <span :class="tri(c.result).cls">{{ tri(c.result).icon }}</span>
      {{ conditionText(c.condition, base) }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { conditionText, tri } from './rule-conds'
import type { ConditionResult } from './match'

withDefaults(defineProps<{
  conditions: ConditionResult[]
  // The item's base, named first in a long item list.
  base: string
  // A hover on each line saying what its mark means.
  hover?: boolean
}>(), { hover: false })
</script>

<style module>
.conds {
  font-family: var(--w-mono);
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  line-height: 1.6;
}
</style>
