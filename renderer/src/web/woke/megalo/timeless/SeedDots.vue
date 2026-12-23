<template>
  <span :class="$style.dots" :aria-label="`${count}`">
    <template v-if="count > 0 && count <= 5"><i v-for="n in count" :key="n" :class="$style.dot" /></template>
    <template v-else-if="count"><i :class="$style.dot" /> {{ count }}</template>
    <span v-else :class="$style.none">0</span>
  </span>
</template>

<script setup lang="ts">
// How many of your passives get a stat: a dot each, or a dot and the number
// from six on. The colour is the row's --c.
defineProps<{ count: number }>()
</script>

<style module>
.dots { display: inline-flex; align-items: center; gap: 3px; font-variant-numeric: tabular-nums; }
.dot { width: 0.65em; height: 0.65em; border-radius: 50%; background: var(--c); }
.none { color: var(--w-dim); }
</style>
