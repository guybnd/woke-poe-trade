<template>
  <div :class="$style.page">
    <size-settings :config="config" />
    <appearance-settings />

    <w-setting-section title="App icon" hint="Shown in the tray and on the overlay. The exe keeps the Eternal Orb.">
      <div :class="$style.icons" data-no-item-tip="app icon choices, each named after the item it pictures">
        <label v-for="i in APP_ICONS" :key="i.id" :class="[$style.icon, { [$style.iconPicked]: appIconId(config.appIcon) === i.id }]">
          <input type="radio" name="woke-app-icon" :value="i.id" :checked="appIconId(config.appIcon) === i.id" class="sr-only" @change="config.appIcon = i.id">
          <img :src="appIconUrl(i.id)" alt="" width="32" height="32">
          <span>{{ i.label }}</span>
        </label>
      </div>
    </w-setting-section>

    <w-setting-section title="Overlay">
      <w-setting-row label="Panel opacity" :reset="resets.opacity" hint="How much of the game shows through panels. Text stays solid.">
        <span class="w-num w-dim">{{ panelOpacity }}%</span>
        <input id="woke-panel-opacity" type="range" :min="MIN_PANEL_OPACITY" :max="MAX_PANEL_OPACITY" step="5" :class="$style.range"
          :value="panelOpacity" @input="panelOpacity = Number(($event.target as HTMLInputElement).value)">
      </w-setting-row>
      <w-setting-row v-if="panelOpacity < MAX_PANEL_OPACITY" label="Solid when the mouse is over a panel" :reset="resets.solid" hint="Works while the overlay is open or the mouse is on a dock icon.">
        <w-toggle v-model="panelSolidOnHover" />
      </w-setting-row>
      <w-setting-row label="Darken the game while the overlay is open" :reset="resets.backdrop">
        <span class="w-num w-dim">{{ backdropPct }}%</span>
        <input id="woke-backdrop" type="range" min="0" :max="MAX_BACKDROP" step="5" :class="$style.range"
          :value="backdropPct" @input="setBackdrop(Number(($event.target as HTMLInputElement).value))">
      </w-setting-row>
      <w-setting-row v-if="hasBackdrop" label="Click the dark area to go back to the game" :reset="resets.backdropClose">
        <w-toggle v-model="config.overlayBackgroundClose" />
      </w-setting-row>
      <w-setting-row label="Animations" :reset="resets.animations">
        <w-toggle :model-value="config.animations !== false" @update:model-value="config.animations = $event" />
      </w-setting-row>
      <w-setting-row label="Say when the overlay is ready" :reset="resets.attach">
        <w-toggle v-model="config.showAttachNotification" />
      </w-setting-row>
      <w-setting-row label="Put back what was on the clipboard" :reset="resets.clipboard">
        <w-toggle v-model="config.restoreClipboard" />
      </w-setting-row>
      <w-setting-row label="Game window title" show-hint hint="Only change this for a renamed game window." restart>
        <w-field v-model="config.windowTitle" />
      </w-setting-row>
    </w-setting-section>

    <dock-settings :config="config" />
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { Config } from '@/web/Config'
import { WField, WSettingRow, WSettingSection, WToggle } from '../ui'
import AppearanceSettings from '../ui/AppearanceSettings.vue'
import SizeSettings from '../ui/SizeSettings.vue'
import DockSettings from '../dock/DockSettings.vue'
import { APP_ICONS, appIconId, appIconUrl } from '../ui/app-icon'
import { MAX_PANEL_OPACITY, MIN_PANEL_OPACITY, panelOpacity, panelSolidOnHover } from '../ui/panel-opacity'
import { MAX_BACKDROP, backdropColour, backdropPercent } from '../ui/see-through'
import { defaultConfig } from '@/web/Config'
import { onOffText, resetTo } from '../ui/setting-reset'

const props = defineProps<{ config: Config }>()

const backdropPct = computed(() => backdropPercent(props.config.overlayBackground))
const hasBackdrop = computed(() => backdropPct.value > 0)
function setBackdrop (pct: number) { props.config.overlayBackground = backdropColour(pct) }

// Changed-from-default marks.
const DEF = defaultConfig()
const pct = (v: number) => `${v}%`
const resets = computed(() => ({
  opacity: resetTo(panelOpacity.value, MAX_PANEL_OPACITY, v => { panelOpacity.value = v }, pct),
  solid: resetTo(panelSolidOnHover.value, true, v => { panelSolidOnHover.value = v }, onOffText),
  backdrop: resetTo(backdropPct.value, backdropPercent(DEF.overlayBackground), () => { props.config.overlayBackground = DEF.overlayBackground }, pct),
  backdropClose: resetTo(props.config.overlayBackgroundClose, DEF.overlayBackgroundClose, v => { props.config.overlayBackgroundClose = v }, onOffText),
  animations: resetTo(props.config.animations !== false, true, v => { props.config.animations = v }, onOffText),
  attach: resetTo(props.config.showAttachNotification, DEF.showAttachNotification, v => { props.config.showAttachNotification = v }, onOffText),
  clipboard: resetTo(props.config.restoreClipboard, DEF.restoreClipboard, v => { props.config.restoreClipboard = v }, onOffText)
}))
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s5); }
.range { width: 12rem; accent-color: var(--w-accent); }
.icons { display: grid; grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr)); gap: var(--w-s2); padding: var(--w-s2) 0; }
.icon {
  display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s2); cursor: pointer; min-width: 0;
  border: 1px solid var(--w-line); border-radius: var(--w-r-md); background: var(--w-panel-2);
  font-size: var(--w-fs-md); line-height: 1.25;
}
.icon img { flex: none; }
.icon:hover { border-color: var(--w-line-strong); }
.icon:focus-within { outline: 1px solid var(--w-accent); }
.iconPicked { border-color: var(--w-accent); box-shadow: inset 0 0 0 1px var(--w-accent); }
</style>
