<template>
  <Widget :config="config" move-handles="corners" :removable="false" :readonly="true" :inline-edit="false" @moved="config.moved = true">
    <div class="flex flex-col gap-1 items-stretch" data-w-window-sized>
      <Poe2CheckCard v-if="poe2 && poe2Result && mapMods" :result="poe2Result" :config="mapMods" />
      <!-- PoE 2 0.5: a Logbook or Saga has no mods; its card is the remnants you marked. -->
      <WPanel v-else-if="poe2 && poe2Expedition" title="Map check" icon="map" :hotkey="mapMods?.hotkey" width="26rem">
        <Poe2ExpeditionStrip :item="poe2Expedition" always />
      </WPanel>
      <MapVerdictCard v-else-if="result && mapMods" :result="result" :config="mapMods" can-edit @edit-rewards="openRewards" />
      <WPanel v-else title="Map check" icon="map" :hotkey="mapMods?.hotkey" width="22rem">
        <WEmpty :art="{ mechanic: 'map' }">{{ emptyText }}</WEmpty>
      </WPanel>
      <div class="flex gap-1 justify-between">
        <WButton size="sm" variant="ghost" icon="fas fa-arrow-left" @click="openRegex">Map mods</WButton>
        <WButton size="sm" variant="ghost" icon="fas fa-times" @click="close">Close</WButton>
      </div>
    </div>
  </Widget>
</template>

<script lang="ts">
import { widgetMapCheckSpec } from '../widget-specs'

export default { widget: widgetMapCheckSpec }
</script>

<script setup lang="ts">
import { computed, defineAsyncComponent, inject, onUnmounted, shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import type { Poe2CheckResult } from './poe2/check'
import { Host, MainProcess } from '@/web/background/IPC'
import { parseClipboard } from '@/parser'
import type { ParsedItem } from '@/parser'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WPanel, WEmpty, WButton } from '../ui'
import MapVerdictCard from './MapVerdictCard.vue'
import { MAP_MODS_TARGET, showRewards } from './widget'
import { checkMap, ensureMapModsConfig, findMapModsConfig, isMapLike } from './check'
import { EARLY_CHECK_MS, earlyMapCheck } from './map-check'
import type { EarlyMapCheck, MapCheckWidget } from './map-check'

const props = defineProps<{
  config: MapCheckWidget
}>()

const wm = inject<WidgetManager>('wm')!

const item = shallowRef<ParsedItem | null>(null)
const mapMods = computed(() => findMapModsConfig())
const result = computed(() => item.value && mapMods.value ? checkMap(item.value, mapMods.value) : null)

// PoE 2: waystones and tablets, read by map-mods/poe2 (its own chunk).
const poe2 = isPoe2Data()
const Poe2CheckCard = defineAsyncComponent(() => import('./poe2/Poe2CheckCard.vue'))
const Poe2ExpeditionStrip = defineAsyncComponent(() => import('./poe2/Poe2ExpeditionStrip.vue'))
const poe2Text = shallowRef<string | null>(null)
// A Logbook or Saga (by name, the same in every copy).
const POE2_EXPEDITION = /^(?:Expedition Logbook|(?:Medved|Vorana|Uhtred|Olroth|Aldur)'s Saga)$/
const poe2Expedition = shallowRef<ParsedItem | null>(null)
const poe2Mod = shallowRef<typeof import('./poe2/check') & typeof import('./poe2/state') | null>(null)
const poe2Result = computed<Poe2CheckResult | null>(() => {
  const mod = poe2Mod.value
  const data = mod?.waystoneData.value
  if (!mod || !data || !poe2Text.value || !mapMods.value) return null
  return mod.checkPoe2Item(poe2Text.value, data, mod.poe2State(mapMods.value))
})
async function loadPoe2 () {
  if (!poe2Mod.value) {
    const [check, state] = await Promise.all([import('./poe2/check'), import('./poe2/state')])
    poe2Mod.value = { ...check, ...state }
  }
  // A failed read is tried again on the next press.
  await poe2Mod.value.loadWaystoneData()
}
const poe2NoData = computed(() => !!poe2Text.value && !!poe2Mod.value && !poe2Mod.value.waystoneData.value)
const emptyText = computed(() => {
  if (!poe2) return "That item isn't a map, invitation, logbook, heist contract or chart."
  return poe2NoData.value ? "Couldn't load the waystone mod list. Press the key again to retry." : "That item isn't a waystone, a precursor tablet, a Logbook or a Saga."
})

// Same placement as APT's item info: next to the stash or inventory panel,
// on the side away from the hovered item.
function place (position: { x: number, y: number }) {
  const width = wm.size.value.width
  const poePanelWidth = wm.poePanelWidth.value
  const side = position.x > (window.screenX + width / 2) ? 'inventory' : 'stash'
  props.config.anchor = {
    pos: side === 'stash' ? 'cl' : 'cr',
    y: 50,
    x: side === 'stash'
      ? (poePanelWidth / width) * 100
      : ((width - poePanelWidth) / width) * 100
  }
}

// Which press may still open the card. Going back to the game cancels one that is
// still loading: the card would open over the game and hide the dock's icons.
let pressNo = 0
function check (e: EarlyMapCheck) {
  const press = ++pressNo
  ensureMapModsConfig()
  if (!props.config.moved) place(e.position)
  if (poe2) {
    poe2Text.value = e.clipboard
    item.value = null
    const parsed = parseClipboard(e.clipboard).unwrapOr(null)
    poe2Expedition.value = parsed && POE2_EXPEDITION.test(parsed.info.refName) ? parsed : null
    loadPoe2().catch(() => {}).finally(() => { if (press === pressNo) wm.show(props.config.wmId) })
    return
  }
  const parsed = parseClipboard(e.clipboard).unwrapOr(null)
  item.value = parsed && isMapLike(parsed) ? parsed : null
  wm.show(props.config.wmId)
}

const handler = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target === MAP_MODS_TARGET) check(e)
})
const focus = Host.onEvent('MAIN->OVERLAY::focus-change', (s) => { if (!s.overlay) pressNo++ })
// Alt+M pressed before this code had loaded (just after start).
earlyMapCheck.mounted = true
{
  const { press, at } = earlyMapCheck
  earlyMapCheck.press = null
  if (press && Date.now() - at < EARLY_CHECK_MS) check(press)
}
onUnmounted(() => {
  handler.abort()
  focus.abort()
  earlyMapCheck.mounted = false
})

function close () {
  if (Host.isElectron) Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
  else wm.hide(props.config.wmId)
}

function openRewards () {
  showRewards()
  openRegex()
}

function openRegex () {
  wm.hide(props.config.wmId)
  if (mapMods.value) wm.show(mapMods.value.wmId)
}
</script>
