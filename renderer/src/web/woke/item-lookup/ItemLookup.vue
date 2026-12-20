<template>
  <WPanel ref="panel" size-key="item-lookup" :title="request.item?.info.name ?? 'Bookmarks'" :scroll="false"
    width="60vw" height="88vh" max-height="none">
    <template #actions>
      <template v-if="tab !== 'bookmarks'">
        <button class="w-icon-btn" :class="{ 'w-icon-btn--on': starred }" :title="starTitle" :aria-label="starTitle" @click="toggleStar">
          <i :class="starred ? 'fas fa-star' : 'far fa-star'" />
        </button>
        <button class="w-icon-btn" :title="popOutTitle" :aria-label="popOutTitle" @click="popOut">
          <i class="fas fa-external-link-alt" />
        </button>
      </template>
      <button class="w-icon-btn" title="Back to game" aria-label="Back to game" @click="close">
        <i class="fas fa-times" />
      </button>
    </template>
    <template #tabs>
      <div data-lookup-tabs>
        <WTabs :model-value="tab" :options="tabOptions" badges @update:model-value="selectTab($event as PanelTab)" />
      </div>
    </template>
    <div v-show="tab !== 'bookmarks'" class="relative w-full h-full">
      <!-- Tabs load when first opened and keep their place when you flip between them. -->
      <webview v-for="t in opened" :key="t" v-show="t === tab" :ref="(el: unknown) => setView(t, el)" :src="urls[t]"
        class="pointer-events-auto w-full h-full flex" width="100%" height="100%" />
      <span v-if="isLoading(load)" :class="$style.loadBar" data-lookup-loading aria-hidden="true" />
      <div v-if="showPlaceholder(load)" :class="$style.cover" data-lookup-placeholder>
        <WSkeleton :rows="1" :value="false" :class="$style.heading" />
        <WSkeleton :rows="6" :value="false" />
      </div>
      <div v-else-if="isFailed(load)" :class="$style.cover" class="pointer-events-auto" data-lookup-failed>
        <WEmpty :icon="TAB_GLYPHS[tab]">
          <span :class="$style.failHead">{{ siteName }} didn't load</span>
          <template #actions>
            <WButton variant="primary" size="sm" icon="fas fa-redo" data-lookup-retry @click="retry">Try again</WButton>
            <WButton size="sm" icon="fas fa-external-link-alt" @click="popOut">Open in your browser</WButton>
          </template>
        </WEmpty>
      </div>
    </div>
    <div v-show="tab === 'bookmarks'" class="pointer-events-auto w-full h-full flex flex-col min-h-0">
      <div v-if="bookmarks.length" style="padding: 8px var(--w-pad);">
        <WSearchField v-model="filter" things="bookmarks" />
      </div>
      <div class="w-scroll flex-1 min-h-0">
        <WListItem v-for="b in shown" :key="b.id" :active="tab === 'bookmarks' && pageId === b.id" @select="openBookmark(b)">
          <span class="w-trunc">{{ b.name }}</span>
          <template #sub>{{ b.url }}</template>
          <template #actions>
            <button class="w-icon-btn" title="Open in your browser" aria-label="Open in your browser" @click="openExternal(b.url)">
              <i class="fas fa-external-link-alt" />
            </button>
            <button class="w-icon-btn" title="Remove" aria-label="Remove" @click="remove(b)">
              <i class="fas fa-trash" />
            </button>
          </template>
        </WListItem>
        <WNoMatch v-if="bookmarks.length && !shown.length" :query="filter" @clear="filter = ''" />
        <WEmpty v-else-if="!bookmarks.length" icon="far fa-star">
          No bookmarks yet. Press the star on a page to save it here.
        </WEmpty>
      </div>
    </div>
    <template #footer>
      <span v-if="activeKey" :class="$style.hint"><WKbd :keys="activeKey" />Your browser</span>
      <span :class="$style.hint"><WKbd keys="Esc" />Back to game</span>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, shallowRef } from 'vue'
import { Host, MainProcess } from '@/web/background/IPC'
import { AppConfig } from '@/web/Config'
import type { ItemCheckWidget } from '@/web/item-check/widget'
import { WButton, WEmpty, WKbd, WListItem, WPanel, WSkeleton, WTabs, toast } from '../ui'
import WSearchField from '../ui/WSearchField.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import {
  POP_OUT_GUARD_MS, TAB_GLYPHS, TAB_LABELS, isWebUrl, lookupKeyAction, lookupTabs, lookupUrl, matchBookmarks, panelKey, popOutUrl, toggleBookmark
} from './lookup'
import type { Bookmark, LookupKeys, LookupRequest, PanelTab } from './lookup'
import { IDLE_LOAD, isFailed, isLoading, nextLoad, showPlaceholder } from './load-state'
import type { LoadEvent, LoadState } from './load-state'

const props = defineProps<{
  request: LookupRequest
}>()
const emit = defineEmits<{ (e: 'close'): void }>()

type ViewEl = HTMLElement & { src: string, getURL?: () => string, getTitle?: () => string, reload?: () => void }

const tab = shallowRef<PanelTab>(props.request.tab)
const opened = shallowRef<PanelTab[]>(props.request.tab === 'bookmarks' ? [] : [props.request.tab])
const views = new Map<PanelTab, ViewEl>()
const wired = new WeakSet<ViewEl>()
const currentUrls = shallowRef<Partial<Record<PanelTab, string>>>({})
let lastJumpAt = performance.now()
const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
const filter = shallowRef('')
const page = shallowRef<Bookmark | null>(null)
const pageId = computed(() => page.value?.id)
// Each opened tab's load: the bar, the grey bars and the failure card.
const loads = shallowRef<Partial<Record<PanelTab, LoadState>>>({})
const load = computed(() => loads.value[tab.value] ?? IDLE_LOAD)
function onLoad (t: PanelTab, e: LoadEvent) {
  const was = loads.value[t] ?? IDLE_LOAD
  const now = nextLoad(was, e)
  if (now !== was) loads.value = { ...loads.value, [t]: now }
}

// A webview throws if asked before it has attached.
function viewUrl (t: PanelTab) {
  try { return views.get(t)?.getURL?.() } catch { return undefined }
}
function viewTitle (t: PanelTab) {
  try { return views.get(t)?.getTitle?.() } catch { return undefined }
}

function setView (t: PanelTab, el: unknown) {
  if (!el) {
    views.delete(t)
    return
  }
  const view = el as ViewEl
  views.set(t, view)
  // An inline ref runs again on every render.
  if (wired.has(view)) return
  wired.add(view)
  const note = () => {
    currentUrls.value = { ...currentUrls.value, [t]: viewUrl(t) }
  }
  view.addEventListener('did-navigate', note)
  view.addEventListener('did-navigate-in-page', note)
  view.addEventListener('did-start-loading', () => onLoad(t, { type: 'start' }))
  view.addEventListener('did-stop-loading', () => onLoad(t, { type: 'stop' }))
  view.addEventListener('did-finish-load', () => onLoad(t, { type: 'finish' }))
  view.addEventListener('dom-ready', () => onLoad(t, { type: 'ready' }))
  view.addEventListener('did-fail-load', (e) => {
    const { errorCode, isMainFrame } = e as Event & { errorCode: number, isMainFrame: boolean }
    onLoad(t, { type: 'fail', errorCode, isMainFrame })
  })
}

const widget = computed(() => AppConfig('item-check') as ItemCheckWidget)
const bookmarks = computed(() => widget.value.bookmarks)
const shown = computed(() => matchBookmarks(bookmarks.value, filter.value))

const keys = computed<LookupKeys>(() => ({
  wiki: panelKey(widget.value.wikiKey),
  poedb: panelKey(widget.value.poedbKey),
  coe: panelKey(widget.value.craftOfExileKey),
  bookmarks: panelKey(widget.value.bookmarksKey)
}))
const activeKey = computed(() => tab.value === 'bookmarks' || tab.value === 'page' ? null : keys.value[tab.value])
const popOutTitle = computed(() => activeKey.value ? `Open in your browser (${activeKey.value})` : 'Open in your browser')

const itemTabs = computed(() => lookupTabs(props.request.item, props.request.tab))
// Each tab has its site glyph and its hotkey as a key cap beside its name (an
// unset key, as on a fresh profile but the wiki's, shows none). The badge is
// left for a real count: the number of bookmarks.
const keyTitle = (key: string | null) => key ? `Key: ${key}` : undefined
const tabOptions = computed(() => [
  ...itemTabs.value.map(t => ({ value: t as PanelTab, label: TAB_LABELS[t], icon: TAB_GLYPHS[t], keys: keys.value[t], title: keyTitle(keys.value[t]) })),
  ...(page.value ? [{ value: 'page' as PanelTab, label: page.value.name, icon: TAB_GLYPHS.page }] : []),
  { value: 'bookmarks' as PanelTab, label: 'Bookmarks', icon: TAB_GLYPHS.bookmarks, keys: keys.value.bookmarks, count: bookmarks.value.length || undefined, title: keyTitle(keys.value.bookmarks) }
])

const urls = computed(() => {
  const language = AppConfig().language
  const out: Partial<Record<PanelTab, string>> = {}
  const { item } = props.request
  if (item) {
    for (const t of itemTabs.value) out[t] = lookupUrl(t, item, language)
  }
  if (page.value) out.page = page.value.url
  return out
})

const liveUrl = computed(() => currentUrls.value[tab.value] ?? urls.value[tab.value])
const starred = computed(() => bookmarks.value.some(b => b.url === liveUrl.value))
const starTitle = computed(() => starred.value ? 'Remove from bookmarks' : 'Save to bookmarks')
const siteName = computed(() => tab.value === 'page' ? (page.value?.name ?? 'The page') : tab.value === 'bookmarks' ? '' : TAB_LABELS[tab.value])

function selectTab (t: PanelTab) {
  if (t !== 'bookmarks' && !opened.value.includes(t)) opened.value = [...opened.value, t]
  tab.value = t
}

function toggleStar () {
  const url = viewUrl(tab.value) || urls.value[tab.value]
  widget.value.bookmarks = toggleBookmark(bookmarks.value, url, viewTitle(tab.value))
  currentUrls.value = { ...currentUrls.value, [tab.value]: url }
}

function openBookmark (b: Bookmark) {
  // The same link doesn't reload the view, so one you've browsed away from needs telling.
  const view = page.value?.id === b.id ? views.get('page') : undefined
  if (view && viewUrl('page') !== b.url) view.src = b.url
  page.value = b
  currentUrls.value = { ...currentUrls.value, page: undefined }
  selectTab('page')
}

// No "are you sure": remove now, offer Undo.
function remove (b: Bookmark) {
  const at = bookmarks.value.findIndex(o => o.id === b.id)
  widget.value.bookmarks = bookmarks.value.filter(o => o.id !== b.id)
  toast(`Removed "${b.name}"`, {
    anchor: panel.value?.el,
    undo: () => {
      const list = bookmarks.value
      if (list.some(o => o.url === b.url)) return
      widget.value.bookmarks = [...list.slice(0, at), b, ...list.slice(at)]
    }
  })
}

function openExternal (url: string) {
  if (!isWebUrl(url)) return
  window.open(url)
  emit('close')
}

function retry () {
  const view = views.get(tab.value)
  if (!view) return
  if (view.reload) {
    try { view.reload(); return } catch { /* not attached yet: set the link again below */ }
  }
  view.src = urls.value[tab.value] ?? view.src
}

function popOut () {
  const fallback = urls.value[tab.value]
  if (fallback) openExternal(popOutUrl(viewUrl(tab.value), fallback))
}

function close () {
  emit('close')
  Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
}

// With the overlay focused the game's hotkeys are off, so main passes these on.
const keyController = MainProcess.onEvent('MAIN->OVERLAY::woke-panel-key', ({ key }) => {
  const action = lookupKeyAction(key, tab.value, itemTabs.value, keys.value)
  if (!action) return
  if (action.type === 'switch') {
    selectTab(action.tab)
    lastJumpAt = performance.now()
  } else if (performance.now() - lastJumpAt >= POP_OUT_GUARD_MS) {
    popOut()
  }
})

function sendKeys (list: string[]) {
  Host.sendEvent({ name: 'OVERLAY->MAIN::woke-panel-keys', payload: { keys: list } })
}

onMounted(() => {
  sendKeys(Object.values(keys.value).filter((k): k is string => k != null))
})
onBeforeUnmount(() => {
  keyController.abort()
  sendKeys([])
})
</script>

<style module>
/* A thin gold bar under the tabs while the page loads. */
.loadBar {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 2px;
  z-index: 2;
  overflow: hidden;
  pointer-events: none;
}
.loadBar::after {
  content: "";
  position: absolute;
  inset: 0 auto 0 0;
  width: 35%;
  background: linear-gradient(90deg, transparent, var(--w-accent), transparent);
  animation: lookupLoad 1.1s ease-in-out infinite;
}
@keyframes lookupLoad { from { transform: translateX(-100%); } to { transform: translateX(300%); } }
@media (prefers-reduced-motion: reduce) { .loadBar::after { animation: none; width: 100%; opacity: 0.7; } }
/* Over the page until it shows: grey text-shaped bars, or the failure card. */
.cover {
  position: absolute;
  inset: 0;
  z-index: 1;
  padding: var(--w-s4, 16px) var(--w-pad);
  background: var(--w-panel-solid);
}
.heading { margin-bottom: 6px; }
.heading :global(.w-row) span { height: 14px; }
.failHead { color: var(--w-fg); }
.hint { display: inline-flex; align-items: center; gap: 5px; white-space: nowrap; }
.hint + .hint { margin-left: 6px; }
</style>
