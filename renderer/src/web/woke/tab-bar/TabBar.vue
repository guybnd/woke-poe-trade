<template>
  <div ref="railEl" :class="[$style.rail, { [$style.atEdge]: atEdge && !flat, [$style.onRight]: onRight && !flat, [$style.flat]: flat }]" class="w-surface" :style="railStyle" data-w-popup data-woke-frame data-widget-drag
    @mousedown="watchRailDrop" @wheel="onRailWheel">
    <!-- The mark gives way to the rail's settings while the mouse is on the rail. -->
    <span :class="$style.top">
      <img :src="markUrl" alt="" draggable="false" :class="$style.mark">
      <button :class="[$style.ic, $style.cfg]" aria-label="Toolbar layout and size"
        @click="openLayout" @mouseenter="showTip('Layout and size', false, $event)" @mouseleave="hideTip">
        <i class="fas fa-sliders-h" />
      </button>
    </span>
    <span :class="$style.sep" />
    <button :class="[$style.ic, $style.tools, { [$style.toolsOn]: popup?.kind === 'launcher' }]" aria-label="All tools"
      @click="openLauncher" @mouseenter="showTip(newsCount ? `All tools · ${newsCount} new` : 'All tools', false, $event)" @mouseleave="hideTip">
      <i class="fas fa-th" />
      <span v-if="newsCount" :class="$style.newsCount" data-news-count>{{ newsCount }}</span>
    </button>

    <template v-if="fixedTabs.length">
      <span :class="$style.sep" />
      <button v-for="tab in fixedTabs" :key="tab.wmId" :class="[$style.ic, { [$style.open]: tab.open }]" :aria-label="tab.name"
        @click="toggle(tab)" @contextmenu.prevent="openMenu(tab, $event)"
        @mouseenter="showTip(tab.name, tab.open, $event, tab.hotkey)" @mouseleave="hideTip">
        <tool-icon :art="tab.art" :icon="tab.icon" />
      </button>
    </template>

    <template v-if="pinTabs.length">
      <span :class="$style.sep" />
      <button v-for="(tab, i) in pinTabs" :key="tab.wmId" :data-pin="tab.wmId"
        :class="[$style.ic, { [$style.open]: tab.open, [$style.dragged]: iconDrag?.active && iconDrag.id === tab.wmId, [$style.dropBefore]: iconDrag?.active && iconDrag.at === i, [$style.dropAfter]: iconDrag?.active && iconDrag.at === pinTabs.length && i === pinTabs.length - 1 }]"
        :aria-label="tab.name" @mousedown="startIconDrag(tab, $event)"
        @click="toggle(tab)" @contextmenu.prevent="openMenu(tab, $event)"
        @mouseenter="showTip(tab.name, tab.open, $event, tab.hotkey)" @mouseleave="hideTip">
        <tool-icon :art="tab.art" :icon="tab.icon" />
      </button>
    </template>

    <!-- A fresh install's first tools: placed and loaded only once clicked. -->
    <template v-if="starterTabs.length">
      <span v-if="!pinTabs.length" :class="$style.sep" />
      <button v-for="tab in starterTabs" :key="tab.wmType" :data-starter-pin="tab.wmType" :class="$style.ic" :aria-label="tab.name"
        @click="openStarter(tab.wmType)" @mouseenter="showTip(tab.name, false, $event)" @mouseleave="hideTip">
        <tool-icon :art="tab.art" :icon="tab.icon" />
      </button>
    </template>

    <template v-if="openUnpinned.length">
      <span :class="$style.sep" />
      <button v-for="tab in openUnpinned" :key="tab.wmId" :class="[$style.ic, $style.open]" :aria-label="tab.name"
        @click="toggle(tab)" @contextmenu.prevent="openMenu(tab, $event)"
        @mouseenter="showTip(tab.name, true, $event, tab.hotkey)" @mouseleave="hideTip">
        <tool-icon :art="tab.art" :icon="tab.icon" />
      </button>
    </template>

    <span :class="$style.grip" title="Toolbar" data-tip-acts="drag:Move|right:Layout and size"
      @contextmenu.prevent="openLayout"><i class="fas fa-grip-lines" /></span>

    <Teleport to="body">
      <!-- Outside the rail, so marked again to wear the app colours. -->
      <div data-woke-frame :class="$style.contents">
        <div v-if="iconDrag?.active && draggedTab" :class="[$style.ic, $style.ghost]" :style="{ left: `${iconDrag.x}px`, top: `${iconDrag.y}px` }">
          <tool-icon :art="draggedTab.art" :icon="draggedTab.icon" />
        </div>

        <div v-if="tip && !popup && !iconDrag?.active" data-w-popup :class="[$style.tip, { [$style.tipLeft]: tip.left, [$style.tipFlat]: flat }]" :style="{ left: `${tip.x}px`, top: `${tip.y}px` }">
          <span v-if="tip.open" :class="$style.tipOpen" aria-label="open" />{{ tip.text }}<WKbd v-if="tip.keys" :keys="tip.keys" :class="$style.tipKey" />
        </div>

        <!-- First-run help (welcome.ts): loaded only while there's some to show. -->
        <rail-welcome v-if="welcomeDue" :rail="railEl" :flat="flat" :on-right="onRight" :busy="!!popup" :labels-busy="!!popup || !!tip || !!iconDrag?.active"
          :tool-open="tabs.some(tab => tab.open && !tab.iconOnly)" :layout="[config.railSize, config.anchor]" />

        <div v-if="popup" :class="$style.backdrop" @mousedown="closePopup" @contextmenu.prevent="closePopup" />

        <!-- Tools: every tool, one box for search and item paste -->
        <div v-if="popup?.kind === 'launcher'" ref="popupEl" data-w-popup :class="[$style.menu, $style.launcher]" :style="popupStyle" @contextmenu.prevent>
          <label :class="$style.find">
            <i class="fas fa-search" />
            <textarea ref="searchInput" v-model="query" :class="$style.findInput" rows="1" spellcheck="false"
              aria-label="Find a tool or an item, or paste an item" placeholder="Find a tool or an item, or paste an item (Ctrl V)"
              @paste="onBoxPaste" @keydown.enter.prevent="openFirstMatch" />
          </label>
          <div v-if="priceGroups.length" :class="$style.prices">
            <div :class="$style.head">Prices</div>
            <button v-for="g in priceGroups" :key="groupKey(g)" v-item-tip="groupTip(g)" :class="$style.priceRow" @click="openSearch(g.name)">
              <WIcon :src="ninjaIcon(g.type, g.name) ?? undefined" size="md" />
              <span :class="[$style.rowName, rarityClass(g.type)]">{{ g.name }}</span>
              <span :class="$style.priceSub">{{ g.variants.length > 1 ? `${g.variants.length} prices` : g.variants[0].variant }}</span>
              <span :class="$style.priceNow"><template v-if="g.low !== g.high"><WPrice :bulk="g.high < 1" :chaos="g.low" :divine="divine" /> to </template><WPrice :bulk="g.high < 1" :chaos="g.high" :divine="divine" /></span>
            </button>
          </div>
          <div :class="$style.cols" @mouseleave="hovered = null">
            <div v-for="(col, i) in launcherColumns" :key="i">
              <template v-for="group in col" :key="group.label">
                <div v-if="group.items.length" :class="['w-category', $style.head, $style.groupHead]">{{ group.label }}</div>
                <div v-for="entry in group.items" :key="entry.key"
                  :class="[$style.row, { [$style.rowPinned]: entry.tab?.pinned, [$style.rowOff]: entry.state === 'off' }]"
                  @mouseenter="pointAt(entry)" @focusin="pointAt(entry)"
                  @contextmenu.prevent.stop="entry.tab && openMenu(entry.tab, $event)">
                  <button :class="$style.rowMain" :aria-label="entry.name" :title="entryHint(entry)" @click="activate(entry)">
                    <tool-icon :art="entry.art" :icon="entry.icon" />
                    <span :class="$style.rowName">{{ entry.name }}</span>
                    <span v-if="newsOf(entry)" :class="$style.newSeal" data-news-seal>New</span>
                    <span v-if="entry.tab?.open" :class="$style.openDot" title="Window open" />
                    <span v-if="entry.tab && entry.tab.copies > 1" :class="$style.dup" title="Several copies of this tool">×{{ entry.tab.copies }}</span>
                  </button>
                  <span v-if="entry.state === 'off'" :class="$style.rowTag">Off</span>
                  <span v-else-if="entry.state === 'dock'" :class="$style.rowTag">Icon row</span>
                  <button v-else-if="entry.tab" :class="[$style.pin, { [$style.pinOn]: entry.tab.pinned }]"
                    :aria-label="entry.tab.pinned ? `Unpin ${entry.name} from the toolbar` : `Pin ${entry.name} to the toolbar`"
                    :title="entry.tab.pinned ? 'Unpin from the toolbar' : 'Pin to the toolbar'" @click="togglePin(entry.tab)">
                    <i class="fas fa-thumbtack" />
                  </button>
                </div>
              </template>
            </div>
          </div>
          <WNoMatch v-if="!launcherHasMatch && !priceGroups.length" :query="launcherQuery" @clear="clearLauncher" />
          <div v-else :class="$style.foot" data-launcher-foot>
            <template v-if="hovered"><span :class="$style.footName">{{ hovered.name }}</span><span :class="$style.footText">{{ [hoveredNote ?? toolDescription(hovered.wmType), entryHint(hovered)].filter(Boolean).join('. ') }}</span></template>
          </div>
        </div>

        <!-- the rail's own layout and size -->
        <div v-if="popup?.kind === 'layout'" ref="popupEl" data-w-popup :class="[$style.menu, $style.layoutMenu]" :style="popupStyle" data-rail-layout @contextmenu.prevent>
          <!-- The toolbar's own layout and size first; then what changes every tool. -->
          <div :class="$style.sectionHead">Toolbar layout and size</div>
          <div :class="$style.chipHead">Layout</div>
          <div :class="$style.chips">
            <button type="button" class="w-chip" :class="[$style.chip, { on: !flat }]" :aria-pressed="!flat" @click="setFlat(false)">Vertical</button>
            <button type="button" class="w-chip" :class="[$style.chip, { on: flat }]" :aria-pressed="flat" @click="setFlat(true)">Horizontal</button>
          </div>
          <div :class="$style.chipHead">Size <WKbd keys="Ctrl + Wheel" :class="$style.chipKeys" title="Over the toolbar" /></div>
          <div :class="$style.chips">
            <button v-for="s in RAIL_SIZES" :key="s" type="button" class="w-chip" :class="[$style.chip, { on: (config.railSize ?? RAIL_DEFAULT_SIZE) === s }]" :aria-pressed="(config.railSize ?? RAIL_DEFAULT_SIZE) === s" @click="setSize(s)">{{ s.toUpperCase() }}</button>
          </div>
          <hr :class="$style.rule">
          <div :class="$style.sectionHead">Tools look and size</div>
          <div :class="$style.chipHead">Theme</div>
          <div :class="[$style.chips, $style.chipsWrap]" data-rail-theme>
            <button v-for="t in WOKE_LOOKS" :key="t.id" type="button" class="w-chip" :class="[$style.chip, { on: uiArt === t.id }]" :aria-pressed="uiArt === t.id" :title="`${t.label}: ${t.hint}`" @click="uiArt = t.id">{{ t.label }}</button>
          </div>
          <div :class="$style.chipHead">UI size</div>
          <div :class="$style.chips" data-rail-ui-size>
            <button type="button" class="w-chip" :class="$style.chip" aria-label="Everything smaller" title="Everything smaller"
              :disabled="uiSize <= MIN_UI_SIZE" @click="nudgeUiSize(-1)"><i class="fas fa-minus" /></button>
            <span class="w-num" :class="$style.uiSizePct" data-rail-ui-size-pct>{{ uiSize }}%</span>
            <button type="button" class="w-chip" :class="$style.chip" aria-label="Everything bigger" title="Everything bigger"
              :disabled="uiSize >= MAX_UI_SIZE" @click="nudgeUiSize(1)"><i class="fas fa-plus" /></button>
          </div>
          <hr :class="$style.rule">
          <button :class="$style.item" @click="resetRail(); closePopup()"><i class="fas fa-undo" />Reset toolbar position and size</button>
        </div>

        <!-- right-click menu -->
        <div v-if="popup?.kind === 'menu' && menuTab" ref="popupEl" data-w-popup :class="$style.menu" :style="popupStyle" @contextmenu.prevent>
          <div :class="$style.head">{{ menuTab.name }}</div>
          <button :class="$style.item" @click="toggle(menuTab); closePopup()">
            <i class="fas" :class="menuTab.open ? 'fa-eye-slash' : 'fa-eye'" />{{ menuTab.open ? 'Close window' : 'Open' }}
          </button>
          <button :class="$style.item" @click="togglePin(menuTab); closePopup()">
            <i class="fas fa-thumbtack" />{{ menuTab.pinned ? 'Unpin from the toolbar' : 'Pin to the toolbar' }}
          </button>
          <template v-if="menuTab.pinned && !menuTab.iconOnly">
            <button :class="$style.item" :disabled="!canShift(menuTab, -1)" @click="shift(menuTab, -1)"><i class="fas" :class="flat ? 'fa-chevron-left' : 'fa-chevron-up'" />{{ flat ? 'Move left' : 'Move up' }}</button>
            <button :class="$style.item" :disabled="!canShift(menuTab, 1)" @click="shift(menuTab, 1)"><i class="fas" :class="flat ? 'fa-chevron-right' : 'fa-chevron-down'" />{{ flat ? 'Move right' : 'Move down' }}</button>
          </template>
          <hr :class="$style.rule">
          <button v-if="menuTab.hasAnchor" :class="$style.item" @click="resetPosition(menuTab); closePopup()">
            <i class="fas fa-undo" />Reset window position
          </button>
          <div v-if="renaming" :class="$style.renameRow">
            <input class="w-input" ref="renameInput" v-model="renameValue" :class="$style.input" placeholder="Tool name"
              @keydown.enter="commitRename" @keydown.esc="closePopup">
            <button :class="$style.iconBtn" title="Save" @click="commitRename"><i class="fas fa-check" /></button>
          </div>
          <button v-else-if="!menuTab.iconOnly" :class="$style.item" @click="startRename"><i class="fas fa-pen" />Rename</button>
          <template v-if="menuTab.removable">
            <hr :class="$style.rule">
            <button v-if="menuTab.copies > 1" :class="[$style.item, $style.danger]" @click="removeCopies(menuTab)">
              <i class="fas fa-clone" />Remove extra copies ({{ menuTab.copies - 1 }})
            </button>
            <button :class="[$style.item, $style.danger]" @click="removeTab(menuTab)">
              <i class="fas fa-trash" />Remove from overlay
            </button>
          </template>
        </div>

      </div>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { popupAnchor } from '../ui/window-anchor'
import { computed, defineAsyncComponent, inject, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { registry } from '@/web/overlay/widget-registry'
import { AppConfig, pushHostConfig, saveConfigQuietly } from '@/web/Config'
import { appIconUrl } from '../ui/app-icon'
import { MODULES, ensureWokeConfig, isHiddenByGame, isRetiredWidgetType, isWidgetTypeOn, setModuleOn } from '@/web/woke/modules'
import { useI18n } from '@/web/i18n'
import ToolIcon from './ToolIcon.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import { MAX_UI_SIZE, MIN_UI_SIZE, nudgeUiSize, uiSize } from '../ui/ui-size'
import { ICON_TOOL_NAMES, moduleSettingsPage, RAIL_DEFAULT_SIZE, RAIL_SIZES, RAIL_ZOOM, movePin, railAnchor, railDropEdge, stepRailSize, artFor, findTools, iconFor, groupByModule, launcherEntries, migrateToRail, parseWidgetTitle, pickStarterPins, toolDescription } from './tools'
import { otherToolNames } from './tool-names'
import { loadAllIcons, namesOwnIcon } from './all-icons'
import { pastedItemText } from '../search/pasted-item'
import type { LauncherEntry, LauncherState, RailSize, TabBarConfig } from './tools'
import { WIcon, WKbd, WPrice, ninjaIcon, WOKE_LOOKS, uiArt, toast, vItemTip } from '../ui'
import { holdPricesForSearch, useSearchSnapshot } from '../market/price-index'
import { groupKey, groupTip, rarityClass, searchPrices } from '../search/search'
import { SEARCH_TYPE, searchRequest } from '../search/widget'
import { keyUsed, peekKey } from '../shared/key-peek'
import { usePriceText } from '../shared/price'
import { markNewsSeen, newsFor, seenNewsIds } from './news'
import { MainProcess } from '@/web/background/IPC'
import { personalOn } from '../personal'
import { openSettingsPage } from '../dock/dock'
import { nativeDock } from '../dock/native'
import { toolHotkeysFor } from '../hotkey-defs'
import { hotkeyOf } from '../shared/hotkey-def'
import { activeGame } from '../game'

// First-run help, shown once per install: kept out of the startup JS (perf budget).
const RailWelcome = defineAsyncComponent(() => import('./RailWelcome.vue'))

const props = defineProps<{ config: TabBarConfig }>()
const emit = defineEmits<{ (e: 'paste', text: string, from: DOMRect): void }>()

const wm = inject<WidgetManager>('wm')!
const { t } = useI18n()
const markUrl = computed(() => appIconUrl(AppConfig().appIcon))

interface Tab {
  wmId: number
  wmType: string
  name: string
  icon: string
  art: string | null
  iconOnly: boolean
  open: boolean
  pinned: boolean
  copies: number
  removable: boolean
  hasAnchor: boolean
  // The key that opens it, as set in Settings (null: none).
  hotkey: string | null
}

// The key that opens a tool's window from the game (opensWindow in hotkey-defs.ts).
// Only keys that open the window itself: Map mods' key checks a map, the Drop
// counter's counts a drop, the scans scan, so their tips show no key.
function openKeyOf (w: Widget): string | null {
  const def = toolHotkeysFor(w.wmType)?.keys.find(d => d.opensWindow)
  return (def && hotkeyOf(def, w)) || null
}

function typeName (wmType: string): string {
  const spec = registry.widgets.find(w => w.widget.type === wmType)?.widget
  return spec?.trNameKey ? t(spec.trNameKey) : wmType
}

const listed = computed(() => wm.widgets.value.filter(w =>
  !w.wmFlags.includes('menu::skip') && isWidgetTypeOn(AppConfig(), w.wmType)))

// All tools, even switched-off ones: their pins just don't show until they're on.
migrateToRail(props.config, wm.widgets.value.filter(w => !w.wmFlags.includes('menu::skip')))

const ownIcons = computed(() => namesOwnIcon(listed.value.map(w => parseWidgetTitle(w.wmTitle).icon)))
watch(ownIcons, (own) => { if (own) loadAllIcons().catch(() => {}) }, { immediate: true })

const tabs = computed<Tab[]>(() => {
  const counts = new Map<string, number>()
  for (const w of listed.value) counts.set(w.wmType, (counts.get(w.wmType) ?? 0) + 1)
  const pinned = props.config.pinned ?? []
  return listed.value.map(w => {
    const parsed = parseWidgetTitle(w.wmTitle)
    const custom = props.config.labels?.[w.wmId]
    const title = custom || parsed.title
    return {
      wmId: w.wmId,
      wmType: w.wmType,
      name: title || ICON_TOOL_NAMES[w.wmType] || typeName(w.wmType) || `#${w.wmId}`,
      icon: parsed.icon ?? iconFor(w.wmType),
      art: artFor(w.wmType),
      iconOnly: !title && !!parsed.icon,
      open: w.wmWants === 'show',
      pinned: pinned.includes(w.wmId),
      copies: counts.get(w.wmType)!,
      removable: w.wmType !== 'settings',
      hasAnchor: 'anchor' in w,
      hotkey: openKeyOf(w)
    }
  })
})

// Which side of the screen the rail is on decides where things open from it.
const onRight = computed(() => {
  const { pos, x } = props.config.anchor
  return pos.endsWith('r') ? x > 50 : x >= 50
})
const atEdge = computed(() => props.config.anchor.pos.endsWith('l') && props.config.anchor.x <= 0)
const flat = computed(() => props.config.railFlat === true)
const railZoom = computed(() => RAIL_ZOOM[props.config.railSize ?? RAIL_DEFAULT_SIZE])

// Keep every icon reachable: it scrolls instead of running off the screen.
const railStyle = computed(() => {
  const { pos, x, y } = props.config.anchor
  // CSS zoom multiplies vh and vw too.
  const zoom = railZoom.value
  if (flat.value) {
    const room = pos.endsWith('l') ? 100 - x : pos.endsWith('r') ? x : 2 * Math.min(x, 100 - x)
    return { zoom, maxWidth: `max(calc(${room / zoom}vw - ${8 / zoom}px), 240px)` }
  }
  const room = pos.startsWith('t') ? 100 - y : pos.startsWith('b') ? y : 2 * Math.min(y, 100 - y)
  return { zoom, maxHeight: `max(calc(${room / zoom}vh - ${8 / zoom}px), 240px)` }
})

const pinnedTabs = computed(() => {
  const byId = new Map(tabs.value.map(tab => [tab.wmId, tab]))
  return (props.config.pinned ?? []).map(id => byId.get(id)).filter((x): x is Tab => !!x)
})
const fixedTabs = computed(() => pinnedTabs.value.filter(tab => tab.iconOnly))
const pinTabs = computed(() => pinnedTabs.value.filter(tab => !tab.iconOnly))
const openUnpinned = computed(() => tabs.value.filter(tab => !tab.pinned && tab.open))

// ---- Starter pins (a fresh install) ----
// Picked once, when the first-run help starts, from the tools that are on.
watch(() => AppConfig().woke?.welcome?.due, due => {
  if (!due || props.config.starterPins != null) return
  props.config.starterPins = pickStarterPins(type => isWidgetTypeOn(AppConfig(), type))
  // A type a fresh config already places (Regex library) is pinned right away.
  pinPlacedStarters()
}, { immediate: true })
const starterTabs = computed(() => (props.config.starterPins ?? [])
  .filter(type => isWidgetTypeOn(AppConfig(), type) && !AppConfig().widgets.some(w => w.wmType === type))
  .map(type => ({ wmType: type, name: typeName(type), icon: iconFor(type), art: artFor(type) })))
// Placed by any path (its icon, the launcher, search): it becomes a real pin.
watch(() => tabs.value.map(tab => tab.wmId).join(), () => { pinPlacedStarters() })
function pinPlacedStarters () {
  const starters = props.config.starterPins
  if (!starters?.length) return
  for (const type of starters) {
    const tab = tabs.value.find(t => t.wmType === type)
    if (!tab) continue
    if (!tab.pinned) props.config.pinned = [...(props.config.pinned ?? []), tab.wmId]
    props.config.starterPins = props.config.starterPins!.filter(x => x !== type)
  }
}
function openStarter (wmType: string) {
  hideTip()
  placeAndOpen(wmType)
}

function toggle (tab: Tab) {
  hideTip()
  // The old item search's icon opens the search that replaced it.
  if (tab.wmType === 'item-search') {
    openSearch('')
    return
  }
  if (tab.open) wm.hide(tab.wmId)
  else {
    wm.show(tab.wmId)
    const w = wm.widgets.value.find(x => x.wmId === tab.wmId)
    if (w) peekKey(w as unknown as Parameters<typeof peekKey>[0])
  }
}
// A tool that opens while the overlay isn't up came from its key in the game:
// its "Next time" peek has done its job.
watch(() => wm.widgets.value.filter(w => w.wmWants === 'show').map(w => w.wmType), (now, before) => {
  for (const t of now) if (!before?.includes(t)) keyUsed(t, !wm.active.value)
})

// Opens it from the launcher, whatever state it's in.
function toggleOpen (tab: Tab) {
  if (tab.wmType === 'item-search') openSearch('')
  else wm.show(tab.wmId)
}

function togglePin (tab: Tab) {
  const pinned = props.config.pinned ?? []
  props.config.pinned = tab.pinned ? pinned.filter(id => id !== tab.wmId) : [...pinned, tab.wmId]
}
function canShift (tab: Tab, dir: -1 | 1) {
  const i = pinTabs.value.findIndex(x => x.wmId === tab.wmId)
  return i >= 0 && i + dir >= 0 && i + dir < pinTabs.value.length
}
function shift (tab: Tab, dir: -1 | 1) {
  if (!canShift(tab, dir)) return
  // Swap with the neighbour shown on the rail, inside the full pinned list:
  // pins of switched-off modules (not shown) must survive the move.
  const shown = pinTabs.value.map(x => x.wmId)
  const other = shown[shown.indexOf(tab.wmId) + dir]
  const ids = [...(props.config.pinned ?? [])]
  const a = ids.indexOf(tab.wmId)
  const b = ids.indexOf(other)
  if (a < 0 || b < 0) return
  ;[ids[a], ids[b]] = [ids[b], ids[a]]
  props.config.pinned = ids
}

function resetPosition (tab: Tab) {
  const w = wm.widgets.value.find(x => x.wmId === tab.wmId) as (Widget & { anchor?: Anchor }) | undefined
  if (w?.anchor) w.anchor = popupAnchor()
  toggleOpen(tab)
}

function forget (wmId: number) {
  props.config.pinned = (props.config.pinned ?? []).filter(id => id !== wmId)
  setLabel(wmId, '')
  wm.remove(wmId)
}
// No "are you sure": remove now, offer Undo, in the same words as the
// window's own delete button (P9).
function forgetWithUndo (wmIds: number[], text: string) {
  // Each one with its place on the rail and its label, so Undo puts back only
  // these and keeps whatever changed on the rail since.
  const gone = wm.widgets.value.filter(w => wmIds.includes(w.wmId)).map(config => ({
    config,
    pin: (props.config.pinned ?? []).indexOf(config.wmId),
    label: props.config.labels?.[config.wmId] ?? ''
  }))
  for (const id of wmIds) forget(id)
  toast(text, {
    ms: 10000,
    undo: () => {
      for (const g of [...gone].sort((a, b) => a.pin - b.pin)) {
        // Its id went to a new window meanwhile: it comes back under a fresh one.
        if (wm.widgets.value.some(w => w.wmId === g.config.wmId)) {
          g.config.wmId = Math.max(0, ...wm.widgets.value.map(w => w.wmId)) + 1
        }
        wm.widgets.value.push(g.config)
        if (g.pin >= 0) {
          const pinned = [...(props.config.pinned ?? [])]
          pinned.splice(Math.min(g.pin, pinned.length), 0, g.config.wmId)
          props.config.pinned = pinned
        }
        if (g.label) setLabel(g.config.wmId, g.label)
      }
    }
  })
}
function removeTab (tab: Tab) {
  forgetWithUndo([tab.wmId], `${tab.name} deleted`)
  closePopup()
}
function removeCopies (tab: Tab) {
  const extra = listed.value.filter(w => w.wmType === tab.wmType && w.wmId !== tab.wmId).map(w => w.wmId)
  forgetWithUndo(extra, extra.length === 1 ? `${tab.name} copy deleted` : `${extra.length} ${tab.name} copies deleted`)
  closePopup()
}

const renaming = ref(false)
const renameValue = ref('')
const renameInput = ref<HTMLInputElement>()
function startRename () {
  renaming.value = true
  renameValue.value = menuTab.value?.name ?? ''
  nextTick(() => renameInput.value?.select())
}
function commitRename () {
  const tab = menuTab.value
  if (tab) setLabel(tab.wmId, renameValue.value.trim())
  closePopup()
}
function setLabel (wmId: number, label: string) {
  const labels = Object.fromEntries(Object.entries(props.config.labels ?? {})
    .filter(([id]) => Number(id) !== wmId))
  if (label) labels[wmId] = label
  props.config.labels = labels
}

// Names on hover. Drawn on body so a window can't cover them.
const railEl = ref<HTMLElement | null>(null)
// A tool's own key shows beside its name (shell polish pick 3).
const tip = ref<{ text: string, open: boolean, keys: string | null, x: number, y: number, left: boolean } | null>(null)
const TIP_ROOM = 100
function showTip (text: string, open: boolean, e: MouseEvent, keys: string | null = null) {
  const r = (e.currentTarget as HTMLElement).getBoundingClientRect()
  const rail = railEl.value?.getBoundingClientRect() ?? r
  if (flat.value) {
    const below = rail.top < window.innerHeight / 2
    // It's centred on the icon: keep it off the screen's edges.
    const x = Math.max(TIP_ROOM, Math.min(window.innerWidth - TIP_ROOM, r.left + r.width / 2))
    tip.value = { text, open, keys, left: !below, x, y: below ? rail.bottom + 18 : rail.top - 18 }
    return
  }
  tip.value = {
    text,
    open,
    keys,
    left: onRight.value,
    x: onRight.value ? rail.left - 6 : rail.right + 6,
    y: r.top + r.height / 2
  }
}
function hideTip () { tip.value = null }

// popups
// y: where the popup's top goes when it opens downward; above: where its
// bottom goes when there is no room below and it opens upward instead.
type PopupKind = 'menu' | 'launcher' | 'layout'
const POPUP_WIDTH: Record<PopupKind, number> = { menu: 240, launcher: 1360, layout: 240 }
// w: a narrower width when the screen has less room beside the rail than the launcher wants.
const popup = ref<{ kind: PopupKind, x: number, y: number, above: number, up?: boolean, wmId?: number, w?: number } | null>(null)
const popupEl = ref<HTMLElement | null>(null)
const menuTab = computed(() => tabs.value.find(tab => tab.wmId === popup.value?.wmId))
const popupStyle = computed(() => {
  if (!popup.value) return {}
  const w = popup.value.w ?? POPUP_WIDTH[popup.value.kind]
  const x = Math.min(popup.value.x, window.innerWidth - w - 4)
  const left = `${Math.max(4, x)}px`
  const width = popup.value.w != null ? { width: `${w}px` } : {}
  return popup.value.up
    ? { left, ...width, bottom: `${window.innerHeight - popup.value.above}px`, maxHeight: `${popup.value.above - 4}px`, overflowY: 'auto' as const }
    : { left, ...width, top: `${popup.value.y}px`, maxHeight: `calc(100vh - ${popup.value.y + 4}px)`, overflowY: 'auto' as const }
})
// Flip upward when the popup would run off the bottom of the screen and
// there is more room above the click than below it.
function placePopup () {
  nextTick(() => {
    const p = popup.value
    const el = popupEl.value
    if (!p || !el) return
    const h = el.getBoundingClientRect().height
    const roomBelow = window.innerHeight - p.y - 4
    if (h > roomBelow && p.above > roomBelow) p.up = true
  })
}
function openMenu (tab: Tab, e: MouseEvent) {
  hideTip()
  renaming.value = false
  popup.value = { kind: 'menu', x: e.clientX, y: e.clientY, above: e.clientY, wmId: tab.wmId }
  placePopup()
}
// Beside the rail, on whichever side of it faces the screen.
function openBesideRail (kind: 'launcher' | 'layout') {
  hideTip()
  const r = railEl.value!.getBoundingClientRect()
  popup.value = flat.value
    ? { kind, x: r.left, y: r.bottom + 4, above: r.top - 4 }
    : { kind, ...besideRail(r, POPUP_WIDTH[kind]), y: r.top, above: r.bottom }
  placePopup()
  if (kind !== 'launcher') return
  loadPageNames()
  query.value = ''
  nextTick(() => searchInput.value?.focus())
}
function clearLauncher () {
  query.value = ''
  searchInput.value?.focus()
}
function openLayout () { openBesideRail('layout') }
// The side facing the screen, unless only the other side has room. When neither
// fits the full width, the roomier side and a narrower popup: never over the rail.
function besideRail (r: DOMRect, want: number): { x: number, w?: number } {
  const roomRight = window.innerWidth - r.right - 8
  const roomLeft = r.left - 8
  const preferRight = !onRight.value
  const fits = (onRightSide: boolean) => (onRightSide ? roomRight : roomLeft) >= want
  const right = fits(preferRight) ? preferRight
    : fits(!preferRight) ? !preferRight
      : roomRight >= roomLeft
  const room = right ? roomRight : roomLeft
  const w = room < want ? Math.max(room, 240) : undefined
  const width = w ?? want
  return { x: right ? r.right + 4 : r.left - 4 - width, w }
}

// ---- arranging the rail ----
// Where the buff row ends: lying along the top, the rail sits just under it.
const BELOW_BUFFS = railAnchor().y

// Lays out the rail's new shape and puts it where asked, kept on screen. How long
// the rail can be depends on where it's anchored, so it's measured from the start
// of the screen before it's placed. Before the next paint, so nothing flickers.
function reshape (change: () => void, place: { x: number, y: number, right: boolean, bottom: boolean }) {
  const c = props.config
  change()
  const w = window.innerWidth
  const h = window.innerHeight
  c.anchor = { pos: 'tl', x: flat.value ? 0 : place.x, y: flat.value ? place.y : 0 }
  nextTick(() => {
    const n = railEl.value?.getBoundingClientRect()
    if (!n) return
    const x = Math.min(place.x / 100 * w, w - n.width)
    const y = Math.min(place.y / 100 * h, h - n.height)
    c.anchor = {
      pos: 'tl',
      x: Math.max(0, place.right ? w - n.width : x) / w * 100,
      y: Math.max(0, place.bottom ? h - n.height : y) / h * 100
    }
    // Open popups sit beside the old shape.
    if (popup.value?.kind === 'layout') nextTick(openLayout)
  })
}

// Keeps its top-left corner unless told otherwise.
function setFlat (on: boolean, place: { x?: number, y?: number, right?: boolean, bottom?: boolean } = {}) {
  const r = railEl.value?.getBoundingClientRect()
  if (!r) return
  reshape(() => { props.config.railFlat = on }, {
    x: place.x ?? r.left / window.innerWidth * 100,
    y: place.y ?? r.top / window.innerHeight * 100,
    right: place.right === true,
    bottom: place.bottom === true
  })
}

// A rail against the right or bottom edge stays against it.
function setSize (size: RailSize) {
  const r = railEl.value?.getBoundingClientRect()
  if (!r || size === (props.config.railSize ?? RAIL_DEFAULT_SIZE)) return
  reshape(() => { props.config.railSize = size }, {
    x: r.left / window.innerWidth * 100,
    y: r.top / window.innerHeight * 100,
    right: r.left > window.innerWidth / 2 && r.right >= window.innerWidth - 2,
    bottom: r.top > window.innerHeight / 2 && r.bottom >= window.innerHeight - 2
  })
}

function resetRail () {
  const c = props.config
  c.railFlat = undefined
  c.railSize = undefined
  c.anchor = railAnchor()
}

function onRailWheel (e: WheelEvent) {
  if (e.ctrlKey) {
    e.preventDefault()
    setSize(stepRailSize(props.config.railSize, e.deltaY < 0 ? 1 : -1))
  } else if (flat.value && railEl.value) {
    // Scrolling reads as along the row.
    railEl.value.scrollLeft += e.deltaY
  }
}

// The rail itself is dragged by its widget. Dropped against an edge, it turns to
// lie along that edge. This runs before the widget's own mouseup.
function watchRailDrop (start: MouseEvent) {
  if (start.button !== 0 || (start.target as Element).closest('button')) return
  // Choosing an anchor corner in the widget's Move mode isn't a drag of the rail.
  if (railEl.value?.closest('.opacity-75')) return
  // The widget's drag ends on blur as well: a later mouseup isn't this drop.
  const off = () => {
    document.removeEventListener('mouseup', onUp)
    window.removeEventListener('blur', off)
  }
  const onUp = (e: MouseEvent) => {
    off()
    if (Math.hypot(e.clientX - start.clientX, e.clientY - start.clientY) < DRAG_PX) return
    const edge = railDropEdge(e.clientX, e.clientY, window.innerWidth, window.innerHeight)
    if (!edge) return
    const wantFlat = edge === 'top' || edge === 'bottom'
    if (wantFlat === flat.value) return
    if (edge === 'top') setFlat(true, { y: BELOW_BUFFS })
    else if (edge === 'bottom') setFlat(true, { bottom: true })
    else if (edge === 'left') setFlat(false, { x: 0, y: BELOW_BUFFS })
    else setFlat(false, { y: BELOW_BUFFS, right: true })
  }
  document.addEventListener('mouseup', onUp)
  window.addEventListener('blur', off)
}

// Dragging a pinned icon along the rail. A plain click still opens the tool.
const DRAG_PX = 5
const iconDrag = ref<{ id: number, active: boolean, x: number, y: number, at: number } | null>(null)
const draggedTab = computed(() => pinTabs.value.find(tab => tab.wmId === iconDrag.value?.id))
let endIconDrag: (() => void) | null = null
function startIconDrag (tab: Tab, start: MouseEvent) {
  if (start.button !== 0) return
  const onMove = (e: MouseEvent) => {
    const d = iconDrag.value
    if (!d) return
    if (!d.active && Math.hypot(e.clientX - start.clientX, e.clientY - start.clientY) < DRAG_PX) return
    d.active = true
    d.x = e.clientX
    d.y = e.clientY
    const cells = [...(railEl.value?.querySelectorAll<HTMLElement>('[data-pin]') ?? [])]
    d.at = cells.filter((el) => {
      const r = el.getBoundingClientRect()
      return flat.value ? r.left + r.width / 2 < e.clientX : r.top + r.height / 2 < e.clientY
    }).length
  }
  const stop = () => {
    document.removeEventListener('mousemove', onMove)
    document.removeEventListener('mouseup', onUp)
    window.removeEventListener('blur', onUp)
    endIconDrag = null
    iconDrag.value = null
  }
  const onUp = () => {
    const d = iconDrag.value
    stop()
    if (!d?.active) return
    props.config.pinned = movePin(props.config.pinned ?? [], pinTabs.value.map(x => x.wmId), d.id, d.at)
    // The click that ends a drag doesn't open the tool. If none follows, the
    // next real one still counts: it starts with a new press, which ends the
    // swallowing even inside the 50 ms.
    const swallow = (e: Event) => { e.stopPropagation(); e.preventDefault() }
    const done = () => {
      window.removeEventListener('click', swallow, { capture: true })
      window.removeEventListener('mousedown', done, { capture: true })
    }
    window.addEventListener('click', swallow, { capture: true, once: true })
    window.addEventListener('mousedown', done, { capture: true, once: true })
    setTimeout(done, 50)
  }
  iconDrag.value = { id: tab.wmId, active: false, x: start.clientX, y: start.clientY, at: 0 }
  endIconDrag = stop
  document.addEventListener('mousemove', onMove)
  document.addEventListener('mouseup', onUp)
  window.addEventListener('blur', onUp)
}
onBeforeUnmount(() => { endIconDrag?.() })
function openLauncher () {
  holdPricesForSearch()
  openBesideRail('launcher')
}
function closePopup () {
  popup.value = null
  renaming.value = false
}
watch(() => wm.active.value, active => {
  if (!active) {
    closePopup()
    hideTip()
  }
})

// ---- First-run help (welcome.ts) ----
const welcomeDue = computed(() => {
  // The native app draws the toolbar and its help itself.
  if (nativeDock) return false
  const w = AppConfig().woke?.welcome
  return !!w && (w.due || w.labelOpens > 0)
})

const query = ref('')
const searchInput = ref<HTMLInputElement | HTMLTextAreaElement>()

// launcher
const launcherQuery = computed(() => query.value.trim().replace(/\s+/g, ' ').toLowerCase())
// Every tool: what's placed, what isn't yet, and what's switched off.
const launcherAll = computed(() => launcherEntries(
  registry.widgets
    // Retired tools (modules.ts) and the other game's aren't offered at all, not even switched off.
    .filter(({ widget }) => widget.instances === 'multi' && widget.type !== 'stash-search' && !isRetiredWidgetType(widget.type) && !isHiddenByGame(widget.type))
    .map(({ widget }) => ({ type: widget.type, name: typeName(widget.type) })),
  tabs.value,
  wmType => !isWidgetTypeOn(AppConfig(), wmType),
  wmType => AppConfig().widgets.some(w => w.wmType === wmType && w.wmFlags.includes('menu::skip'))
).concat(personalOn.value ? [] : [NET_WORTH_OFF]))
// Net worth's code loads only once its stash reader is on, so for a player who turned it off
// the launcher lists it by hand. Turning it on asks first, in Settings.
const NET_WORTH_OFF: LauncherEntry<Tab> = {
  key: 'net-worth-off', wmType: 'woke-net-worth', name: 'Net worth', icon: 'fa-scale-balanced', art: null, state: 'off', tab: null
}
function entryHint (entry: LauncherEntry<Tab>): string | undefined {
  if (entry.key === NET_WORTH_OFF.key) return 'Off. Click for its switch in Settings (it asks first)'
  return ENTRY_HINT[entry.state]
}

// ---- What's new (news.ts) ----
const seenNews = computed(() => seenNewsIds(AppConfig().woke))
function newsOf (entry: LauncherEntry<Tab>) {
  return newsFor(entry.wmType, seenNews.value, MainProcess.version.value)
}
// Counted on what the launcher lists, so a switched-off tool still counts.
const newsCount = computed(() => new Set(launcherAll.value.map(e => newsOf(e)?.id).filter(Boolean)).size)
const hoveredNote = shallowRef<string | null>(null)
function pointAt (entry: LauncherEntry<Tab>) {
  // mouseenter then focusin on the same row: keep the note already read.
  if (hovered.value?.key === entry.key && hoveredNote.value != null) return
  hovered.value = entry
  const news = newsOf(entry)
  hoveredNote.value = news?.note ?? null
  // Only the line shown counts as read; a tool's other lines stay in the dock.
  if (news) markNewsSeen(ensureWokeConfig(AppConfig()).woke, [news.id])
}
const ENTRY_HINT: Record<LauncherState, string | undefined> = {
  placed: undefined,
  available: undefined,
  off: 'Switched off. Click to turn it on and open it.',
  dock: 'Lives in the icon row. Click for its settings.'
}
// The pages of Settings, for their names. Loaded with the first All tools (startup JS budget).
const settingsPages = shallowRef<Array<{ name: string, widgets?: string[] }>>([])
function loadPageNames () {
  import('../settings/pages').then(({ PAGES, nameOf, pageInGame }) => {
    settingsPages.value = PAGES.filter(pageInGame).map(p => ({ name: nameOf(p, activeGame.value), widgets: p.widgets }))
  }).catch(() => {})
}
const launcherFound = computed(() => {
  // Settings and search live on the rail; listed here only if taken off it,
  // so they can be put back.
  const listed = launcherAll.value.filter(entry => !(entry.tab?.iconOnly && entry.tab.pinned))
  return findTools(launcherQuery.value, listed, (entry) => {
    const names = otherToolNames(entry.wmType, settingsPages.value)
    // A label of the player's own hides the tool's name, which still finds it.
    const w = entry.tab && AppConfig().widgets.find(w => w.wmId === entry.tab!.wmId)
    return { ...names, own: [...names.own, ...[ICON_TOOL_NAMES[entry.wmType] ?? typeName(entry.wmType)].filter(n => n !== entry.wmType), ...(w ? [parseWidgetTitle(w.wmTitle).title] : [])] }
  })
})
const launcherMatches = computed(() => [...launcherFound.value.shown, ...launcherFound.value.other])
const launcherHasMatch = computed(() => launcherMatches.value.length > 0)
// One column per group, Overlay included.
const launcherColumns = computed(() => groupByModule(launcherMatches.value).map(g => [g]))
// The tool under the mouse, explained along the launcher's foot.
const hovered = shallowRef<LauncherEntry<Tab> | null>(null)
watch([query, () => popup.value?.kind, launcherMatches], () => { hovered.value = null; hoveredNote.value = null })
// Opening a tool is what the launcher is for, so it steps aside; closing one
// leaves it up for the next.
function onRowClick (tab: Tab) {
  toggle(tab)
  if (!tab.open) closePopup()
}
function activate (entry: LauncherEntry<Tab>) {
  if (entry.tab) {
    onRowClick(entry.tab)
    return
  }
  if (entry.key === NET_WORTH_OFF.key) {
    closePopup()
    // An open Settings window holds back the usual save (seen news).
    saveConfigQuietly()
    openSettingsPage(wm, 'All modules')
    return
  }
  if (entry.state === 'dock') openModuleSettings(entry.wmType)
  else {
    if (entry.state === 'off') turnOn(entry.wmType)
    placeAndOpen(entry.wmType)
  }
  closePopup()
}
function openFirstMatch () {
  if (!launcherQuery.value) return
  const rowsOf = (found: Array<LauncherEntry<Tab>>) => groupByModule(found).flatMap(g => g.items)
  const { shown, other } = launcherFound.value
  // By another name only when there's nothing by the names shown, prices included.
  const rows = shown.length || priceGroups.value.length ? rowsOf(shown) : rowsOf(other)
  // A tool that's placed beats a price. Typing "essence" to price one shouldn't
  // switch on and place the Essence scan.
  const first = priceGroups.value.length ? rows.find(row => row.tab) : rows[0]
  if (!first) {
    if (priceGroups.value.length) openSearch(priceGroups.value[0].name)
    return
  }
  if (first.tab) toggleOpen(first.tab)
  else activate(first)
  closePopup()
}
function turnOn (wmType: string) {
  const config = ensureWokeConfig(AppConfig())
  for (const m of MODULES) {
    if (m.widgetTypes.includes(wmType)) setModuleOn(config, m.id, true)
  }
}
// A dock-only tool has no window to open, so its settings are the way in.
function openModuleSettings (wmType: string) {
  const settings = wm.widgets.value.find(w => w.wmType === 'settings')
  if (!settings) return
  wm.setFlag(settings.wmId, `settings::page=${moduleSettingsPage(wmType, typeName)}`, true)
  wm.show(settings.wmId)
}
// Once it's mounted: its default hotkeys are set then, and whether a running
// module needs the game log depends on it being placed.
function afterMount (fn: () => void) {
  nextTick(() => nextTick(() => {
    fn()
    pushHostConfig()
  }))
}
// One that's already placed (a module just turned back on) comes back as it was.
function placeAndOpen (wmType: string) {
  const placed = AppConfig().widgets.find(w => w.wmType === wmType)
  if (!placed) placeNew(wmType)
  else if (placed.wmFlags.includes('menu::skip')) afterMount(() => openModuleSettings(wmType))
  else afterMount(() => wm.show(placed.wmId))
}
function placeNew (wmType: string) {
  wm.create(wmType)
  const created = wm.widgets.value.reduce((a, b) => (a.wmId > b.wmId ? a : b))
  // A window's own remove button leaves its id behind, and ids get reused.
  props.config.pinned = (props.config.pinned ?? []).filter(id => id !== created.wmId)
  setLabel(created.wmId, '')
  afterMount(() => wm.show(created.wmId))
}

// Prices for what's typed. Clicking one opens the full search on it.
const snapshot = useSearchSnapshot()
const { divine } = usePriceText(snapshot)
const priceGroups = computed(() => {
  if (popup.value?.kind !== 'launcher') return []
  return searchPrices(snapshot.value?.items ?? [], launcherQuery.value, { limit: 5 })
})
function openSearch (text: string) {
  closePopup()
  searchRequest.value = { query: text }
}

// An item pasted into the box, or anywhere in the overlay outside a text
// field, goes to the price check. Other text in the box is a search.
function sendItem (text: string, from: HTMLElement | null | undefined) {
  closePopup()
  const r = from?.getBoundingClientRect()
  // The rail is hidden while another exclusive window (a price check) is up.
  emit('paste', text, r?.width ? r : new DOMRect(onRight.value ? window.innerWidth : 0, 0, 0, 0))
}
function onBoxPaste (e: ClipboardEvent) {
  const text = pastedItemText(e.clipboardData?.getData('text/plain') ?? '')
  if (text == null) return
  e.preventDefault()
  const box = e.target as HTMLElement
  sendItem(text, box)
}
function onOverlayPaste (e: ClipboardEvent) {
  if (!wm.active.value) return
  // A price check would close Settings, which isn't what a stray paste there means.
  if (wm.widgets.value.some(w => w.wmType === 'settings' && w.wmWants === 'show')) return
  const target = e.target
  if (target instanceof Element && target.closest('input, textarea, [contenteditable]')) return
  const text = pastedItemText(e.clipboardData?.getData('text/plain') ?? '')
  if (text == null) return
  e.preventDefault()
  sendItem(text, railEl.value)
}
onMounted(() => document.addEventListener('paste', onOverlayPaste))
onBeforeUnmount(() => document.removeEventListener('paste', onOverlayPaste))

// Typing a letter or digit with the overlay open and no box in focus opens
// search with it (hidden-features audit, C2). A window that uses the key itself
// (preventDefault) keeps it: checked once every listener has run.
const NO_TYPE_SEARCH = 'input, textarea, select, [contenteditable], [role="listbox"], [role="grid"], [role="menu"], [role="tree"], [data-no-type-search]'
// Letters typed before search is up go in as one, in order: on a busy PC the
// next ones land before the first one's check has run.
let waitingKeys: KeyboardEvent[] = []
function onOverlayKey (e: KeyboardEvent) {
  if (!wm.active.value || e.ctrlKey || e.altKey || e.metaKey || e.repeat) return
  if (e.key.length !== 1 || !/[\p{L}\p{N}]/u.test(e.key)) return
  if (popup.value) return
  // Not over Settings, or an exclusive window (price check, map check, search):
  // search would replace it, and a stray flask key would lose the check.
  if (wm.widgets.value.some(w => w.wmWants === 'show' && (w.wmType === 'settings' || w.wmZorder === 'exclusive'))) return
  if (!wm.widgets.value.some(w => w.wmType === SEARCH_TYPE) || !isWidgetTypeOn(AppConfig(), SEARCH_TYPE)) return
  const t = e.target
  if (t instanceof Element && t.closest(NO_TYPE_SEARCH)) return
  waitingKeys.push(e)
  setTimeout(() => {
    const text = waitingKeys.filter(k => !k.defaultPrevented).map(k => k.key).join('')
    waitingKeys = []
    if (!text || !wm.active.value) return
    closePopup()
    searchRequest.value = { query: text, typed: true }
  })
}
onMounted(() => window.addEventListener('keydown', onOverlayKey))
onBeforeUnmount(() => window.removeEventListener('keydown', onOverlayKey))

</script>

<style module>
.contents { display: contents; }
.rail {
  display: flex;
  flex-direction: column;
  border-radius: var(--w-r-md);
  overflow-y: auto;
  scrollbar-width: none;
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
}
.rail.atEdge { border-left: 0; border-radius: 0 var(--w-r-md) var(--w-r-md) 0; }
.flat { flex-direction: row; overflow-x: auto; overflow-y: hidden; }
.ic {
  position: relative;
  flex: none;
  align-items: center;
  justify-content: center;
}
.ic.open::after {
  content: "";
  position: absolute;
  right: 1px;
  top: 6px;
  bottom: 6px;
  width: 2px;
  border-radius: var(--w-r-sm);
  background: var(--w-accent);
}
.onRight .ic.open::after { right: auto; left: 1px; }
.flat .ic.open::after { left: 6px; right: 6px; top: auto; bottom: 1px; width: auto; height: 2px; }
.dragged { opacity: 0.35; }
.ghost {
  position: fixed; z-index: 9999; transform: translate(-50%, -50%); pointer-events: none;
  color: var(--w-fg); background: var(--w-panel); border: 1px solid var(--w-accent);
}
.tools { background: var(--w-panel-3); }
.tools:hover, .toolsOn { background: color-mix(in srgb, var(--w-accent) 22%, transparent); }
.flat .grip { width: 14px; height: 32px; }
.flat .grip i { transform: rotate(90deg); }
.grip { flex: none; display: grid; place-items: center; width: 34px; height: 14px; color: var(--w-faint); font-size: var(--w-fs-xs); }
.grip:hover { color: var(--w-dim); }
.top { position: relative; flex: none; display: grid; place-items: center; width: 34px; }
.mark { width: var(--w-icon-md); height: var(--w-icon-md); margin: 3px 0 1px; pointer-events: none; }
.cfg { position: absolute; left: 0; top: 50%; transform: translateY(-50%); opacity: 0; pointer-events: none; }
.rail:hover .cfg, .cfg:focus-visible { opacity: 1; pointer-events: auto; }
.rail:hover .mark { visibility: hidden; }
.sep { flex: none; margin: 4px 0; }
/* The game look: each tool sits in a bag slot; an open one glows copper. */
:global([data-woke-art]) .rail { padding: 3px 1px; gap: 3px; align-items: center; }
/* Slots are square, the icon centred in each. */
:global([data-woke-art]) .ic { width: 34px; height: 34px; display: grid; place-items: center; }
/* Smoked slot, as on the icon row: half-strength art over a warm tint, a bronze
   line inside, a dark edge outside. */
:global([data-woke-art]) .ic {
  border-radius: 0; isolation: isolate; color: #a38d6d;
  background: rgba(24, 17, 10, 0.45); box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px rgba(168, 136, 79, 0.6);
}
:global([data-woke-art]) .ic::before {
  content: ''; position: absolute; inset: 0; z-index: -1; pointer-events: none;
  background: var(--art-slot) center / 100% 100% no-repeat; opacity: 0.5; transition: opacity 0.15s;
}
:global([data-woke-art]) .ic:hover { background: rgba(24, 17, 10, 0.45); color: #e7d3a8; }
:global([data-woke-art]) .ic:hover::before, :global([data-woke-art]) .ic.open::before, :global([data-woke-art]) .toolsOn::before { opacity: 0.75; }
:global([data-woke-art]) .ic.open,
:global([data-woke-art]) .toolsOn { background: rgba(24, 17, 10, 0.45); box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px #a8834c, inset 0 0 12px rgba(214, 160, 80, 0.45); color: #fff3d6; }
:global([data-woke-art]) .ic.open::after { display: none; }
:global([data-woke-art]) .tools { color: #e3c48d; }
:global([data-woke-art]) .top .ic, :global([data-woke-art]) .cfg { background: none; box-shadow: none; }
:global([data-woke-art]) .top .ic::before, :global([data-woke-art]) .cfg::before { display: none; }
/* The slot's own edge is a box-shadow, so drag markers and the ghost restate theirs on top. */
:global([data-woke-art]) .dropBefore { box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px rgba(168, 136, 79, 0.6), 0 -3px 0 var(--w-accent); }
:global([data-woke-art]) .dropAfter { box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px rgba(168, 136, 79, 0.6), 0 3px 0 var(--w-accent); }
:global([data-woke-art]) .flat .dropBefore { box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px rgba(168, 136, 79, 0.6), -3px 0 0 var(--w-accent); }
:global([data-woke-art]) .flat .dropAfter { box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px rgba(168, 136, 79, 0.6), 3px 0 0 var(--w-accent); }
:global([data-woke-art]) .ghost { box-shadow: var(--w-shadow); }
:global([data-woke-art]) .sep { width: 26px; height: 2px; background: #3d3121; box-shadow: 0 1px 0 #000; }
:global([data-woke-art]) .flat .sep { width: 2px; height: 26px; }
.flat .sep { margin: 0 4px; }

.tip {
  position: fixed;
  z-index: 9999;
  display: flex;
  align-items: center;
  gap: var(--w-s2);
  padding: 4px 10px;
  transform: translateY(-50%);
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-line-strong);
  background: var(--w-tip-bg);
  color: var(--w-fg);
  font-family: var(--w-head);
  font-size: var(--w-fs-lg);
  letter-spacing: var(--w-head-track);
  white-space: nowrap;
  pointer-events: none;
}
.tipLeft { transform: translate(-100%, -50%); }
/* Open: a lit dot before the name, not a word. */
.tipOpen { flex: none; width: 6px; height: 6px; border-radius: 50%; background: var(--w-accent); box-shadow: 0 0 4px var(--w-accent); }
.tipKey { font-family: var(--w-num); letter-spacing: 0; }

.dup {
  font: var(--w-fs-xs) var(--w-num);
  color: var(--w-down);
  border: 1px solid color-mix(in srgb, var(--w-down) 45%, transparent);
  border-radius: var(--w-r-sm);
  padding: 0 3px;
  letter-spacing: 0;
}
.iconBtn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 28px;
  padding: 0 8px;
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
}
.iconBtn:hover { background: var(--w-panel-3); color: var(--w-fg); }

.backdrop { position: fixed; inset: 0; z-index: 9998; }
.menu {
  position: fixed;
  z-index: 9999;
  min-width: 220px;
  padding: 4px;
  display: flex;
  flex-direction: column;
  background: var(--w-panel);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-md);
  box-shadow: var(--w-shadow);
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
}

.launcher { box-sizing: border-box; width: 1360px; max-width: calc(100vw - 8px); padding: 10px; background: var(--w-panel-solid); }
.find {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 40px;
  flex: none;
  padding: 0 10px;
  margin-bottom: 10px;
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-line-strong);
  background: var(--w-panel-2);
  color: var(--w-dim);
}
.findInput {
  flex: 1;
  min-width: 0;
  height: 22px;
  padding: 0;
  resize: none;
  overflow: hidden;
  white-space: nowrap;
  border: 0;
  outline: 0;
  background: none;
  color: var(--w-fg);
  font: var(--w-fs-lg)/calc(22px * var(--w-text-scale, 1)) var(--w-body);
}
.findInput::placeholder { color: var(--w-dim); }
.prices { margin-bottom: 8px; padding-bottom: 6px; border-bottom: 1px solid var(--w-line); }
.priceRow { display: flex; align-items: center; gap: 9px; width: 100%; height: 32px; padding: 0 7px; border-radius: var(--w-r-sm); text-align: left; }
.priceRow:hover { background: var(--w-accent-soft); }
.priceSub { color: var(--w-dim); font-size: var(--w-fs-sm); white-space: nowrap; }
.priceNow { margin-left: auto; display: inline-flex; align-items: center; gap: 4px; }
.cols { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 4px 14px; align-items: start; }
.row {
  position: relative;
  display: flex;
  align-items: center;
  height: 42px;
  padding: 0 4px 0 7px;
  border-radius: var(--w-r-sm);
}
.row:hover { background: var(--w-accent-soft); }
.rowMain { flex: 1; min-width: 0; height: 100%; display: flex; align-items: center; gap: 9px; text-align: left; color: var(--w-fg); font-size: var(--w-fs-xl); }
/* Larger than other lists (Guy asked for big, easy-to-read rows). */
.rowMain :is(img, i) { --w-icon-md: 28px; }
.rowMain > i { color: var(--w-dim); }
.rowName { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.rowPinned .rowName { color: var(--w-accent); }
.openDot { flex: none; width: 6px; height: 6px; border-radius: 50%; background: var(--w-info); }
.pin {
  flex: none;
  display: inline-grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
  font-size: var(--w-fs-xs);
  opacity: 0;
}
.pin:hover { color: var(--w-fg); background: var(--w-panel-3); }
.pinOn, .pinOn:hover { color: var(--w-accent); }
/* An unpinned row's pin floats over the row's end, so names get the space. */
.pin:not(.pinOn) { position: absolute; right: 4px; }
.row:hover .pin:not(.pinOn) { background: var(--w-panel-solid); }
.row:hover .pin, .pinOn, .pin:focus-visible { opacity: 1; }
.foot {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-height: 30px;
  margin-top: 8px;
  padding: 8px 8px 0;
  border-top: 1px solid var(--w-line);
  color: var(--w-dim);
  font-size: var(--w-fs-lg);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.footName { flex: none; color: var(--w-accent); font-family: var(--w-caps-face); font-size: var(--w-fs-xl); }
.footText { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.newsCount {
  /* The one count badge (shell polish pick 6), as on the icon row. */
  position: absolute;
  right: -1px;
  top: -2px;
  min-width: calc(15px * var(--w-text-scale, 1));
  height: calc(15px * var(--w-text-scale, 1));
  padding: 0 3px;
  border-radius: 8px;
  font: 700 var(--w-fs-xs)/calc(13px * var(--w-text-scale, 1)) var(--w-num);
  text-align: center;
  color: var(--w-accent-fg);
  background: var(--w-gold, var(--w-accent));
  border: 1px solid #000;
  box-shadow: 0 0 0 1px var(--w-frame-hi, var(--w-accent));
  pointer-events: none;
}
.newSeal { flex: none; padding: 0 5px; font-family: var(--w-caps-face, var(--w-head)); font-size: var(--w-fs-sm); letter-spacing: 0.04em; color: var(--w-gold-hi, var(--w-accent)); background: color-mix(in srgb, var(--w-accent) 14%, transparent); border: 1px solid var(--w-frame-hi, var(--w-accent)); border-radius: var(--w-r-sm); }
.rowTag { flex: none; padding: 0 4px; font-size: var(--w-fs-sm); color: var(--w-dim); }
.rowOff .rowName, .rowOff .rowMain > * { opacity: 0.55; }

.head {
  padding: 5px 8px 3px;
  font-size: var(--w-fs-caps);
  font-weight: var(--w-caps-weight);
  color: var(--w-dim);
  letter-spacing: 0.05em;
  text-transform: var(--w-caps-case);
  font-family: var(--w-caps-face);
}
.groupHead { margin-bottom: 4px; color: var(--w-fg); font-size: var(--w-fs-xl); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
:global(:root[data-woke-art]) .groupHead { justify-content: center; min-height: 32px; padding: 0 6px; }
.item {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 28px;
  padding: 0 8px;
  border-radius: var(--w-r-sm);
  text-align: left;
  white-space: nowrap;
}
.item > i { width: 14px; text-align: center; font-size: var(--w-fs-md); color: var(--w-dim); }
.item:hover:not(:disabled) { background: var(--w-accent-soft); }
.item:disabled { color: var(--w-faint); }
.danger, .danger > i { color: var(--w-down); }
.rule { border: 0; border-top: 1px solid var(--w-line); margin: 4px 2px; }
.chipHead { padding: 5px 8px 3px; font-size: var(--w-fs-sm); color: var(--w-dim); }
.sectionHead { padding: 6px 8px 0; font-size: var(--w-fs-md); color: var(--w-fg); font-weight: 600; }
.chipKeys { margin-left: 6px; vertical-align: 1px; }
.uiSizePct { flex: 1 1 0; display: grid; place-items: center; font-size: var(--w-fs-md); color: var(--w-fg); }
.chips { display: flex; gap: 4px; padding: 0 6px 5px; }
.chipsWrap { flex-wrap: wrap; }
.chipsWrap > .chip { flex: 1 1 calc(33% - 4px); }
/* The look is .w-chip's (ui/controls.css); this only sizes it. */
.chip { flex: 1 1 0; min-width: 0; height: 26px; padding: 0 2px; justify-content: center; }
.layoutMenu { box-sizing: border-box; width: 240px; }
.tipFlat { transform: translate(-50%, -50%); }
.renameRow { display: flex; gap: 4px; padding: 2px; }
.input {
  flex: 1;
  min-width: 0;
  height: 26px;
  padding: 0 8px;
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-line-strong);
  background: var(--w-panel-2);
  color: var(--w-fg);
}
</style>
