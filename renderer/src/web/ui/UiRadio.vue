<template>
  <button class="w-apt-choice" :class="[$style.radio, { on: picked }]" @click="emit('update:modelValue', value)">
    <i v-if="picked" class="fas fa-check-circle"></i>
    <i v-else class="far fa-circle"></i>
    <slot />
  </button>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps({
  /** What this choice stands for. */
  value: { type: null, required: true },
  modelValue: { type: null, required: true }
})
const emit = defineEmits<{ 'update:modelValue': [value: any] }>() // eslint-disable-line @typescript-eslint/no-explicit-any
const picked = computed(() => props.modelValue === props.value)
</script>

<style lang="postcss" module>
.radio { @apply flex gap-x-1 items-baseline text-left; }
.radio:disabled, .radio:disabled > i { @apply text-gray-600; }
</style>
