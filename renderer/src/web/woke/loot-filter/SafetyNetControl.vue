<template>
  <!-- "Never hide value" (safety.ts, poe2/safety2.ts): the safety net's switch
       and line, one control for PoE 1's Prices page and PoE 2's editor. -->
  <div class="flex items-center gap-2" data-safety-net>
    <WToggle :model-value="on" @update:model-value="v => emit('update:on', v)">Always show anything worth</WToggle>
    <WField v-model.number="value" type="number" :suffix="suffix" :step="step" style="width: 5.5rem;" :label="label" />
    <span class="w-dim text-xs">{{ on ? caught : 'off' }}</span>
    <WInfo :text="info" />
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WField, WInfo, WToggle } from '../ui'

const props = defineProps<{
  on: boolean
  line: number
  // The unit after the number ("c", "div") and the field's name for readers.
  suffix: string
  label: string
  // What the net shows now ("3 items"), when on.
  caught: string
  info: string
  step?: number | string
}>()
const emit = defineEmits<{
  (e: 'update:on', v: boolean): void
  (e: 'update:line', v: number): void
}>()

const value = computed({
  get: () => props.line,
  set: (v: number) => { if (Number.isFinite(v) && v > 0) emit('update:line', v) }
})
</script>
