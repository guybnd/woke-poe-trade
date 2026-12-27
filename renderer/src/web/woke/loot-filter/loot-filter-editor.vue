<template>
  <div class="max-w-xl p-2 flex flex-col gap-3">
    <div class="grid gap-2 items-center" style="grid-template-columns: auto 1fr;">
      <span class="flex items-center gap-2">Hotkey: show the rule for the hovered item <w-info text="Works in your inventory, stash and on ground labels.
- Keep [[Alt]] in the hotkey to reach hidden items: they only have a label while Alt is held." /></span>
      <w-hotkey-cell v-model="sampleHotkey" />
      <span>Hotkey: open the editor</span>
      <w-hotkey-cell v-model="editorHotkey" />
      <span>Filter folder</span>
      <input v-model="folder" class="rounded w-input px-1 block w-full font-sans" placeholder="Documents\My Games\Path of Exile">
      <span>Area level when unknown</span>
      <input v-model.number="fallbackAreaLevel" type="number" min="1" max="86" class="rounded w-input px-1 block w-24 font-sans">
    </div>

    <div class="flex flex-col gap-1">
      <span>Where saves go</span>
      <span class="w-dim text-sm">{{ savesTo }}. Pick it in game once.</span>
    </div>

    <WToggle v-model="reloadViaChat">After saving, type <code>/itemfilter &lt;name&gt;</code> in chat so the game reloads the filter</WToggle>
    <div class="flex items-center gap-2 ml-6">
      <WToggle v-model="reloadWhenSafe" :disabled="!reloadViaChat">Quick fixes reload at once only in town or hideout</WToggle>
      <w-info text="Elsewhere they wait for &quot;Reload now&quot;. Automatic saves always wait: GGG's rules need a key press or click for every command." />
    </div>

    <div class="flex items-center gap-2 w-dim text-sm">
      How your edits are kept
      <w-info text="Your edits are a list of changes, put back on our filter each time it opens.
- Looks, steps, hidden items and your own rules all count.
- After an app update, a change that no longer fits shows under **History**, to give it a new home.
- If the chat command misses a change, press refresh by the filter in the game's Options › Game." />
    </div>
  </div>
</template>

<script lang="ts">
import { computed, defineComponent } from 'vue'
import WHotkeyCell from '../ui/WHotkeyCell.vue'
import WInfo from '../ui/WInfo.vue'
import WToggle from '../ui/WToggle.vue'
import { configProp, configModelValue } from '@/web/settings/utils'
import { activeGame } from '../game'
import { inNativeApp } from '../shared/native'
import { outputName } from './widget'
import type { LootFilterWidget } from './widget'

export default defineComponent({
  name: 'Loot filter',
  components: { WHotkeyCell, WInfo, WToggle },
  props: configProp<LootFilterWidget>(),
  setup (props) {
    return {
      sampleHotkey: configModelValue(() => props.configWidget, 'sampleHotkey'),
      editorHotkey: configModelValue(() => props.configWidget, 'editorHotkey'),
      folder: configModelValue(() => props.configWidget, 'folder'),
      // A cleared box gives '' (read as area level 0); keep the last valid level.
      fallbackAreaLevel: computed({
        get: () => props.configWidget.fallbackAreaLevel,
        set: (v: number | string) => {
          const n = Number(v)
          if (v !== '' && Number.isFinite(n) && n >= 1 && n <= 86) props.configWidget.fallbackAreaLevel = Math.round(n)
        }
      }),
      // The native app keeps the filter itself, and says here where it saves.
      savesTo: computed(() => (inNativeApp() && props.configWidget.native?.[activeGame.value]?.file) || outputName(props.configWidget)),
      reloadViaChat: configModelValue(() => props.configWidget, 'reloadViaChat'),
      reloadWhenSafe: configModelValue(() => props.configWidget, 'reloadWhenSafe')
    }
  }
})
</script>
