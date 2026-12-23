<template>
  <div class="flex flex-col gap-4 p-2 max-w-md">
    <HotkeysGeneric :hotkeys="hotkeys" />
    <div v-if="isModuleAllowed('map-mods')" class="flex items-center gap-3 text-sm">
      <span class="flex-1">Map, heist and chart mod ratings are in Map mods now.</span>
      <button type="button" class="w-accent" @click="emit('open', 'map-mods')">Open Map mods</button>
    </div>
  </div>
</template>

<script lang="ts">
export default {
  name: 'item.info'
}
</script>

<script setup lang="ts">
import { computed } from 'vue'
import { isModuleAllowed } from '@/web/woke/modules'
import HotkeysGeneric from '../settings/HotkeysGeneric.vue'
import { _configModelValue, configProp, findWidget } from '../settings/utils'
import type { ItemCheckWidget } from './widget.js'

const props = defineProps(configProp())
const emit = defineEmits<{ (e: 'open', page: string): void }>()

const hotkeys = computed(() => {
  const widget = findWidget<ItemCheckWidget>('item-check', props.config)!
  const key = (name: string, setting: 'wikiKey' | 'poedbKey' | 'craftOfExileKey' | 'stashSearchKey' | 'bookmarksKey') =>
    ({ translationKey: `item.${name}`, config: _configModelValue(widget, setting) })
  return [
    key('open_on_wiki', 'wikiKey'),
    key('open_on_poedb', 'poedbKey'),
    // Craft of Exile reads English items only.
    ...(props.config.language === 'en' ? [key('open_on_craftofexile', 'craftOfExileKey')] : []),
    key('find_in_stash', 'stashSearchKey'),
    key('open_bookmarks', 'bookmarksKey')
  ]
})
</script>
