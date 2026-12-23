<template>
  <div class="max-w-md p-2">
    <div class="flex flex-col gap-y-4 mb-4">
      <div v-for="(command, i) of config.commands" :key="i" class="flex flex-col gap-y-1">
        <input v-model.trim="command.text" class="block w-full px-1 rounded bg-gray-900 font-poe" />
        <div class="flex gap-x-2">
          <UiToggle v-model="command.send" class="ml-1">{{ t('settings.chat_cmd_send') }}</UiToggle>
          <button class="ml-auto text-gray-500" @click="config.commands.splice(i, 1)">{{ t('Remove') }}</button>
          <HotkeyInput v-model="command.hotkey" class="w-48" />
        </div>
      </div>
    </div>
    <button class="flex items-baseline px-2 py-1 rounded bg-gray-900 leading-none"
      @click="config.commands.push({ text: '', hotkey: null, send: true })"><i class="fas fa-plus mr-1"></i> {{ t('settings.chat_cmd_add') }}</button>
  </div>
</template>

<script lang="ts">
export default { name: 'settings.chat' }
</script>

<script setup lang="ts">
import { useI18n } from '@/web/i18n'
import UiToggle from '@/web/ui/UiToggle.vue'
import HotkeyInput from './HotkeyInput.vue'
import { configProp } from './utils'

defineProps(configProp())
const { t } = useI18n()
</script>
