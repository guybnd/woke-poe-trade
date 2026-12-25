<template>
  <div id="overlay-window" class="overflow-hidden relative w-full h-full"
    :style="{ '--game-panel': `${wm.poePanelWidth.value.toFixed(4)}px` }">
    <!-- The click layer keeps a 1/255 tint while there's a backdrop: without the GPU, Windows sends
         clicks on fully clear pixels to the game, and the vignette's middle (or its first faded-in
         frames) is clear. With the backdrop off it stays clear, so clicks go to the game. -->
    <div class="absolute inset-0" :style="{ background: backdropWanted ? CLICK_FLOOR : undefined }" @click="clickOutside"></div>
    <!-- Its own layer, so clicks on the dark area land on the one above. -->
    <div class="w-backdrop" :data-on="backdropOn ? '' : undefined" :style="{ background: backdropLook }"></div>
    <!-- A window fades shut in --w-dur-out instead of popping. Opening keeps each panel's own
         rise (.w-enter), which replays when it shows again. -->
    <Transition v-for="widget of drawn" :key="windowKey(widget.wmId)" name="w-close">
      <!-- Nothing of one the native app draws. -->
      <component :is="windowIsNative(widget.wmType) ? 'i' : registry.getWidgetComponent(widget.wmType)"
        v-show="isVisible(widget.wmId)"
        :id="`widget-${widget.wmId}`"
        :data-wm-type="widget.wmType"
        :config="windowIsNative(widget.wmType) ? undefined : widget" />
    </Transition>
    <pre v-if="!active && AppConfig().logKeys"
      class="widget-default-style absolute inset-x-0 mx-auto mt-6 p-4 overflow-hidden"
      style="max-width: 38rem; z-index: 999;">{{ lastLines(Host.logs.value, LOG_LINES) }}</pre>
    <loading-animation />
    <woke-overlay />
    <div v-if="!active && remindOfSettings"
      class="widget-default-style absolute inset-x-0 mx-auto mt-6 p-6 bg-blue-600 text-center text-base"
      style="min-width: 30rem; width: fit-content; z-index: 998;">
      <I18nT keypath="reopen_settings">
        <span class="px-1 rounded bg-blue-800">{{ AppConfig().overlayKey }}</span>
      </I18nT>
    </div>
  </div>
</template>

<script setup lang="ts">
// The overlay's page: every window, the shade behind them, and what the main
// process tells it of the game.
import { computed, nextTick, onMounted, provide, shallowRef, watch } from 'vue'
import { I18nT, useI18n } from '@/web/i18n'
import { Host } from '@/web/background/IPC'
// Before Prices, Leagues and Config: they and the windows import each other, and
// a window that uses one of them while it loads needs that one to be ready.
import { registry } from './widget-registry.js'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { AppConfig, configReplaced, pushHostConfig, saveConfig, type Config } from '@/web/Config'
import { WokeOverlay } from '@/web/woke'
import { isModuleOn, isWidgetTypeOn } from '@/web/woke/modules'
import { addEssenceScanWidget } from '@/web/woke/essence-scan/widget'
import { addRuneshapeScanWidget } from '@/web/woke/runeshape/widget'
import { bindHintsConfig, setOverlayOpen } from '@/web/woke/shared/hints'
import { installCtrlHeld } from '@/web/woke/ui/ctrl-held'
import { installMouseBack } from '@/web/woke/ui/mouse-back-close'
import { inNativeApp, tellFilePick, tellOpened, windowIsNative } from '@/web/woke/shared/native'
import { followWindows, windowKey } from '@/web/woke/shared/empty-window'
import { CLICK_FLOOR } from '@/web/woke/ui/see-through'
import { useBackdrop } from './backdrop'
import type { WidgetManager } from './interfaces'
import LoadingAnimation from './LoadingAnimation.vue'
import type { PriceCheckWidget } from './widgets'
import { createWindowManager } from './window-manager'

const LOG_LINES = 11

useI18n()
usePoeninja()
useLeagues().load()

const { wm, front, isVisible, setActive, setUiHidden } = createWindowManager()
const { active } = wm
provide<WidgetManager>('wm', wm)

// A switched-off module's windows stay in the settings but aren't drawn.
const drawn = computed(() => wm.widgets.value.filter(w => isWidgetTypeOn(AppConfig(), w.wmType)))
const { wanted: backdropWanted, on: backdropOn, look: backdropLook } = useBackdrop(active)

// ---- What main tells and is told ----

const focusGame = () => { Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined }) }
const tellUsed = () => {
  Host.sendEvent({ name: 'CLIENT->MAIN::used-recently', payload: { isOverlay: Host.isElectron } })
}

Host.onEvent('MAIN->OVERLAY::focus-change', ({ overlay }) => { setActive(overlay) })
Host.onEvent('MAIN->OVERLAY::visibility', ({ isVisible }) => { setUiHidden(!isVisible) })
window.addEventListener('focus', tellUsed)
window.addEventListener('blur', () => { nextTick(() => { saveConfig() }) })
onMounted(() => {
  nextTick(() => {
    tellUsed()
    pushHostConfig()
  })
})

function openedOutside (wmId: number) {
  // Not open yet, as when the page opens one: show() shuts an open Settings.
  wm.hide(wmId)
  wm.show(wmId)
}
// Only when the settings were swapped under it. The echo of our own save would
// close a Settings window opened just after that save went out.
// The native app's dock opens windows through the settings, so there it stays;
// what else opening does (in front, Settings makes way) is done here.
const openIds = () => wm.widgets.value.filter(w => w.wmWants === 'show').map(w => w.wmId)
let wereOpen: number[] = []
if (inNativeApp()) {
  followWindows(() => wm.widgets.value, isVisible)
  watch(openIds, (ids) => {
    for (const w of wm.widgets.value) if (ids.includes(w.wmId) && !wereOpen.includes(w.wmId)) tellOpened(w.wmId, w.wmType)
    wereOpen = ids
  }, { immediate: true })
}
configReplaced.add(() => {
  if (inNativeApp()) {
    const before = wereOpen
    // The app's own windows were opened there already.
    for (const w of wm.widgets.value) if (w.wmWants === 'show' && !before.includes(w.wmId) && !windowIsNative(w.wmType)) openedOutside(w.wmId)
  } else if (front.value.wmType === 'settings') wm.hide(front.value.wmId)
  // Setup for the other game doesn't send this one's hotkeys itself.
  pushHostConfig()
})

// ---- Settings left open, or a file picker, with the game in front ----

const remindOfSettings = shallowRef(false)
watch(front, (now, before) => {
  remindOfSettings.value = now.wmType === 'settings'
  // Settings saves by itself when it closes.
  if (before?.wmZorder === 'exclusive' && before.wmType !== 'settings') saveConfig()
})
document.addEventListener('click', ({ target }) => {
  if (target instanceof HTMLInputElement && target.type === 'file') {
    remindOfSettings.value = true
    tellFilePick()
  }
})

// Tips live in the settings, and one shows each time the overlay opens.
bindHintsConfig(() => AppConfig().woke)
setOverlayOpen(active.value)
watch(active, (isOpen) => {
  setOverlayOpen(isOpen)
  if (isOpen) remindOfSettings.value = false
})

// ---- Scans ----

// Switched on from anywhere, a scan gets its panel, so its hotkey exists: it
// only starts from that key or the panel.
function addPanelWhenOn (module: string, addWidget: (config: Config, priceCheckKey: string | null) => boolean) {
  watch(() => isModuleOn(AppConfig(), module), (on, was) => {
    if (!on || was !== false) return
    const priceCheck = AppConfig<PriceCheckWidget>('price-check')
    if (!addWidget(AppConfig(), priceCheck ? `${priceCheck.hotkeyHold} + ${priceCheck.hotkey}` : null)) return
    pushHostConfig()
    saveConfig()
  })
}
addPanelWhenOn('essence-scan', addEssenceScanWidget)
addPanelWhenOn('runeshape-scan', addRuneshapeScanWidget)

// ---- Leaving ----

function clickOutside () {
  if (Host.isElectron) {
    if (AppConfig().overlayBackgroundClose) focusGame()
  } else if (front.value.wmZorder === 'exclusive') {
    wm.hide(front.value.wmId)
  }
}

const widgetUnder = (target: EventTarget | null) => {
  const id = (target as Element | null)?.closest?.('[id^="widget-"]')?.id
  return id ? wm.widgets.value.find(w => `widget-${w.wmId}` === id) : undefined
}
installCtrlHeld()
// The mouse's Back button closes the panel under it, else goes back to the game.
installMouseBack({
  ignore: (target) => {
    const widget = widgetUnder(target)
    return widget !== undefined && !isVisible(widget.wmId)
  },
  widgetAt: (target) => {
    const widget = widgetUnder(target)
    return widget && isVisible(widget.wmId) ? widget : null
  },
  close: (wmId) => { wm.hide(wmId as number) },
  toGame: focusGame
})

function lastLines (text: string, count: number): string {
  // The log ends in a line break, which doesn't start a line of its own.
  let start = text.length - 1
  for (let i = 0; i < count && start !== -1; i++) start = text.lastIndexOf('\n', start - 1)
  return text.slice(start + 1)
}
</script>
