<template>
  <span class="w-seg">
    <button v-for="opt in options" :key="opt.value" type="button"
      :aria-pressed="opt.value === modelValue" :title="opt.title" v-bind="opt.attrs"
      :data-tone="opt.tone" @click="emit('update:modelValue', opt.value)"><i v-if="opt.icon" :class="opt.icon" class="w-seg-ico" aria-hidden="true" />{{ opt.label }}</button>
  </span>
</template>

<script setup lang="ts">
// The look is in controls.css (.w-seg). `attrs` goes on that option's button
// (data-* hooks, as { 'data-run-summary-tab': '' }). `icon`: a Font Awesome
// class before the label; `tone`: 'up' or 'down' lights it green or red.
defineProps<{
  modelValue: string
  options: Array<{ value: string, label: string, title?: string, attrs?: Record<string, string>, icon?: string, tone?: 'up' | 'down' }>
}>()
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void }>()
</script>
