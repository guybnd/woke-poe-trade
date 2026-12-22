<template>
  <div aria-busy="true" aria-label="Loading">
    <div v-for="i in rows" :key="i" class="w-row" :class="$style.row">
      <span :class="$style.bar" :style="{ width: `${widths[(i - 1) % widths.length]}%` }" />
      <span v-if="value" :class="[$style.bar, $style.value]" :style="{ width: `${10 + ((i * 7) % 9)}%` }" />
    </div>
  </div>
</template>

<script setup lang="ts">
// Grey rows in the final layout while data loads for the first time (pick L2),
// so nothing jumps when it lands (P12). Refreshes keep the old rows instead and
// set WPanel's `busy`.
withDefaults(defineProps<{ rows?: number, value?: boolean }>(), { rows: 4, value: true })
const widths = [58, 44, 51, 36, 62, 47]
</script>

<style module>
.row { display: flex; }
.row:hover { background: none; }
.bar {
  height: 10px; border-radius: var(--w-r-sm);
  position: relative; overflow: hidden; background: var(--w-panel-2);
}
/* The sweep moves on its own layer (transform), so the bar isn't repainted
   every frame: a 4x-wide strip of 2x-wide gradient tiles slides one tile. */
.bar::after {
  content: ''; position: absolute; top: 0; bottom: 0; left: 0; width: 400%;
  background: linear-gradient(90deg, var(--w-panel-2), var(--w-panel-3), var(--w-panel-2)) 0 0 / 50% 100% repeat-x;
  animation: shimmer 1.4s linear infinite;
}
@keyframes shimmer { from { transform: translateX(-50%); } to { transform: none; } }
@media (prefers-reduced-motion: reduce) { .bar::after { animation: none; transform: translateX(-50%); } }
.value { margin-left: auto; }
</style>
