<template>
  <!-- Session analytics' empty, loading and error states (Guy's pick a5 A,
       2026-12-20): faint rows in the list's final shape, one short line under
       them with the full reason in its tip, and Try again on an error. -->
  <div :class="$style.wrap" :data-ghost="state" :aria-busy="state === 'loading' || undefined">
    <div :class="[$style.rows, { [$style.shimmer]: state === 'loading' }]" aria-hidden="true">
      <template v-if="shape === 'maps'">
        <div :class="$style.day"><span :class="$style.bar" style="width: 3.5rem" /><span :class="$style.bar" style="width: 5rem; margin-left: auto" /></div>
        <div v-for="i in rows" :key="i" :class="$style.mapRow">
          <span :class="$style.bar" style="width: 2.25rem" />
          <span :class="$style.bar" :style="{ width: `${WIDTHS[(i - 1) % WIDTHS.length]}%` }" />
          <span />
          <span :class="$style.bar" style="width: 2.25rem; justify-self: end" />
        </div>
      </template>
      <template v-else-if="shape === 'nights'">
        <div v-for="i in rows" :key="i" :class="$style.night">
          <span :class="$style.nightTop">
            <span :class="$style.bar" :style="{ width: `${WIDTHS[(i - 1) % WIDTHS.length] * 0.6}%` }" />
            <span :class="$style.bar" style="width: 5.5rem; margin-left: auto" />
            <span :class="$style.bar" style="width: 2.5rem" />
          </span>
          <span :class="$style.bar" style="width: 100%; height: 6px" />
        </div>
      </template>
      <template v-else>
        <div v-for="i in rows" :key="i" :class="$style.listRow">
          <span :class="$style.bar" :style="{ width: `${WIDTHS[(i - 1) % WIDTHS.length]}%` }" />
          <span :class="$style.bar" style="width: 3rem; margin-left: auto" />
        </div>
      </template>
    </div>
    <div v-if="state !== 'loading'" :class="$style.line" :title="tip && errTip(tip)" data-ghost-line>
      <i v-if="state === 'error'" class="fas fa-exclamation-triangle w-down" aria-hidden="true" />
      <WIcon v-else-if="art" v-bind="art" size="sm" title="" />
      <i v-else-if="icon" :class="icon" aria-hidden="true" />
      <span>{{ line }}</span>
      <WButton v-if="state === 'error' && retry" size="sm" icon="fas fa-redo" data-ghost-retry @click="emit('retry')">Try again</WButton>
      <slot />
    </div>
  </div>
</template>

<script setup lang="ts">
import { errTip } from './history-days'
import { WButton, WIcon } from '../ui'

withDefaults(defineProps<{
  // The list it stands in for: Map history's rows, Play sessions' strips, or a plain table.
  shape?: 'maps' | 'nights' | 'list'
  state: 'empty' | 'loading' | 'error'
  rows?: number
  // Two or three words; the full reason goes in `tip`.
  line?: string
  tip?: string
  art?: { mechanic?: string, item?: string, currency?: string }
  icon?: string
  // An error offers Try again (emits retry).
  retry?: boolean
}>(), { shape: 'list', rows: 3, line: '', tip: undefined, art: undefined, icon: undefined, retry: false })
const emit = defineEmits<{ retry: [] }>()
const WIDTHS = [58, 44, 51, 36, 62]
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 2px; }
.rows { display: flex; flex-direction: column; opacity: 0.55; }
.bar { display: inline-block; height: 9px; border-radius: var(--w-r-sm); background: var(--w-panel-3); }
.shimmer { opacity: 1; }
.shimmer .bar {
  position: relative; overflow: hidden; background: var(--w-panel-2);
}
/* The sweep moves on its own layer (transform), so the bar isn't repainted
   every frame: a 4x-wide strip of 2x-wide gradient tiles slides one tile. */
.shimmer .bar::after {
  content: ''; position: absolute; top: 0; bottom: 0; left: 0; width: 400%;
  background: linear-gradient(90deg, var(--w-panel-2), var(--w-panel-3), var(--w-panel-2)) 0 0 / 50% 100% repeat-x;
  animation: ghostShimmer 1.4s linear infinite;
}
@keyframes ghostShimmer { from { transform: translateX(-50%); } to { transform: none; } }
@media (prefers-reduced-motion: reduce) { .shimmer .bar::after { animation: none; transform: translateX(-50%); } }
.day { display: flex; align-items: center; gap: 8px; padding: 4px 0 5px; border-bottom: 1px solid var(--w-line-strong); }
.mapRow { display: grid; grid-template-columns: 3rem minmax(0, 1fr) 1.75rem 3.25rem; gap: 8px; align-items: center; height: var(--w-row-h, 28px); }
.night { display: flex; flex-direction: column; gap: 6px; padding: 8px 0; border-top: 1px solid var(--w-line-soft); }
.nightTop { display: flex; gap: 10px; align-items: center; }
.listRow { display: flex; align-items: center; gap: 8px; height: var(--w-row-h, 28px); }
.line {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 8px var(--w-pad);
  color: var(--w-dim);
  font-size: var(--w-fs-md);
}
</style>
