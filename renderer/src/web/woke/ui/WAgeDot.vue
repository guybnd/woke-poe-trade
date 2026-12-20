<template>
  <!-- A footer's data age as a dot and a short age (round-2 polish, 19 Dec):
       green fresh, amber aging, faint stale, gold pulsing while loading. -->
  <span :class="[$style.age, $style[state]]" :title="title" data-age-dot :data-age-state="state">
    <span :class="$style.dot" aria-hidden="true" /><slot name="before" />{{ text }}<slot />
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { ago, freshness } from './format'

const props = withDefaults(defineProps<{
  // When the data was read (ms); null while there is none yet.
  at: number | null | undefined
  loading?: boolean
  freshMin?: number
  staleMin?: number
  // Where the data comes from, for the hover ("poe.ninja").
  source?: string
}>(), { loading: false, freshMin: 15, staleMin: 120, source: '' })

const state = computed(() => props.loading ? 'loading' : props.at ? freshness(props.at, props.freshMin, props.staleMin) : 'stale')
const text = computed(() => props.loading ? 'loading' : props.at ? ago(props.at) : '—')
const title = computed(() => {
  const from = props.source ? ` from ${props.source}` : ''
  if (props.loading) return `Reading prices${from}`
  return props.at ? `Prices${from}, read ${new Date(props.at).toLocaleString()}` : `No prices${from} yet`
})
</script>

<style module>
.age {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-family: var(--w-small);
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.dot { flex: none; width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
.fresh .dot { background: var(--w-up); }
.aging .dot { background: var(--w-warn); }
.stale { color: var(--w-faint); }
.stale .dot { background: var(--w-faint); }
.loading .dot { background: var(--w-gold); animation: wAgePulse 1.2s ease-in-out infinite; }
@keyframes wAgePulse { 50% { opacity: 0.25; } }
@media (prefers-reduced-motion: reduce) { .loading .dot { animation: none; } }
</style>
