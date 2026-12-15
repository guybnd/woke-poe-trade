<template>
  <!-- The frame is always placed; the window and its mod data load the first
       time it opens. -->
  <Widget :config="config" move-handles="corners" :inline-edit="false" readonly :removable="false" @moved="config.moved = true">
    <CraftWindow v-if="opened" :config="config" :press="press" @close="close" />
    <span v-else class="sr-only">Craft</span>
  </Widget>
</template>

<script lang="ts">
import { widgetCraftSpec } from '../widget-specs'

export default { widget: widgetCraftSpec }
</script>

<script setup lang="ts">
import { defineAsyncComponent, inject, onUnmounted, shallowRef, watch } from 'vue'
import Widget from '@/web/overlay/Widget.vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { Host, MainProcess } from '@/web/background/IPC'
import { CRAFT_TARGET, initCraftWidget } from './widget'
import type { CraftWidget } from './widget'
import { earlyCraft, EARLY_CRAFT_MS, type CraftPress } from './early'

const CraftWindow = defineAsyncComponent(() => import('./CraftWindow.vue'))

const props = defineProps<{
  config: CraftWidget
}>()

// One made from the tool list starts bare, and a config can lack fields added
// later: fill in whatever is missing, keeping what's there.
{
  const c = props.config as unknown as Record<string, unknown>
  const defaults = initCraftWidget(props.config.wmId) as unknown as Record<string, unknown>
  const fresh = !Array.isArray(c.wmFlags) || (c.wmFlags as string[]).includes('uninitialized')
  for (const [k, v] of Object.entries(defaults)) {
    if (k === 'wmId' || k === 'wmType' || k === 'wmWants' || k === 'wmZorder') continue
    if (c[k] === undefined || (fresh && (k === 'wmFlags' || k === 'wmTitle'))) c[k] = v
  }
}

const wm = inject<WidgetManager>('wm')!

const opened = shallowRef(false)
watch(() => props.config.wmWants, (w) => { if (w === 'show') opened.value = true }, { immediate: true })

// Pinned: stays open when the game takes the focus back.
watch(() => props.config.pinned, (pinned) => {
  const flags = props.config.wmFlags.filter(f => f !== 'hide-on-blur')
  props.config.wmFlags = pinned ? flags : [...flags, 'hide-on-blur']
}, { immediate: true })

const press = shallowRef<CraftPress | null>(null)

// Next to the stash or inventory, on the side away from the hovered item, as
// the map check and APT's item info place themselves.
function place (position: { x: number, y: number }) {
  const width = wm.size.value.width
  const panel = wm.poePanelWidth.value
  const side = position.x > (window.screenX + width / 2) ? 'inventory' : 'stash'
  props.config.anchor = {
    pos: side === 'stash' ? 'cl' : 'cr',
    y: 50,
    x: side === 'stash' ? (panel / width) * 100 : ((width - panel) / width) * 100
  }
}

function open (e: CraftPress) {
  if (!props.config.moved) place(e.position)
  press.value = { ...e, at: Date.now() }
  opened.value = true
  wm.show(props.config.wmId)
}

const handler = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target === CRAFT_TARGET) open({ clipboard: e.clipboard, position: e.position })
})
// The key pressed before this code had loaded (just after start).
earlyCraft.mounted = true
{
  const { press: early, at } = earlyCraft
  earlyCraft.press = null
  if (early && Date.now() - at < EARLY_CRAFT_MS) open(early)
}
onUnmounted(() => {
  handler.abort()
  earlyCraft.mounted = false
})

function close () {
  if (Host.isElectron && !props.config.pinned) Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
  wm.hide(props.config.wmId)
}
</script>
