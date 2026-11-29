<template>
  <!-- By price / Always show / Always hide as one slim track, each with its
       icon; the picked one lit in its own colour (Guy's S1 with S3's colours,
       2026-11-29). -->
  <span :class="[$style.track, { [$style.compact]: compact }]" role="group">
    <button v-for="o in options" :key="o.value" type="button" :aria-pressed="o.value === modelValue" :title="o.title"
      :class="[$style.opt, o.value === modelValue && $style[o.tone ?? 'gold']]" v-bind="o.attrs" @click="emit('update:modelValue', o.value)">
      <i :class="o.icon" aria-hidden="true" /><template v-if="!compact">{{ o.label }}</template>
    </button>
  </span>
</template>

<script setup lang="ts">
export interface ModeOption { value: string, label: string, icon: string, tone?: 'gold' | 'up' | 'down', title?: string, attrs?: Record<string, string> }
// `compact`: icons only (the hover names each).
defineProps<{ modelValue: string, options: ModeOption[], compact?: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [v: string] }>()
</script>

<style module>
.track { display: inline-flex; border: 1px solid var(--w-frame, #5a4630); border-radius: var(--w-r-sm); overflow: hidden; }
.opt {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 2px 10px; background: none; border: 0; border-left: 1px solid var(--w-line);
  color: var(--w-dim); font-size: var(--w-fs-sm); cursor: pointer; white-space: nowrap;
}
.opt:first-child { border-left: 0; }
.opt:hover { color: var(--w-fg); background: var(--w-panel-2); }
.opt i { font-size: .9em; }
.compact .opt { padding: 2px 8px; }
.gold { color: var(--w-gold-hi, var(--w-gold)); background: color-mix(in srgb, var(--w-gold) 16%, transparent); box-shadow: inset 0 -2px 0 var(--w-gold); }
.up { color: var(--w-up); background: color-mix(in srgb, var(--w-up) 14%, transparent); box-shadow: inset 0 -2px 0 var(--w-up); }
.down { color: var(--w-down); background: color-mix(in srgb, var(--w-down) 14%, transparent); box-shadow: inset 0 -2px 0 var(--w-down); }
</style>
