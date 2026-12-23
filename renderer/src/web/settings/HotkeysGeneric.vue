<template>
  <div v-for="{ translationKey, config } of hotkeys" :key="translationKey" class="flex">
    <label class="flex-1">{{ t(translationKey) }}</label>
    <HotkeyInput v-model="config.value" class="w-48" />
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import HotkeyInput from './HotkeyInput.vue'

defineProps<{
  hotkeys: ReadonlyArray<{ readonly translationKey: string, readonly config: { value: string | null } }>
}>()
const { t } = useI18n()
</script>
