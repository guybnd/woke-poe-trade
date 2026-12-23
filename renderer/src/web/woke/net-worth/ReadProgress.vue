<template>
  <!-- A read in progress (polish pick A): the label and "3 / 12" over a lit bar,
       or, on a window that already shows numbers, just a thin bar under them. -->
  <div :class="[$style.read, thin ? $style.thin : $style.full]" role="progressbar" :aria-label="label"
    :aria-valuemin="0" :aria-valuemax="total ?? undefined" :aria-valuenow="done ?? undefined" data-read-progress>
    <div :class="$style.head">
      <span :class="$style.caps">{{ label }}</span>
      <span v-if="total" class="w-num" :class="$style.count" data-read-count>{{ done }} / {{ total }}</span>
    </div>
    <div v-if="note" class="w-num" :class="$style.count" data-read-note>{{ note }}</div>
    <div :class="$style.bar"><i :class="{ [$style.busy]: !total }" :style="total ? { width: pct + '%' } : undefined" /></div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ label: string, done?: number | null, total?: number | null, thin?: boolean, note?: string }>()
// Never quite empty, so the bar shows a read has begun.
const pct = computed(() => props.total ? Math.max(4, Math.min(100, (props.done ?? 0) / props.total * 100)) : 0)
</script>

<style module>
.read { display: flex; flex-direction: column; gap: 4px; }
.full { padding: var(--w-s3) var(--w-pad); }
.thin { padding: 3px var(--w-pad) 0; text-align: right; border-bottom: 1px solid var(--w-line); }
.head { display: flex; justify-content: space-between; gap: var(--w-s2); align-items: baseline; }
.thin .head { justify-content: flex-end; }
.caps { font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps); color: var(--w-dim); }
.count { font-size: var(--w-fs-xs); color: var(--w-dim); }
.bar { position: relative; height: 3px; overflow: hidden; background: color-mix(in srgb, var(--w-gold) 12%, transparent); }
.thin .bar { height: 2px; }
.bar i { display: block; height: 100%; background: var(--w-gold); box-shadow: 0 0 6px color-mix(in srgb, var(--w-gold-hi) 60%, transparent); transition: width .3s; }
/* No count yet: a short lit piece slides across. */
.bar i.busy { position: absolute; left: 0; width: 30%; }
@media (prefers-reduced-motion: no-preference) { .bar i.busy { animation: slide 1.2s ease-in-out infinite; } }
/* From left -30% to 100%, as a transform (in its own width: 30%): no relayout a frame. */
@keyframes slide { from { transform: translateX(-100%); } to { transform: translateX(333.3333%); } }
</style>
