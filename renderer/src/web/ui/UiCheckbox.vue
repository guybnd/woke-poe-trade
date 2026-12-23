<template>
  <button class="w-apt-choice flex gap-x-1 items-baseline text-left" :class="{ on: checked }"
    @click="emit('update:modelValue', checked ? values[1] : values[0])">
    <i v-if="checked" class="fas fa-check-square"></i>
    <i v-else class="far fa-square"></i>
    <slot />
  </button>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps({
  modelValue: { type: null, default: undefined },
  /** What ticked and unticked stand for. */
  values: { type: Array, default: () => [true, false] }
})
const emit = defineEmits<{ 'update:modelValue': [value: any] }>() // eslint-disable-line @typescript-eslint/no-explicit-any
const checked = computed(() => props.modelValue === props.values[0])
</script>
