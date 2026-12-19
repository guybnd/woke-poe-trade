<template>
  <div :class="$style.wrap" data-allowance-rules>
    <div :class="$style.sub">Trade site rules</div>
    <div v-for="p in policies" :key="p.label" :class="$style.row" :data-allowance-rule="p.key">
      <span :class="[$style.label, { 'w-warn': p.queued }]">{{ p.label }}</span>
      <span class="w-num" :class="$style.rules">
        <template v-for="(r, i) in p.rules" :key="i"><template v-if="i"> · </template>{{ r.active }}/{{ r.max }} in {{ r.window }}s</template>
      </span>
      <span class="w-num" :class="[$style.queue, { 'w-warn': p.queued }]">{{ p.queued ? `${p.queued} waiting` : '' }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
// The trade site's own limits, as the limiter sees them now: what the old
// "Rate limiting" tab beside the price check showed, in the allowance card
// (Guy's pick A, 2026-12-19). Loaded with the card, never at startup.
import { computed } from 'vue'
import { RATE_LIMIT_RULES } from '@/web/price-check/trade/common'

const POLICIES = [
  { key: 'search', label: 'Searches', rules: RATE_LIMIT_RULES.SEARCH },
  { key: 'exchange', label: 'Exchange', rules: RATE_LIMIT_RULES.EXCHANGE },
  { key: 'fetch', label: 'Item reads', rules: RATE_LIMIT_RULES.FETCH }
] as const

const policies = computed(() => POLICIES.map(p => {
  const rules = Array.from(p.rules).map(rl => ({ max: rl.max, window: rl.window, active: rl.stack.length, queue: rl.queue.value }))
  return { key: p.key, label: p.label, rules, queued: Math.max(0, ...rules.map(r => r.queue)) }
}))
</script>

<style module>
.wrap { display: grid; gap: 2px; margin-top: 4px; }
.sub { color: var(--w-dim); font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps); }
.row { display: grid; grid-template-columns: 6rem minmax(0, 1fr) auto; gap: 6px; align-items: baseline; font-size: var(--w-fs-xs); }
.label { color: var(--w-dim); }
.rules { color: var(--w-fg); }
.queue { text-align: right; }
</style>
