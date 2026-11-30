<template>
  <!-- Chaos or divine as one button with the orb's picture; a click swaps
       (Guy's audit D1, 2026-11-29). -->
  <button type="button" class="w-dropchip" :title="`${cur.label}. Click for ${other.label.toLowerCase()}`" :aria-label="`Values in ${cur.label.toLowerCase()}`"
    data-no-item-tip="a unit switch, not an item" data-orb-toggle @click="emit('update:modelValue', other.value)">
    <WIcon :currency="cur.orb" size="sm" />
    <span>{{ cur.label }}</span>
  </button>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import WIcon from './WIcon.vue'

// `options`: the chaos value first, then the divine one (each place names them its own way).
// `small`: 'ex' names the first one Exalted (PoE 2's everyday unit).
const props = defineProps<{ modelValue: string, options: [string, string], small?: 'chaos' | 'ex' }>()
const emit = defineEmits<{ 'update:modelValue': [v: string] }>()
const units = computed(() => [
  props.small === 'ex' ? { value: props.options[0], label: 'Exalted', orb: 'Exalted Orb' } : { value: props.options[0], label: 'Chaos', orb: 'Chaos Orb' },
  { value: props.options[1], label: 'Divine', orb: 'Divine Orb' }
])
const cur = computed(() => units.value.find(u => u.value === props.modelValue) ?? units.value[0])
const other = computed(() => units.value.find(u => u !== cur.value)!)
</script>
