<template>
  <span :class="$style.dots" :aria-label="`${count}`">
    <template v-if="count > 0"><i v-for="n in Math.min(count, 5)" :key="n" :class="$style.dot" /><b v-if="count > 5" :class="$style.more">{{ count }}</b></template>
    <span v-else :class="$style.none">0</span>
  </span>
</template>

<script setup lang="ts">
// How many of your passives get a stat: a dot each up to five, then the
// number after them, so more never looks like less. The colour is the row's --c.
defineProps<{ count: number }>()
</script>

<style module>
.dots { display: inline-flex; align-items: center; gap: 3px; font-variant-numeric: tabular-nums; }
.dot { width: 0.65em; height: 0.65em; border-radius: 50%; background: var(--c); }
.more { margin-left: 1px; font-weight: 600; }
.none { color: var(--w-dim); }
</style>
