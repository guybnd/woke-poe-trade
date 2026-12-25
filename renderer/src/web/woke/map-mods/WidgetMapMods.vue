<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false" build-idle>
    <!-- PoE 2: waystones and tablets (map-mods/poe2), its own chunk. -->
    <Poe2MapMods v-if="poe2" :config="config" />
    <MapRegexBuilder v-else :config="config" />
  </Widget>
</template>

<script lang="ts">
import { widgetMapModsSpec } from '../widget-specs'
import type { MapModsWidget } from './widget'

export default { widget: widgetMapModsSpec }
</script>

<script setup lang="ts">
import { defineAsyncComponent, inject } from 'vue'
import { isPoe2Data } from '@/assets/data'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import MapRegexBuilder from './MapRegexBuilder.vue'
import { initMapModsWidget, normalizeMapModsWidget } from './widget'
import { keepFilled } from '../shared/fill-defaults'

const props = defineProps<{
  config: MapModsWidget
}>()

const wm = inject<WidgetManager>('wm')!
const poe2 = isPoe2Data()
const Poe2MapMods = defineAsyncComponent(() => import('./poe2/Poe2MapMods.vue'))

if (props.config.wmFlags[0] === 'uninitialized') {
  const keyOnly = props.config.hotkey !== undefined
  initMapModsWidget(props.config)
  if (!keyOnly) wm.show(props.config.wmId)
}
keepFilled(() => { normalizeMapModsWidget(props.config) })
</script>
