<template>
  <div class="layout-column">
    <div class="p-2 shadow">
      <UiCheckbox v-model="logKeys">{{ t('settings.debug_hotkeys') }}</UiCheckbox>
    </div>
    <pre class="flex-1 p-2 overflow-y-scroll">{{ logs }}</pre>
  </div>
</template>

<script lang="ts">
export default { name: 'settings.debug' }
</script>

<script setup lang="ts">
import { useI18n } from '@/web/i18n'
import { Host } from '@/web/background/IPC'
import UiCheckbox from '@/web/ui/UiCheckbox.vue'
import { configModelValue, configProp } from './utils'

const props = defineProps(configProp())
const { t } = useI18n()
const { logs } = Host
const logKeys = configModelValue(() => props.config, 'logKeys')
</script>
