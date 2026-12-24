<template>
  <!-- The window's layout, pages and saving are in woke/settings/SettingsShell.vue. -->
  <div class="absolute inset-0"><WokeSettings :widget="config" /></div>
</template>

<script lang="ts">
import type { Widget, WidgetSpec } from '@/web/overlay/interfaces'

export default {
  widget: {
    type: 'settings',
    instances: 'single',
    initInstance: (): Widget => ({
      wmId: 0,
      wmType: 'settings',
      wmTitle: '{icon=fa-cog}',
      wmWants: 'hide',
      wmZorder: 'exclusive',
      wmFlags: ['invisible-on-blur', 'ignore-ui-visibility']
    })
  } satisfies WidgetSpec
}
</script>

<script setup lang="ts">
import { nextTick } from 'vue'
import { WokeSettings } from '@/web/woke'
import { inNativeApp } from '@/web/woke/shared/native'

const props = defineProps<{ config: Widget }>()
// Settings that were open when the app closed don't open with it. The native
// app starts with every window shut: open here means just clicked.
if (!inNativeApp()) nextTick(() => { props.config.wmWants = 'hide' })
</script>
