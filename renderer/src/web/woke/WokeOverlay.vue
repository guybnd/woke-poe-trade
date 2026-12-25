<template>
  <HiddenNote />
  <!-- The native app draws the icons, their cards and the pins itself. -->
  <NativeDock v-if="nativeDock" />
  <template v-if="pageDock">
    <Dock />
    <PinLayer />
  </template>
  <ToolkitHealth />
  <WhatsNew v-if="newsUnseen || newsAsked != null" />
  <TreeOverlay v-if="!windowIsNative(POB_BUILDS_TYPE)" />
  <AtlasOverlay v-if="!windowIsNative(ATLAS_TYPE)" />
  <OverlayLayer />
  <GameTooltip />
  <!-- Tooltips dragged off their row while pinned (tooltip.ts parkTip). -->
  <GameTooltip v-for="p in parkedTips" :key="p.id" :parked="p" />
  <HelpCard />
  <AppNotices v-if="!drawnNatively('notices')" />
  <ReportDialog v-if="reportDialogOpen" />
  <NewFilePopup v-if="newFilePopup" />
  <!-- 3.30 Wickerman module (remove with the league). -->
  <WickermanDock v-if="wickermanOn" />
</template>

<script setup lang="ts">
import HiddenNote from './switchboard/HiddenNote.vue'
import Dock from './dock/Dock.vue'
import { nativeDock, newsAsked, pageDock } from './dock/native'
import PinLayer from './pins/PinLayer.vue'
import ToolkitHealth from './dock/ToolkitHealth.vue'
import OverlayLayer from './ui/OverlayLayer.vue'
import TreeOverlay from './pob-builds/TreeOverlay.vue'
import { POB_BUILDS_TYPE } from './pob-builds/widget'
import AtlasOverlay from './atlas/AtlasOverlay.vue'
import { ATLAS_TYPE } from './atlas/widget'
import GameTooltip from './ui/tooltip/GameTooltip.vue'
import { parkedTips } from './ui/tooltip/tooltip'
import HelpCard from './ui/HelpCard.vue'
import AppNotices from './app/AppNotices.vue'
import { drawnNatively, inNativeApp, tellBox, windowIsNative } from './shared/native'
import { reportDialogOpen } from './app/report'
import { MainProcess } from '@/web/background/IPC'
import { AppConfig, pushHostConfig, saveConfigQuietly } from '@/web/Config'
import { computed, defineAsyncComponent, onUnmounted, watch } from 'vue'
import { isModuleOn, isWidgetTypeOn } from './modules'
import type { WokeModulesConfig } from './modules'
import { toast } from './ui'
import { LOOT_FILTER_SAMPLE_TARGET } from './loot-filter/widget'
import { newFilePopup } from './loot-filter/new-file'
import { hasLastCheck, reopensOnMiss } from '@/web/price-check/pin'
import { newsIsOff, unseenNews } from './tab-bar/news'
import { dayOf, refreshWorth, worthLine } from './tab-bar/worth-knowing'
import { hintPlaceOk, overlayOpen } from './shared/hints'
import { watchLostLines } from './shared/lost-lines'
import { zone } from './shared/zone'
import { isPoe2Data } from '@/assets/data'
import { personalSignedIn } from './personal'

// What's new in the dock, loaded only after an update brings some, or with a
// Worth knowing line (tab-bar/worth-knowing.ts) due.
const WhatsNew = defineAsyncComponent(() => import('./dock/WhatsNew.vue'))
function worthCtx (woke: WokeModulesConfig) {
  return {
    unseenNews: new Set(unseenNews(woke, MainProcess.version.value).map(n => n.id)),
    // The sample checks are PoE 1 items.
    byName: !isPoe2Data(),
    reader: personalSignedIn.value,
    toolOn: (t: string) => isWidgetTypeOn(AppConfig(), t)
  }
}
const worthDue = computed(() => {
  const woke = AppConfig().woke
  return woke?.setupDone === true && !newsIsOff(woke) && hintPlaceOk() && worthLine(woke.hints, worthCtx(woke)) != null
})
const newsUnseen = computed(() => unseenNews(AppConfig().woke, MainProcess.version.value).length > 0 || worthDue.value)
// The line of the day is picked at start, as the overlay opens, and on
// reaching town or a hideout (for players who only use hotkeys and the dock).
watch([overlayOpen, () => zone.kind], ([open, kind]) => {
  const woke = AppConfig().woke
  if (!(open || kind == null || kind === 'town' || kind === 'hideout') || !woke?.setupDone || newsIsOff(woke)) return
  woke.hints ??= {}
  if (refreshWorth(woke.hints, dayOf(new Date()), worthCtx(woke))) saveConfigQuietly()
}, { immediate: true })

// Up without a tool: from search, or left behind by the tool it came from.
if (inNativeApp()) {
  watch(reportDialogOpen, (on) => { tellBox('report', on) })
  watch(() => parkedTips.value.length > 0, (on) => { tellBox('tips', on) })
}

// Loaded when first opened: kept out of the startup JS (perf budget).
const ReportDialog = defineAsyncComponent(() => import('./app/ReportDialog.vue'))
const NewFilePopup = defineAsyncComponent(() => import('./loot-filter/NewFilePopup.vue'))
const NativeDock = defineAsyncComponent(() => import('./dock/NativeDock.vue'))
const WickermanDock = defineAsyncComponent(() => import('./wickerman/WickermanDock.vue'))
const wickermanOn = computed(() => isModuleOn(AppConfig(), 'wickerman'))

// A hotkey that copies an item found nothing to copy. The loot filter's sample
// key has its own message.
const itemFailed = MainProcess.onEvent('MAIN->CLIENT::item-text-failed', ({ target }) => {
  // The price check key brings the last check back instead (price-check/pin.ts).
  if (reopensOnMiss(target, hasLastCheck.value)) return
  if (target !== LOOT_FILTER_SAMPLE_TARGET) toast('No item under the mouse. Hover over an item and try again.')
})
onUnmounted(() => { itemFailed.abort() })
onUnmounted(watchLostLines())

// The tray's way back when the overlay key doesn't work.
const trayReset = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'reset-overlay-key' || !MainProcess.isElectron) return
  AppConfig().overlayKey = (data as { key: string }).key
  pushHostConfig()
  saveConfigQuietly()
})
onUnmounted(() => { trayReset.abort() })
</script>
