<template>
  <div class="flex flex-col gap-4 max-w-md p-2"><HotkeysGeneric :hotkeys="hotkeys" /></div>
</template>

<script lang="ts">
export default { name: 'stopwatch.name' }
</script>

<script setup lang="ts">
import { computed } from 'vue'
import type { StopwatchWidget } from '@/web/overlay/interfaces'
import HotkeysGeneric from '../settings/HotkeysGeneric.vue'
import { _configModelValue, configProp } from '../settings/utils'

const props = defineProps(configProp<StopwatchWidget>())
const hotkeys = computed(() => [
  { translationKey: 'stopwatch.toggle_key', config: _configModelValue(props.configWidget, 'toggleKey') },
  { translationKey: 'stopwatch.reset_key', config: _configModelValue(props.configWidget, 'resetKey') }
])
</script>
