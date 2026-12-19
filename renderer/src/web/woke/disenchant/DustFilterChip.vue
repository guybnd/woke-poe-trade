<template>
  <!-- One filter as a chip with its art (pick A): click to type in place. -->
  <span v-if="editing" class="w-chip on" :class="$style.chip" :title="label">
    <WIcon :src="icon" :title="label" />
    <span>{{ sign }}</span>
    <input ref="input" class="w-num" :class="$style.input" type="text" inputmode="decimal" :value="draft" :aria-label="label"
      @input="draft = ($event.target as HTMLInputElement).value" @keydown.enter.prevent="commit" @keydown.esc.stop.prevent="cancel" @blur="commit">
    <slot name="after" />
  </span>
  <button v-else type="button" class="w-chip" :class="[$style.chip, { [$style.unset]: unset }]" :title="label" :aria-label="`${label}: ${text}`"
    :data-filter-chip="unset ? 'any' : 'set'" @click="edit">
    <WIcon :src="icon" :title="label" />
    <span>{{ sign }}</span>
    <span class="w-num">{{ text }}</span>
    <slot name="after" />
  </button>
</template>

<script setup lang="ts">
import { computed, nextTick, shallowRef } from 'vue'
import WIcon from '../ui/WIcon.vue'
import { chipText, chipUnset, chipValue } from './filter-chips'
import type { ChipKind } from './filter-chips'

const props = withDefaults(defineProps<{
  value: number | null | undefined
  kind: ChipKind
  icon: string
  sign: string
  // The words the chip stands for, in its hover and for screen readers.
  label: string
  // A value that always counts, even 0 (what 10k gold is worth): never "any".
  always?: boolean
}>(), { always: false })
const emit = defineEmits<{ (e: 'update', value: number | null): void }>()

const unset = computed(() => !props.always && chipUnset(props.value))
const text = computed(() => props.always ? (props.value ?? 0).toLocaleString('en-US', { maximumFractionDigits: 2 }) : chipText(props.value))

const editing = shallowRef(false)
const draft = shallowRef('')
const input = shallowRef<HTMLInputElement | null>(null)

function edit () {
  draft.value = unset.value ? '' : String(props.value ?? '')
  editing.value = true
  nextTick(() => { input.value?.focus(); input.value?.select() })
}
function commit () {
  if (!editing.value) return
  editing.value = false
  emit('update', chipValue(props.kind, draft.value))
}
function cancel () {
  editing.value = false
}
</script>

<style module>
.chip { cursor: pointer; }
.unset { border-style: dashed; }
.input {
  width: 5.5em; min-width: 0; padding: 0 2px; margin: 0;
  font: inherit; color: var(--w-fg);
  background: var(--w-well, var(--w-panel-2)); border: 0; outline: none;
}
</style>
