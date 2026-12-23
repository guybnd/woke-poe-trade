<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- Only the icon while playing. The card takes clicks with the game focused, but not typing, so adding an item opens the overlay. -->
    <DockItem ref="dockRef" :menu="dockMenu" id="drop-counter" title="Drop counter" :show="dockShow"
      :badge="counts.maps || null" :wm-id="config.wmId" :card-width="cardWidth" @open-change="cardChanged">
      <template #card>
        <template v-if="config.layout === 'strip'">
          <div :class="$style.strip">
            <button type="button" :class="$style.tile" @click="changeMaps(counts, 1); saveConfig()"
              @contextmenu.prevent="changeMaps(counts, -1); saveConfig()"
              @mouseenter="stripHover = 'maps'" @mouseleave="stripHover = null">
              <span :class="$style.tileLabel" class="w-head-font w-accent">Maps</span>
              <span :class="$style.tileCount" class="w-num">{{ counts.maps }}</span>
            </button>
            <span :class="$style.stripRule" />
            <button v-for="line in counts.items" :key="line.name" type="button" :class="$style.tile" :aria-label="line.name"
              @click="bump(line)" @contextmenu.prevent="unbump(line)"
              @mouseenter="stripHover = line.name" @mouseleave="stripHover = null">
              <WIcon :src="art(line)" fallback="fas fa-hashtag" :style="{ width: '34px', height: '34px' }" />
              <span :class="[$style.tileCount, { 'w-dim': !line.drops.length }]" class="w-num">{{ line.drops.length }}</span>
            </button>
            <button type="button" :class="$style.tile" aria-label="Add an item" @click="openToAdd"
              @mouseenter="stripHover = 'add'" @mouseleave="stripHover = null">
              <i class="fas fa-plus w-accent" />
            </button>
          </div>
          <!-- Idle: what the mouse does, as glyphs (pick d1). Hovered: the tile's name and detail. Same height both ways. -->
          <div :class="$style.stripHint" class="w-dim" data-strip-hint>
            <template v-if="stripHint">
              <span v-if="stripHint.name" v-item-tip="{ name: stripHint.name, type: stripHint.type }" class="w-trunc" style="color: var(--w-fg);">{{ stripHint.name }}</span>
              <span class="w-trunc">{{ stripHint.detail }}</span>
            </template>
            <template v-else>
              <span :class="$style.cue" aria-label="Click adds one"><span v-html="MOUSE_GLYPHS.click" />+1</span>
              <span :class="$style.cue" aria-label="Right-click takes one off"><span v-html="MOUSE_GLYPHS.right" />&minus;1</span>
            </template>
          </div>
        </template>
        <template v-else>
          <div :class="$style.mapsRow">
            <span class="w-dim grow">Maps run</span>
            <button type="button" class="w-icon-btn" aria-label="One map less" @click="changeMaps(counts, -1); saveConfig()"><i class="fas fa-minus text-xs" /></button>
            <span :class="$style.mapsCount" class="w-num">{{ counts.maps }}</span>
            <button type="button" class="w-icon-btn" aria-label="One map more" @click="changeMaps(counts, 1); saveConfig()"><i class="fas fa-plus text-xs" /></button>
          </div>
          <div v-for="line in counts.items" :key="line.name" v-item-tip="{ name: line.name, type: line.type, noMenu: true }" :class="$style.cardRow" @contextmenu.prevent="unbump(line)">
            <WIcon :src="art(line)" fallback="fas fa-hashtag" size="lg" />
            <div class="min-w-0">
              <div class="w-trunc">{{ line.name }}</div>
              <div :class="$style.detail" class="w-dim w-trunc">{{ lineDetail(line, counts.maps) }}</div>
            </div>
            <span :class="$style.mapsCount" class="w-num">{{ line.drops.length }}</span>
            <button type="button" :class="$style.plus" :aria-label="`Add one ${line.name}`" @click="bump(line)">+1</button>
          </div>
          <button type="button" :class="$style.addRow" @click="openToAdd"><i class="fas fa-plus text-xs" /> Add an item</button>
        </template>
      </template>
    </DockItem>

    <WPanel ref="panel" :title="config.wmTitle || 'Drop counter'" :icon="panelIcon" width="24rem">
      <div class="flex flex-col gap-2 py-2" style="padding-left: var(--w-pad); padding-right: var(--w-pad);">
        <div ref="searchBox" class="relative">
          <WField v-model="query" icon="fas fa-plus" placeholder="Add an item" class="w-full" @keydown.enter="addFirst" />
          <!-- In the flow, not floating: the panel is short when the list is, and would clip it. -->
          <div v-if="results.length" class="w-surface mt-1 py-1">
            <button v-for="r in results" :key="r.type + r.name" v-item-tip="r.type ? { name: r.name, type: r.type, noMenu: true } : null" type="button" class="w-row w-full text-left" style="grid-template-columns: minmax(0,1fr) auto;" @click="addResult(r)">
              <span class="w-trunc flex items-center gap-1"><WIcon :src="art(r)" fallback="fas fa-hashtag" />{{ r.label }}</span>
              <span class="w-dim text-xs">{{ r.hint }}</span>
            </button>
          </div>
        </div>
        <div :class="$style.panelRow">
          <span class="w-dim grow">Maps run</span>
          <button type="button" class="w-icon-btn" aria-label="One map less" @click="changeMaps(counts, -1)"><i class="fas fa-minus text-xs" /></button>
          <span :class="$style.mapsCount" class="w-num">{{ counts.maps }}</span>
          <button type="button" class="w-icon-btn" aria-label="One map more" @click="changeMaps(counts, 1)"><i class="fas fa-plus text-xs" /></button>
          <span :class="$style.rowEnd" />
        </div>
        <!-- Empty: a faint row in the shape a counted drop takes (pick d4), not a sentence. -->
        <div v-if="!counts.items.length" :class="[$style.panelRow, $style.ghost]" aria-hidden="true" data-drop-ghost>
          <WIcon :src="art(GHOST)" fallback="fas fa-hashtag" size="lg" />
          <div class="min-w-0 grow">
            <div v-item-tip="{ name: GHOST.name, type: GHOST.type, noMenu: true }" class="w-trunc">{{ GHOST.name }}</div>
            <div :class="$style.detail" class="w-dim w-trunc"><span :class="$style.rate">1 in 10</span><span :class="$style.gapBar"><i style="width: 60%;" /><u style="left: 100%;" /></span></div>
          </div>
          <span :class="$style.ghostBtn"><i class="fas fa-minus text-xs" /></span>
          <span :class="$style.mapsCount" class="w-num">0</span>
          <span :class="$style.ghostBtn"><i class="fas fa-plus text-xs" /></span>
          <span :class="$style.rowEnd" />
        </div>
        <!-- Remove sits behind the row's hover ⋯ (and right-click), away from + (pick d2). -->
        <div v-for="line in counts.items" :key="line.name" :class="$style.panelRow" data-row data-drop-row @contextmenu.prevent="rowMenu($event, line)">
          <WIcon :src="art(line)" fallback="fas fa-hashtag" size="lg" />
          <div v-item-tip="{ name: line.name, type: line.type }" class="min-w-0 grow">
            <div class="w-trunc">{{ line.name }}</div>
            <!-- Rate first, then maps since the last drop against the usual gap (pick d3). -->
            <div :class="$style.detail" class="w-dim w-trunc" data-drop-detail>
              <template v-if="dry(line).since == null">{{ lineDetail(line, counts.maps) }}</template>
              <template v-else>
                <template v-if="dry(line).rate != null">
                  <span :class="$style.rate" class="w-num">1 in {{ dry(line).rate }}</span>
                  <span :class="[$style.gapBar, { [$style.over]: dry(line).over }]" data-drop-dry><i :style="{ width: `${dry(line).fill * 100}%` }" /><u :style="{ left: `${dry(line).tick * 100}%` }" /></span>
                </template>
                <span :class="{ [$style.overText]: dry(line).over }" class="w-num">{{ sinceText(dry(line).since!) }}</span>
              </template>
            </div>
          </div>
          <button type="button" class="w-icon-btn" :aria-label="`Take one ${line.name} off`" @click="unbump(line)"><i class="fas fa-minus text-xs" /></button>
          <span :class="$style.mapsCount" class="w-num">{{ line.drops.length }}</span>
          <button type="button" class="w-icon-btn" :aria-label="`Add one ${line.name}`" @click="bump(line)"><i class="fas fa-plus text-xs" /></button>
          <span :class="$style.rowEnd">
            <button type="button" class="w-icon-btn" :class="$style.more" title="More" :aria-label="`More for ${line.name}`" aria-haspopup="menu" data-drop-more @click="rowMenu($event, line)"><i class="fas fa-ellipsis-h" /></button>
          </span>
        </div>
        <WButton v-if="counts.maps || counts.items.length" variant="ghost" size="sm" icon="fas fa-undo" class="self-start" title="You can undo" @click="reset()">Reset counts</WButton>
      </div>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetDropCounterSpec } from '../widget-specs'

export default { widget: widgetDropCounterSpec }
</script>

<script setup lang="ts">
import { computed, inject, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { saveConfig } from '@/web/Config'
import { MainProcess } from '@/web/background/IPC'
import { parseClipboard } from '@/parser'
import { WPanel, WField, WButton, WIcon, openMenu, toast, vItemTip } from '../ui'
import type { MenuEntry } from '../ui'
import { itemMenuHead } from '../ui/tooltip/item-menu'
import { MOUSE_GLYPHS } from '../ui/mouse-glyph'
import { ninjaIcon, moduleIcon } from '../ui/game-icons'
import { popupAnchor } from '../ui/window-anchor'
import DockItem from '../dock/DockItem.vue'
import { dockIconEl, showWithOverlay } from '../dock/dock'
import type { DockMenuAction } from '../dock/dock'
import { isFarmedMap } from '../shared/map-areas'
import { countNewMap } from '../shared/map-runs'
import { usePriceIndex } from '../market/price-index'
import { isPoe2Data } from '@/assets/data'
import type { Poe2Drops } from './poe2/drops'
import { searchPrices, typeLabel } from '../search/search'
import { heldUntil, onGameLog } from '../shared/game-log'
import type { LogLine } from '../shared/game-log'
import { useZone } from '../shared/zone'
import { DROP_COUNTER_TARGET, addLine, changeMaps, countsFor, drySpell, dropName, findLine, initDropCounter, lineDetail, minusOne, peekText, plusOne, removeLine, resetCounts, resetLine, restoreCounts, restoreLine, sinceText } from './drop-counter'
import type { DropCounterWidget, DropLine } from './drop-counter'
// The header shows the module's own art, the same as the dock and tab bar.
const panelIcon = moduleIcon('drop-counter').art ?? 'divine'

const props = defineProps<{
  config: DropCounterWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Drop counter'
  props.config.anchor = popupAnchor()
  initDropCounter(props.config)
  wm.show(props.config.wmId)
}

// This game's tally: PoE 1's on the widget, PoE 2's in its own `poe2`.
// Read through props.config each time: saving swaps the config for a new copy.
const game = isPoe2Data() ? 'poe2' : 'poe1'
countsFor(props.config, game)
const counts = computed(() => countsFor(props.config, game))

const zone = useZone()
const prices = usePriceIndex()
// PoE 2: names from its item data and maps from its area table, as their own chunk.
const poe2 = shallowRef<Poe2Drops | null>(null)
let poe2Ready: Promise<void> | null = null
if (isPoe2Data()) {
  poe2Ready = import('./poe2/drops').then(async m => {
    poe2.value = m.loadPoe2Drops()
    await poe2.value.ready
  }).catch(e => { console.warn('[drop-counter] could not load PoE 2 drops', e) })
}
const dockRef = shallowRef<InstanceType<typeof DockItem> | null>(null)
const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
const searchBox = shallowRef<HTMLElement | null>(null)
const cardOpen = shallowRef(false)
// The strip's hovered tile: 'maps', 'add', or an item name. Worked out live, so
// it follows a click.
const stripHover = shallowRef<string | null>(null)
// Null when idle: the line shows the mouse glyphs instead.
const stripHint = computed<{ name?: string, type?: string, detail: string } | null>(() => {
  const hover = stripHover.value
  if (hover === 'maps') return { detail: 'Maps run' }
  if (hover === 'add') return { detail: 'Add an item' }
  const line = hover ? findLine(counts.value.items, hover) : null
  return line ? { name: line.name, type: line.type, detail: lineDetail(line, counts.value.maps) } : null
})

// The empty window's example row: each game's own Divine Orb art.
const GHOST = { type: 'Currency', name: 'Divine Orb' }

const dry = (line: DropLine) => drySpell(line, counts.value.maps)

// Not while levelling: nothing here is about the campaign.
// PoE 2's act ids (G1_1) aren't PoE 1's, so its area table says.
const dockShow = computed(() => isPoe2Data() ? !(poe2.value?.isCampaign(zone.areaId) ?? false) : zone.kind !== 'campaign')

// Tiles wrap after eight; never narrower than the hint under them.
const cardWidth = computed(() => {
  if (props.config.layout !== 'strip') return '21rem'
  const tiles = Math.min(8, counts.value.items.length + 2)
  return `max(18rem, calc(${tiles} * 58px + 20px))`
})

function art (x: { type: string, name: string }) {
  return ninjaIcon(x.type, x.name) ?? undefined
}

function bump (line: DropLine) {
  plusOne(counts.value, line)
  // Not with the card open: it shows the count, and a growing icon can shift it
  // from under the mouse.
  if (!cardOpen.value) dockRef.value?.peek(peekText(line, counts.value.maps))
  saveConfig()
}

function cardChanged (open: boolean) {
  cardOpen.value = open
  // A mouse leave can go missing in game.
  if (!open) stripHover.value = null
}

function unbump (line: DropLine) {
  minusOne(line)
  saveConfig()
}

// --- Adding ---
const query = shallowRef('')

interface Result { type: string, name: string, label: string, hint: string }

const results = computed<Result[]>(() => {
  const q = query.value.trim()
  if (!q) return []
  const found: Result[] = isPoe2Data()
    ? poe2.value?.search(q, 6) ?? []
    : searchPrices(prices.raw.value?.items ?? [], q, { limit: 6 })
        .map(g => ({ type: g.type, name: g.name, label: g.name, hint: typeLabel(g.type) }))
  if (!found.some(r => r.name.toLowerCase() === q.toLowerCase())) {
    found.push({ type: '', name: q, label: `Count "${q}" by that name`, hint: 'Any text' })
  }
  return found
})

function addResult (r: Result) {
  addLine(counts.value, r)
  query.value = ''
  focusSearch()
  saveConfig()
}

function addFirst () {
  if (results.value.length) addResult(results.value[0])
}

// From the card the panel is still hidden until the overlay has opened, and a
// hidden box can't take focus: try again once it has.
let focusWanted = false
function focusSearch () {
  focusWanted = true
  nextTick(() => {
    const input = searchBox.value?.querySelector('input')
    input?.focus()
    if (input && document.activeElement === input) focusWanted = false
  })
}
watch(() => wm.active.value, (active) => {
  if (!active) focusWanted = false
  else if (focusWanted) focusSearch()
})

function openToAdd () {
  showWithOverlay(wm, props.config.wmId)
  focusSearch()
}

// --- Removing ---
// Undo reads counts when it runs: saving swaps the config for a new copy.
function remove (line: DropLine) {
  const removed = removeLine(counts.value, line.name)
  if (!removed) return
  saveConfig()
  toast(`Removed ${line.name}`, {
    anchor: panel.value?.el,
    undo: () => { restoreLine(counts.value, removed); saveConfig() }
  })
}

// One line back to zero, from its ⋯ menu.
function resetOne (line: DropLine) {
  const name = line.name
  const had = resetLine(line)
  saveConfig()
  toast(`${name} back to 0`, {
    anchor: panel.value?.el,
    undo: () => { const l = findLine(counts.value.items, name); if (l) { l.drops = [...had, ...l.drops].sort((a, b) => a - b); saveConfig() } }
  })
}

// The row's ⋯ and right-click: the same menu, with the item on top.
function rowMenu (e: MouseEvent, line: DropLine) {
  const entries: MenuEntry[] = [
    { label: 'Reset this one', icon: 'fas fa-undo', disabled: !line.drops.length, action: () => { resetOne(line) } },
    { label: 'Remove', icon: 'fas fa-times', danger: true, action: () => { remove(line) } }
  ]
  if (e.type === 'contextmenu') { openMenu(e, entries); return }
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  openMenu({ x: r.right, y: r.bottom, from: el }, entries, itemMenuHead({ name: line.name, type: line.type }, e) ?? undefined)
}

function reset (dock = false) {
  const backup = resetCounts(counts.value)
  saveConfig()
  toast('Counts reset', {
    anchor: dock ? dockIconEl('drop-counter') : panel.value?.el,
    dock,
    undo: () => { restoreCounts(counts.value, backup); saveConfig() }
  })
}

const dockMenu = computed<DockMenuAction[]>(() => [
  { label: 'Add an item', icon: 'fas fa-plus', action: openToAdd },
  { label: 'Reset counts', icon: 'fas fa-undo', action: () => { reset(true) } }
])

// --- Maps ---
// PoE 2: a map entered before its area rules are in waits for them.
const countMaps = (lines: LogLine[]) => {
  if (!props.config.autoCountMaps) return
  let changed = false
  for (const { ev } of lines) {
    if (ev?.kind !== 'area' || !(isPoe2Data() ? poe2.value?.isMap(ev.areaId) ?? false : isFarmedMap(ev.areaId))) continue
    if (countNewMap(counts.value, ev.areaId, ev.seed)) {
      changeMaps(counts.value, 1)
      changed = true
    }
  }
  if (changed) saveConfig()
}
onGameLog(poe2Ready ? heldUntil(poe2Ready, countMaps) : countMaps)

// --- Hotkey: +1 the hovered item (copied by APT), adding it if it's new ---
const itemListener = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target !== DROP_COUNTER_TARGET) return
  const parsed = parseClipboard(e.clipboard).unwrapOr(null)
  if (!parsed) return
  const name = dropName(parsed)
  const line = findLine(counts.value.items, name) ??
    addLine(counts.value, { type: isPoe2Data() ? poe2.value?.typeOf(name) ?? '' : prices.raw.value?.items.find(i => i.name === name)?.type ?? '', name })
  // PoE 2: a line added before its item data was in gets its type now (a unique's art and tooltip).
  if (line && isPoe2Data() && !line.type) line.type = poe2.value?.typeOf(name) ?? ''
  if (line) bump(line)
})
onUnmounted(() => { itemListener.abort() })
</script>

<style module>
.mapsRow, .cardRow { display: flex; align-items: center; gap: 8px; padding: 5px var(--w-pad); }
.mapsRow { border-bottom: 1px solid var(--w-line); }
.cardRow { display: grid; grid-template-columns: var(--w-icon-lg) minmax(0, 1fr) auto auto; }
.cardRow:hover { background: var(--w-line-soft); }
.panelRow { display: flex; align-items: center; gap: 6px; min-height: 30px; }
.rowEnd { width: 22px; flex: none; }
.detail { font-size: var(--w-fs-xs); }
.mapsCount { min-width: 28px; text-align: center; font-size: var(--w-fs-lg); font-weight: 600; }
.plus {
  width: 44px;
  height: 28px;
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  background: var(--w-accent-soft);
  color: var(--w-accent);
  font: 600 var(--w-fs-md) var(--w-num);
  cursor: pointer;
}
.plus:hover { background: var(--w-accent); color: var(--w-accent-fg); }
.addRow {
  width: 100%;
  height: 32px;
  padding: 0 var(--w-pad);
  background: none;
  border: 0;
  border-top: 1px solid var(--w-line);
  color: var(--w-dim);
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.addRow:hover { color: var(--w-fg); }
.strip { display: flex; flex-wrap: wrap; align-items: center; padding: 3px; }
.stripRule { width: 1px; height: 54px; margin: 0 3px; background: var(--w-line); }
.tile {
  width: 58px;
  height: 74px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 3px;
  padding: 0;
  background: none;
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
  color: var(--w-fg);
  cursor: pointer;
}
.tile:hover { background: var(--w-accent-soft); border-color: var(--w-line-strong); }
.tileLabel { height: 34px; display: grid; place-items: center; }
.tileCount { font-size: var(--w-fs-lg); font-weight: 600; }
.stripHint { display: flex; align-items: center; gap: 12px; min-height: 22px; padding: 3px var(--w-pad) 5px; border-top: 1px solid var(--w-line); font-size: var(--w-fs-xs); white-space: nowrap; overflow: hidden; }
.cue { display: inline-flex; align-items: center; gap: 4px; font-family: var(--w-num); }
.cue :global(.w-mouse-glyph) { width: 11px; height: 14px; }
.more { visibility: hidden; }
.panelRow:hover .more, .panelRow:focus-within .more, .more:focus-visible { visibility: visible; }
.rate { color: var(--w-fg); font-weight: 600; }
.gapBar { position: relative; display: inline-block; width: 46px; height: 3px; margin: 0 6px; vertical-align: middle; background: var(--w-line); }
.gapBar i { position: absolute; left: 0; top: 0; bottom: 0; background: var(--w-dim); }
.gapBar u { position: absolute; top: -2px; height: 7px; width: 1px; margin-left: -1px; background: var(--w-dim); }
.gapBar.over i { background: var(--w-warn); }
.overText { color: var(--w-warn); }
.ghost { opacity: 0.35; }
.ghostBtn { width: 22px; display: inline-flex; justify-content: center; color: var(--w-dim); }
</style>
