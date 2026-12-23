<template>
  <div class="flex">
    <label class="flex-1">{{ t(schema.translationKey) }} <span v-if="schema.required" class="text-lg leading-none text-red-500">*</span></label>
    <HotkeyInput v-if="'value' in schema.config" v-model="schema.config.value" class="w-48" :required="schema.required" />
    <!-- Two parts: the key to hold, then the key to press. -->
    <div v-else class="flex w-48 gap-1" :class="schema.config.modKey.value ? 'text-gray-100' : 'text-red-400'">
      <button v-for="held of HOLDABLE" :key="held" @click="schema.config.modKey.value = held"
        class="px-1 rounded bg-gray-900 border leading-none"
        :class="schema.config.modKey.value === held ? 'border-current' : 'border-transparent'">{{ held }}</button>
      <span class="flex-1 text-center">+</span>
      <HotkeyInput v-model="schema.config.nonModKey.value" class="w-20" no-mod-keys :required="schema.required" />
    </div>
  </div>
</template>

<script lang="ts">
interface Setting { value: string | null }

export interface HotkeySchema {
  readonly translationKey: string
  readonly config: Setting | { readonly modKey: Setting, readonly nonModKey: Setting }
  readonly required?: boolean
}
</script>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import HotkeyInput from './HotkeyInput.vue'

const HOLDABLE = ['Ctrl', 'Alt']

defineProps<{ schema: HotkeySchema }>()
const { t } = useI18n()
</script>
