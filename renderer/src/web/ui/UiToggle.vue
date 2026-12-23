<template>
  <button class="w-apt-choice" :class="[$style.toggle, { on: modelValue }]" @click="emit('update:modelValue', !modelValue)">
    <i v-if="modelValue" class="fas fa-toggle-on pr-1 text-gray-300"></i>
    <i v-else class="fas fa-toggle-off pr-1 text-gray-600"></i>
    <slot />
  </button>
</template>

<script setup lang="ts">
defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [on: boolean] }>()
</script>

<style lang="postcss" module>
.toggle {
  @apply flex items-center;
  height: 1.375rem;
}
.toggle:disabled, .toggle:disabled > i { @apply text-gray-600; }
</style>
