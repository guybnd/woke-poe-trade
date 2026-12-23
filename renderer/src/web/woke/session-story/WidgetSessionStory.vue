<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false" :readonly="true">
    <!-- A night is read from Client.txt: see story.ts. -->
    <!-- Session story has no window of its own: the icon opens Session analytics. -->
    <DockItem ref="dockRef" id="session-story" title="Session analytics" :show="!!shown" :wm-id="analyticsId"
      :wake="store.finished.value" card-width="24rem" :menu="dockMenu" @activate="openAnalytics('history')">
      <template #card>
        <!-- The cog in the card's head opens the "After a map" settings as a menu
             (pick s4 A): the card keeps its height. -->
        <TonightBand>
          <template #head>
            <button type="button" :class="[$style.cog, { 'w-accent': cardGear }]" class="w-dim" data-chip-gear-card
              title="After a map: where its time shows and how it goes away" @click="openChipMenu"><i class="fas fa-cog" /></button>
          </template>
        </TonightBand>
      </template>
    </DockItem>
    <GlanceBar v-if="glanceOn(config)" :map="glanceMap" :after="barLine" :since="glanceSince" :before="glanceBefore" :afk-at="glanceAfk" :editing="placingGlance" :movable="wm.active.value" :pos="config.glancePos ?? null"
      :fields="config.glanceFields" :show="config.glanceShow" :last="lastMap" :config="config" @move="moveGlance" />
    <MapToast :chip="chip" :close-key="config.chipKey || null" :size="toastSize" @close="closeChip" @hold="holdChip" @resize="resizeChip"
      :pos="config.chipPos ?? null" @move="moveChip" />
  </Widget>
</template>

<script lang="ts">
import { widgetSessionStorySpec } from '../widget-specs'
import { initSessionStoryWidget } from './widget'

export default { widget: widgetSessionStorySpec }
// Session analytics shows tonight's card through this chunk (loaded whenever
// Session story is on). Importing TonightBand.vue there directly would split it
// into its own chunk and grow the startup bundle's preload lists.
export { default as TonightBand } from './TonightBand.vue'
export { default as NightsList } from './NightsList.vue'
</script>

<script setup lang="ts">
import { computed, inject, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { toast } from '../ui'
import MapToast from './MapToast.vue'
import GlanceBar from './GlanceBar.vue'
import { chipMenu } from './chip-menu'
import { menuState, openMenu, refreshMenu } from '../ui/layer'
import type { MenuEntry } from '../ui/layer'
import { formatChaos, formatClock, formatDuration, formatSigned } from '../ui/format'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { hideWhilePlaying, openOverlay, openSettingsPage } from '../dock/dock'
import { lineTime } from '../campaign/log-tail'
import { followGameLog } from '../shared/game-log'
import { configTaken } from '../shared/apply-config'
import TonightBand from './TonightBand.vue'
import { NIGHT_GAP_MS, NightTracker } from './story'
import type { NightStory } from './story'
import { MapLog } from './map-log'
import { chipLines, clampToastSize, compareMap } from './chip'
import { lastMapOf } from './glance-fields'
import type { LastMap } from './glance-fields'
import type { ToastSize } from './chip'
import type { MapCompare } from './chip'
import type { MapRecord } from './map-log'
import { useNights } from './store'
import { useNightList } from './nights'
import { savedOpenRequest } from '../shared/saved-open'
import { ANALYTICS_TYPE } from '../analytics/types'
import { isSkippedArea, knownAreaName, setSkipAreas } from '../shared/skip-areas'
import { setAreaSkip } from '../shared/map-areas'
import { CHIP_CLOSE_TARGET } from './widget'
import { chipPlaceOf, glanceOn } from './glance'
import type { SessionStoryWidget } from './widget'
import { MainProcess } from '@/web/background/IPC'
import { AppConfig, pushHostConfig, saveConfig } from '@/web/Config'
import { MODULES, isModuleOn } from '../modules'

const props = defineProps<{ config: SessionStoryWidget }>()
const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  Object.assign(props.config, initSessionStoryWidget(props.config.wmId))
}
hideWhilePlaying(props.config)
// No window of its own: the tab bar and Ctrl+Space's tool list leave it out.
if (!props.config.wmFlags.includes('menu::skip')) props.config.wmFlags = [...props.config.wmFlags, 'menu::skip']

const store = useNights()
// Vaults and other areas that aren't counted as maps (Settings); Farming,
// Net worth, the drop counter and death recap use the same list.
setAreaSkip((areaId) => isSkippedArea(knownAreaName(areaId)))
watch(() => props.config.skipAreas, (list, old) => {
  setSkipAreas(list)
  // Tonight's card and Ctrl+Space follow a changed list right away.
  if (old !== undefined || list !== undefined) store.setLive(store.keptDraft())
}, { immediate: true, deep: true })
const dockRef = shallowRef<{ peek: (text: string, ms?: number) => void, unpeek: () => void, togglePin: () => void, pinned: boolean } | null>(null)
// The map chip stays this long after you leave a map.
const CHIP_MS = 8000
// "Until the next map" still lets go after this long.
const UNTIL_MAP_MS = 2 * 3_600_000
const chipMs = () => {
  const s = props.config.chipSeconds
  return s === 0 ? UNTIL_MAP_MS : typeof s === 'number' && s > 0 ? s * 1000 : CHIP_MS
}
// The toast in the middle of the screen, while it shows.
const chip = shallowRef<{ rec: MapRecord, cmp: MapCompare } | null>(null)
let chipTimer: ReturnType<typeof setTimeout> | undefined
// When the toast goes; it waits while the pointer is on it.
let chipEndsAt = 0
let chipHeld = false
function startChipTimer (ms: number) {
  clearTimeout(chipTimer)
  chipEndsAt = Date.now() + ms
  chipTimer = setTimeout(() => { chip.value = null; chipHeld = false }, ms)
}
function showChip (rec: MapRecord, cmp: MapCompare, ms: number) {
  chip.value = { rec: { ...rec, npcs: [...rec.npcs] }, cmp }
  chipHeld = false
  startChipTimer(ms)
}
// After the pointer leaves it, at least this long before it goes.
const AFTER_HOLD_MS = 2500
function holdChip (on: boolean) {
  if (!chip.value || on === chipHeld) return
  chipHeld = on
  if (on) clearTimeout(chipTimer)
  else startChipTimer(Math.max(AFTER_HOLD_MS, chipEndsAt - Date.now()))
}
// Its size, from dragging its corner; saved when the drag ends.
const toastSize = computed(() => clampToastSize(props.config.chipSize))
// Dragged by its title bar; saved when the drag ends.
function moveChip (pos: { x: number, y: number }, done: boolean) {
  props.config.chipPos = pos
  if (done) saveConfig()
}
function resizeChip (size: ToastSize, done: boolean) {
  props.config.chipSize = size
  if (done) saveConfig()
}
onUnmounted(() => { clearTimeout(chipTimer) })
// The dock is showing the map line (not the night's summary).
let chipPeek = false
// The map you just left, on the glance bar for a few seconds.
const barLine = shallowRef<string | null>(null)
let barTimer: ReturnType<typeof setTimeout> | undefined
function showBarLine (text: string, ms: number) {
  clearTimeout(barTimer)
  barLine.value = text
  barTimer = setTimeout(() => { barLine.value = null }, ms)
}
onUnmounted(() => { clearTimeout(barTimer) })
function closeChip () {
  clearTimeout(chipTimer)
  clearTimeout(barTimer)
  barLine.value = null
  chip.value = null
  chipHeld = false
  if (chipPeek) dockRef.value?.unpeek()
  chipPeek = false
}
// The close hotkey (Settings).
const chipKeySub = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  if (e.target === CHIP_CLOSE_TARGET) closeChip()
})
onUnmounted(() => { chipKeySub.abort() })
// The glance bar (on unless turned off): the map you're in, from the map log.
// With the overlay open, the bar in a map takes the mouse and drags (its grip
// shows on hover only). While Settings is open it also shows outside a map,
// outlined, so it can be placed before one; not over a price check or trade
// search out of a map (#744). Saved when the drag ends, or when Settings
// closes (saveConfig waits while it's open).
const placingGlance = computed(() => wm.active.value &&
  wm.widgets.value.some(w => w.wmType === 'settings' && w.wmWants === 'show'))
function moveGlance (pos: { x: number, y: number }, done: boolean) {
  props.config.glancePos = pos
  if (done) saveConfig()
}
const glanceSince = shallowRef(0)
const glanceBefore = shallowRef(0)
const glanceAfk = shallowRef<number | null>(null)
const glanceMap = shallowRef<{ name: string, areaLevel: number, deaths: number, npcs: readonly string[] } | null>(null)
// The map you just left, for the bar between maps (when it stays out of maps).
const lastMap = shallowRef<LastMap | null>(null)
// `replayed`: right after reading the log's tail, when you may already be in a map.
function syncGlance (replayed = false) {
  const cur = (live || replayed) && glanceOn(props.config) && mapLog.inCountedMap ? mapLog.current : null
  if (!cur) { glanceMap.value = null; return }
  glanceSince.value = mapLog.enteredThisTime
  glanceBefore.value = mapLog.timeBefore
  glanceAfk.value = mapLog.afkSince
  // The name comes a line after the area starts, deaths and mechanics as they
  // happen: a new object only when one of them changes.
  const g = glanceMap.value
  if (g?.name !== cur.name || g.areaLevel !== cur.areaLevel || g.deaths !== cur.deaths || g.npcs.length !== cur.npcs.length) {
    glanceMap.value = { name: cur.name, areaLevel: cur.areaLevel, deaths: cur.deaths, npcs: [...cur.npcs] }
  }
}
watch([() => props.config.glance, configTaken], () => syncGlance(true))
// Each map, for the chip and Session analytics' Map history.
const mapLog = new MapLog({
  onLeave: (rec) => {
    if (!live) return
    if (glanceOn(props.config)) lastMap.value = lastMapOf(rec, compareMap(rec, store.maps.value))
    const place = chipPlaceOf(props.config)
    // The toast in the middle takes the mouse only once the pointer rests on it.
    if (place === 'center') showChip(rec, compareMap(rec, store.maps.value), chipMs())
    else if (place === 'bar') showBarLine(chipText(rec), chipMs())
    else if (place === 'dock') {
      dockRef.value?.peek(chipText(rec), chipMs())
      chipPeek = true
    }
  },
  // Into a map: the toast goes (it takes clicks, and a fight is no place for
  // that), and so does a dock line set to stay until then.
  onEnter: () => {
    if (live && (props.config.chipSeconds === 0 || chip.value || barLine.value)) closeChip()
  },
  onDone: (rec) => { store.addMap(rec).catch(() => {}) }
})

const tracker = new NightTracker((draft) => {
  mapLog.finish(draft.lastAt)
  lastMap.value = null
  syncGlance()
  store.finish(draft).then(async (story) => {
    // The icon only shows once the saved night is drawn; a peek before that is dropped.
    await nextTick()
    if (!live) return
    dockRef.value?.peek(peekText(story))
    chipPeek = false
  }).catch(() => {})
})
// Back after the module was off: carry on with the night it was reading.
tracker.draft = store.keptDraft()

function syncLive () {
  store.setLive(tracker.draft)
}

// Ends a night once the log has been quiet: one timer, pushed back with each
// line, so nothing wakes up while you play.
let quietTimer: ReturnType<typeof setTimeout> | undefined
function armQuiet () {
  clearTimeout(quietTimer)
  if (!tracker.draft) return
  quietTimer = setTimeout(() => {
    tracker.tick(Date.now())
    syncLive()
  }, NIGHT_GAP_MS + 1000)
}

let live = false
let tailLines = new Set<string>()
let stopLog: (() => void) | null = null
let stopped = false
onUnmounted(() => {
  // The map being read is saved as it stands.
  if (mapLog.current) mapLog.finish(Date.now())
  stopped = true
  stopLog?.()
  clearTimeout(quietTimer)
})

// Saved nights first, so the tail only replays what came after the last one.
Promise.all([store.load(), store.loadMaps()]).then(async () => {
  // After an app restart: the night as saved, then the tail adds what came after.
  const saved = await store.readDraft()
  if (!tracker.draft) tracker.draft = saved
  if (stopped) return
  // The character the last saved map was run on, until the log names one.
  const lastMap = store.maps.value[0]
  if (lastMap?.char && lastMap.className && lastMap.charLevel != null) {
    mapLog.char = { name: lastMap.char, className: lastMap.className, level: lastMap.charLevel + lastMap.levelsGained }
  }
  stopLog = followGameLog({
    since: () => null,
    onTail: (tail) => {
      live = false
      tailLines = new Set(tail.lines)
      // Read again when the game opens a new log: only lines not seen yet.
      const lastEnd = Math.max(store.nights.value[0]?.endedAt ?? 0, tracker.draft?.lastAt ?? 0)
      // The last map left, not the first in the list: one gone back into is
      // listed by its first visit. From that second on, since leaving a map can
      // be the next one's area line (keepMap drops what's saved already).
      const mapsEnd = Math.max(0, ...store.maps.value.map(m => m.leftAt))
      const mapsRead = mapLog.lastAt
      for (const line of tail.lines) {
        const at = lineTime(line)
        if (at != null && at > lastEnd) tracker.feed(line, at)
        if (at != null && at >= mapsEnd && at > mapsRead) mapLog.feed(line, at)
      }
      // A night that went quiet while the app was closed ends now.
      tracker.tick(Date.now())
      syncGlance(true)
      syncLive()
      armQuiet()
    },
    onLines: (lines) => {
      live = true
      for (const { line, at } of lines) {
        if (tailLines.delete(line)) continue
        tracker.feed(line, at)
        mapLog.feed(line, at)
      }
      syncGlance()
      syncLive()
      armQuiet()
    }
  })
})

const { shown, profitOf } = useNightList()

// One line on the dock: "Fortress T16 · 1:30 · 1h avg 2:15 (2) ▼0:45 · …"
function chipText (rec: MapRecord): string {
  return chipLines(rec, compareMap(rec, store.maps.value), formatClock).join(' · ')
}

// The settings' preview: your last saved map, against the maps before it.
// The cog's menu, while it's open; the card stays pinned open under it.
const cardGear = shallowRef(false)
let pinnedForMenu = false
let menuAt: { x: number, y: number, from: Element | null } = { x: 0, y: 0, from: null }
function chipHooks () {
  return {
    redraw: (items: MenuEntry[]) => {
      if (!menuState.value) return
      menuState.value.items = items
      refreshMenu()
    },
    open: (items: MenuEntry[]) => { openMenu({ ...menuAt }, items); cardGear.value = true },
    openKeySettings: () => { openSettingsPage(wm, 'Sessions') },
    showMe: store.maps.value.length ? showMe : null,
    push: () => { pushHostConfig() },
    save: () => { saveConfig() }
  }
}
function openChipMenu (e: MouseEvent) {
  const btn = e.currentTarget as HTMLElement
  const r = btn.getBoundingClientRect()
  menuAt = { x: r.left, y: r.bottom + 4, from: btn }
  // The menu's backdrop takes the pointer off the card: hold the card open.
  if (!dockRef.value?.pinned) { dockRef.value?.togglePin(); pinnedForMenu = true }
  openMenu({ ...menuAt }, chipMenu(props.config, chipHooks()))
  cardGear.value = true
}
watch(menuState, (m) => {
  if (m || !cardGear.value) return
  cardGear.value = false
  if (pinnedForMenu && dockRef.value?.pinned) dockRef.value.togglePin()
  pinnedForMenu = false
})
function showMe () {
  const [last, ...before] = store.maps.value.filter(m => !isSkippedArea(m.name))
  if (!last) return
  const place = chipPlaceOf(props.config)
  if (place === 'center') showChip(last, compareMap(last, before), chipMs())
  else if (place === 'bar') showBarLine(chipLines(last, compareMap(last, before), formatClock).join(' · '), chipMs())
  else {
    dockRef.value?.peek(chipLines(last, compareMap(last, before), formatClock).join(' · '), chipMs())
    chipPeek = true
  }
}

function peekText (s: NightStory): string {
  const p = profitOf(s)
  const profit = p != null ? ` · ${formatSigned(p, x => formatChaos(x, s.divine))}` : ''
  return `${formatDuration(s.endedAt - s.startedAt - (s.afkMs ?? 0))} · ${s.maps.length} ${s.maps.length === 1 ? 'map' : 'maps'}${profit}`
}

// Session analytics on Map history or Nights; placed the first time if it isn't yet.
function openAnalytics (id: 'history' | 'nights') {
  // Not in this game yet (PoE 2, until Session analytics is ported): no switch to point at.
  if (!MODULES.some(m => m.id === 'session-analytics')) {
    toast('Map history and past sessions come to PoE 2 with Session analytics. Hover the icon for tonight.', { ms: 4000 })
    return
  }
  // Its module off: nothing would open, so point at the switch instead.
  if (!isModuleOn(AppConfig(), 'session-analytics')) {
    toast('Turn on Session analytics (Settings › Sessions) to see your maps and play sessions.', { ms: 4000 })
    return
  }
  openOverlay()
  if (!wm.widgets.value.some(w => w.wmType === ANALYTICS_TYPE)) wm.create(ANALYTICS_TYPE)
  savedOpenRequest.value = { tool: ANALYTICS_TYPE, id, at: Date.now() }
}
// The icon's own window is Session analytics, once it's placed: a click (also
// while playing) opens it, like any dock icon with a window.
const analyticsId = computed(() => isModuleOn(AppConfig(), 'session-analytics')
  ? wm.widgets.value.find(w => w.wmType === ANALYTICS_TYPE)?.wmId
  : undefined)
const dockMenu = computed<DockMenuAction[]>(() => [{
  label: 'Map history',
  icon: 'fas fa-map',
  action: () => openAnalytics('history')
}, {
  label: 'All play sessions',
  icon: 'fas fa-list',
  action: () => openAnalytics('nights')
}])
</script>

<style module>
.cog { all: unset; cursor: pointer; padding: 0 2px; align-self: center; }
.cog:hover { color: var(--w-accent); }
</style>
