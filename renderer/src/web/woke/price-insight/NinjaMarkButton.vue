<template>
  <!-- woke: poe.ninja's mark on the price check's name line, icon only (WOKEPOET-933, Guy's pick N1).
       Its price and change are in the hover; a click opens the chart. With no poe.ninja row,
       the clock stands for this search's own past checks. -->
  <button type="button" :class="[$style.btn, { [$style.on]: on, [$style.apart]: apart, [$style.faded]: faded }]"
    :aria-pressed="on" :aria-label="mine ? 'Chart of my checks' : 'poe.ninja chart'" :title="title">
    <i v-if="mine" class="fas fa-history" :class="$style.mine" />
    <ninja-mark v-else :class="$style.mark" />
  </button>
</template>

<script setup lang="ts">
import NinjaMark from './NinjaMark.vue'

defineProps<{
  title: string
  /** The chart is open. */
  on?: boolean
  /** The listings sit a quarter or more from poe.ninja. */
  apart?: boolean
  /** poe.ninja isn't counted for this search. */
  faded?: boolean
  /** No poe.ninja row: the search's own checks. */
  mine?: boolean
}>()
</script>

<style module>
.btn {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: calc(24px * var(--w-text-scale, 1));
  height: calc(24px * var(--w-text-scale, 1));
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
}
.btn:hover, .btn.on { border-color: var(--w-line-strong); background: var(--w-panel-3); }
.btn.apart { border-color: color-mix(in srgb, var(--w-warn) 70%, transparent); }
.btn.faded { opacity: .6; }
/* The button's hover, not the mark's own "poe.ninja". */
.mark { pointer-events: none; }
.mine { font-size: calc(12px * var(--w-text-scale, 1)); color: var(--w-dim); pointer-events: none; }
</style>
