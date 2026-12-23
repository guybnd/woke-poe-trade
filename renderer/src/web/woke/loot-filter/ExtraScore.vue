<template>
  <!-- A base's extra score: 5 points a click, or click the number and type. -->
  <span :class="[$style.wrap, value > 0 ? $style.plus : value < 0 ? $style.minus : '']" data-extra-score>
    <button type="button" :aria-label="`${label}: 5 less`" title="5 less" @click="emit('step', -5)">−</button>
    <span v-if="mixed" :title="title">mixed</span>
    <ClickNum v-else :value="value" signed clearable :step="1" :label="label" :title="title" @set="n => emit('set', n)" @clear="emit('set', 0)" />
    <button type="button" :aria-label="`${label}: 5 more`" title="5 more" @click="emit('step', 5)">+</button>
  </span>
</template>

<script setup lang="ts">
import ClickNum from './ClickNum.vue'
defineProps<{ value: number, label: string, title?: string, mixed?: boolean }>()
const emit = defineEmits<{ set: [n: number], step: [by: number] }>()
</script>

<style module>
.wrap { display: inline-flex; align-items: center; gap: 4px; font-variant: normal; font-size: var(--w-fs-sm); color: var(--w-dim); }
.wrap button { width: 20px; height: 22px; padding: 0; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); color: var(--w-gold-hi, #e6c98a); cursor: pointer; }
.wrap button:hover { border-color: var(--w-accent); }
.plus { color: #8fd18a; }
.minus { color: #e08a8a; }
</style>
