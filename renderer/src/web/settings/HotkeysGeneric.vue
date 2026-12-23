<template>
  <template v-for="entry of hotkeys" :key="entry.translationKey">
    <SettingsHotkey v-if="!('items' in entry)" :schema="entry" />
    <div v-else class="flex flex-col gap-1">
      <div>{{ t(entry.translationKey) }}</div>
      <div class="flex flex-col gap-2 pl-4 text-gray-500">
        <SettingsHotkey v-for="item of entry.items" :key="item.translationKey" :schema="item" />
      </div>
    </div>
  </template>
</template>

<script lang="ts">
import type { HotkeySchema as OneHotkey } from './SettingsHotkey.vue'

/** A hotkey, or several under a name. */
export type HotkeySchema = OneHotkey | { readonly translationKey: string, readonly items: OneHotkey[] }
</script>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import SettingsHotkey from './SettingsHotkey.vue'

defineProps<{ hotkeys: readonly HotkeySchema[] }>()
const { t } = useI18n()
</script>
