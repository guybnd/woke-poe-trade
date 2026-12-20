<template>
  <!-- Supply as a signal meter (round-2 polish, fl-supply): Low one bar, Medium
       two, High three, None three dim. The word and the count a day are in the
       hover and the label. -->
  <span v-if="level" :class="$style.bars" role="img" :aria-label="`Supply: ${level}`" :title="hover" :data-supply="level">
    <i v-for="i in 3" :key="i" :class="[$style.bar, i <= lit && $style.on]" :style="{ height: `${2 + i * 3}px` }" />
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { SupplyLevel } from './calc'

const props = defineProps<{ level: SupplyLevel | null, perDay?: number | null }>()

const LIT: Record<SupplyLevel, number> = { None: 0, Low: 1, Medium: 2, High: 3 }
const lit = computed(() => props.level ? LIT[props.level] : 0)
const hover = computed(() => {
  if (!props.level) return undefined
  const n = props.perDay
  if (props.level === 'None' || n == null || n <= 0) return `Supply: ${props.level}. No trades seen on the exchange.`
  const count = n >= 10 ? Math.round(n).toLocaleString('en-US') : Number(n.toFixed(1)).toString()
  return `Supply: ${props.level}, about ${count} a day on the exchange`
})
</script>

<style module>
.bars { display: inline-flex; align-items: flex-end; justify-content: flex-end; gap: 2px; height: 12px; vertical-align: middle; }
.bar { display: block; width: 4px; border-radius: 1px; background: var(--w-line); }
.on { background: var(--w-up); }
</style>
