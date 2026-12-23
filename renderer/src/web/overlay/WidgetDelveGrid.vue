<template>
  <!-- The squares of the game's mine map, to count steps on. -->
  <Widget :config="placed" move-handles="none" readonly :removable="false">
    <div :class="$style.view" :style="{ width: `${view.width}px`, height: `${view.height}px` }">
      <div :class="$style.grid" :style="{
        top: `${(view.height - view.cell * ROWS) / 2}px`,
        left: `${(view.width - view.cell * COLUMNS) / 2}px`,
        gridTemplate: `repeat(${ROWS}, ${view.cell}px) / repeat(${COLUMNS}, ${view.cell}px)`
      }">
        <div v-for="n in ROWS * COLUMNS" :key="n" class="border border-gray-600" />
      </div>
    </div>
  </Widget>
</template>

<script lang="ts">
import type { DelveGridWidget, WidgetSpec } from './interfaces'

export default {
  widget: {
    type: 'delve-grid',
    instances: 'single',
    initInstance: (): DelveGridWidget => ({
      wmId: 0,
      wmType: 'delve-grid',
      wmTitle: '',
      wmWants: 'hide',
      wmZorder: null,
      wmFlags: ['hide-on-focus', 'menu::skip'],
      toggleKey: null
    })
  } satisfies WidgetSpec
}
</script>

<script setup lang="ts">
import { computed, inject } from 'vue'
import { Host } from '@/web/background/IPC'
import type { Widget as WidgetConfig, WidgetManager } from './interfaces'
import Widget from './Widget.vue'

const ROWS = 9
const COLUMNS = 11
// The map as the game draws it on a 1080 px high screen. It grows with the height.
const AT_1080 = { top: 67, width: 1030, height: 808, cell: 97 }

const props = defineProps<{ config: WidgetConfig }>()
const wm = inject<WidgetManager>('wm')!

const view = computed(() => {
  const screen = wm.size.value.height
  const scaled = (px: number) => Math.round(screen * px / 1080)
  const height = scaled(AT_1080.height)
  return {
    top: scaled(AT_1080.top) / screen * 100,
    width: Math.round(height * AT_1080.width / AT_1080.height),
    height,
    cell: scaled(AT_1080.cell)
  }
})
const placed = computed(() => ({ ...props.config, anchor: { pos: 'tc', x: 50, y: view.value.top } }))

Host.onEvent('MAIN->CLIENT::widget-action', ({ target }) => {
  if (target !== 'delve-grid' || !Host.isElectron) return
  const { wmId, wmWants } = props.config
  if (wmWants === 'show') wm.hide(wmId)
  else wm.show(wmId)
})
</script>

<style module>
.view {
  position: relative;
  overflow: hidden;
  background: rgba(255, 255, 255, 0.1);
}
/* In the middle; the outer squares run past the map's edge. */
.grid {
  position: absolute;
  display: grid;
}
</style>
