<template>
  <!-- The frame is always placed; nothing inside runs (no card data, no
       prices) until the first time it's opened. -->
  <Widget :config="config" move-handles="corners" :inline-edit="false" readonly :removable="false">
    <ScryingWindow v-if="opened" :config="config" />
    <span v-else class="sr-only">Scrying</span>
  </Widget>
</template>

<script lang="ts">
import { widgetScryingSpec } from '../widget-specs'

export default { widget: widgetScryingSpec }
</script>

<script setup lang="ts">
import { defineAsyncComponent, inject, shallowRef, watch } from 'vue'
import Widget from '@/web/overlay/Widget.vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { onSavedOpen } from '../shared/saved-open'
import { fillDefaults, keepFilled } from '../shared/fill-defaults'
import { SCRYING_TYPE, initScryingWidget } from './widget'
import type { ScryingWidget } from './widget'

const ScryingWindow = defineAsyncComponent(() => import('./ScryingWindow.vue'))

const props = defineProps<{
  config: ScryingWidget
}>()

keepFilled(() => { fillDefaults(props.config, initScryingWidget) })

const wm = inject<WidgetManager>('wm')!

// A map picked in the search palette: show it.
onSavedOpen(SCRYING_TYPE, (map) => {
  props.config.selected = map
  wm.show(props.config.wmId)
})

const opened = shallowRef(false)
watch(() => props.config.wmWants, (w) => { if (w === 'show') opened.value = true }, { immediate: true })
</script>
