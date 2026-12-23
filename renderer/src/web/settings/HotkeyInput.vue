<template>
  <!-- Press a key to set it. Its value shows as the placeholder: nothing is typed here. -->
  <input class="px-1 rounded bg-gray-900 font-poe text-center" :class="{ 'placeholder-red-400': !modelValue }"
    :placeholder="modelValue || t('settings.no_key')"
    @keydown.prevent @keyup.prevent.stop="take" />
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { KeyToCode, hotkeyToString } from '@ipc/KeyToCode'

const props = withDefaults(defineProps<{
  modelValue?: string | null
  /** The key alone: Ctrl, Shift or Alt with it is refused. */
  noModKeys?: boolean
  /** Can be changed but not cleared. */
  required?: boolean
}>(), { modelValue: null })
const emit = defineEmits<{ 'update:modelValue': [hotkey: string | null] }>()
const { t } = useI18n()

// The key's name as the main process knows it: A, 7, F5, PageUp.
function nameOf ({ code, key }: KeyboardEvent): string {
  // Ctrl + Pause is a key of its own.
  if (code === 'Pause' && key === 'Cancel') return 'Cancel'
  return code.replace(/^(Key|Digit)/, '')
}

function take (e: KeyboardEvent) {
  if (e.code === 'Backspace') {
    if (!props.required) emit('update:modelValue', null)
    return
  }
  const name = nameOf(e)
  if (!(KeyToCode as Record<string, number>)[name]) return
  const hotkey = hotkeyToString([name], e.ctrlKey, e.shiftKey, e.altKey)
  // Windows keeps F12 for debuggers.
  if (hotkey.includes('F12') || (props.noModKeys && hotkey.includes('+'))) return
  emit('update:modelValue', hotkey)
}
</script>
