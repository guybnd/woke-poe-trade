<template>
  <Widget :config="config" move-handles="corners" readonly :removable="false" :hideable="false">
    <TabBar :config="config" @paste="priceCheckPasted" />
  </Widget>
</template>

<script lang="ts">
import type { WidgetMenu, WidgetSpec } from './interfaces'

export default {
  widget: {
    type: 'menu',
    instances: 'single',
    initInstance: (): WidgetMenu => ({
      wmId: 0,
      wmType: 'menu',
      wmTitle: '',
      wmWants: 'show',
      wmZorder: 1,
      wmFlags: ['invisible-on-blur', 'menu::skip'],
      anchor: { pos: 'tl', x: 5, y: 5 },
      alwaysShow: false
    })
  } satisfies WidgetSpec
}
</script>

<script setup lang="ts">
import { Host } from '@/web/background/IPC'
import TabBar from '@/web/woke/tab-bar/TabBar.vue'
import Widget from './Widget.vue'

defineProps<{ config: WidgetMenu }>()

// An item pasted on the bar, as if it was copied in the game with the pointer there.
function priceCheckPasted (text: string, from: DOMRect) {
  Host.selfDispatch({
    name: 'MAIN->CLIENT::item-text',
    payload: {
      target: 'price-check',
      clipboard: text,
      position: {
        x: window.screenX + from.x + from.width / 2,
        y: window.screenY + from.y + from.height / 2
      },
      focusOverlay: true,
      // Whoever pastes wants listings, as with a menu's Price check.
      live: true
    }
  })
}
</script>
