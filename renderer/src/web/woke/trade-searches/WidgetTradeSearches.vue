<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- A live search keeps running out of sight; its icon counts new results. -->
    <DockItem :menu="dockMenu" :wake="unseen" ref="dockRef" id="trade-live" icon="fas fa-bolt" :title="openEntry?.name || 'Live search'" :show="liveOpen"
      :badge="unseen || null" :tone="unseen ? 'down' : 'accent'" :led="liveOpen ? 'on' : null" :wm-id="config.wmId"
      card-width="20rem" @open-change="onCard">
      <template #card>
        <!-- ts-live: counts as a gold badge and a chip, new rows marked, a glyph foot. -->
        <div :class="$style.card" data-live-card>
          <div :class="$style.cardHead">
            <span v-if="unseen" :class="$style.badge" :title="`${unseen} new since you last looked`" data-live-new>{{ unseen }}</span>
            <span v-else class="w-chip" title="No new results since you last looked" data-live-new="0"><i class="fas fa-check" /> seen</span>
            <span v-if="total >= 0" class="w-chip" :title="`${total} on the page`" data-live-total><span class="w-num">{{ total }}</span> listed</span>
          </div>
          <div v-for="(r, i) in latest" :key="i" :class="$style.cardRow">
            <WIcon :src="tradeArt(r.name, false) ?? undefined" title="" />
            <span v-item-tip="itemRefFromText(r.name)" class="w-trunc">{{ r.name || 'Item' }}</span>
            <span v-if="i < unseen" :class="$style.newMark" data-live-new-row>new</span>
            <span class="w-num w-accent whitespace-nowrap ml-auto">{{ r.price }}</span>
          </div>
          <div :class="$style.cardFoot">
            <GlyphCue act="click" title="Click the icon to whisper">whisper</GlyphCue>
            <button type="button" class="w-chip" :class="{ on: config.liveAlert }" :aria-pressed="!!config.liveAlert" data-live-ping
              :title="config.liveAlert ? 'Ping on: beeps when a new result appears' : 'Ping off'" data-tip-acts="click:Switch" @click="toggleAlert">
              <i :class="config.liveAlert ? 'fas fa-bell' : 'fas fa-bell-slash'" /> ping
            </button>
          </div>
        </div>
      </template>
    </DockItem>
    <div class="flex gap-2 min-w-0 min-h-0 items-start">
      <WPanel ref="panel" :keys="LIST_KEYS" class="shrink-0" :title="config.wmTitle || 'Trade searches'" icon="exalted" width="38rem" max-height="70vh">
        <template #toolbar>
          <WSearchField v-model="filter" things="searches" placeholder="Filter every folder by name, tag…" class="grow" />
        </template>
        <template #actions>
          <WSortButton v-model="sort" :options="SORTS" />
        </template>

        <div :class="$style.split">
          <nav :class="$style.rail" aria-label="Folders">
            <button v-for="v in VIEWS" :key="v.id" type="button" :class="[$style.rl, { [$style.on]: view === v.id && !filter }]"
              @click="pickView(v.id)">
              <i :class="[v.icon, $style.ic]" /><span class="w-trunc">{{ v.label }}</span><span :class="$style.n">{{ counts[v.id] || '' }}</span>
            </button>
            <button type="button" :class="[$style.rl, $style.add]" @click="tree.startFolder('')"><i :class="['fas fa-plus', $style.ic]" />New folder</button>
          </nav>

          <div :class="$style.list">
            <div v-if="filter" class="w-faint text-xs" :class="$style.note">Searching every folder</div>
            <div v-if="tree.rows.value.length" :class="$style.head"><span>Name</span><span>Opened</span><span>Times</span></div>
            <!-- The list (shared/SavedTree): nested folders that fold, drag, Ctrl /
                 Shift picks, Alt + arrows, F2. A click opens the search here. -->
            <SavedTree v-if="drawn" ref="rowsEl" :tree="tree" list-id="trade-folders" :active-id="openId" :copy="copyLinks" :title-of="tooltip"
              :folder-icon="path => iconSrc(folderIcon(searchList, path))" @item-act="onRowAct" @item-menu="rowMenu" @folder-menu="folderMenu" @item-key="onEntryKey">
              <template #item="{ item: entry }">
                <!-- ts-art: the searched item's art, else the folder's icon, faint. -->
                <img v-if="rowArt(entry)" :src="rowArt(entry)!.src" alt="" class="w-game-icon" :class="[$style.rowArt, { [$style.ghost]: rowArt(entry)!.ghost }]" data-search-art>
                <span v-else :class="$style.rowArt" />
                <i v-if="entry.pinned" class="fas fa-thumbtack w-accent text-xs" title="Pinned" />
                <i v-if="isLiveSearch(entry.url)" class="fas fa-bolt w-accent" title="Live search" />
                <span v-item-tip="searchItem(entry)" class="w-trunc grow">{{ entry.name || entry.url }}</span>
                <!-- ts-league: the league it was saved in (the clock icon means Recently opened). -->
                <span v-if="otherLeague(entry)" class="w-chip" :class="$style.lchip" :title="`Saved in ${otherLeague(entry)}. Opens in ${league}.`" data-league-chip>{{ otherLeague(entry) }}</span>
                <WKbd v-if="config.enableHotkeys && entry.hotkeyOverlay" :keys="entry.hotkeyOverlay" />
                <span :class="$style.num">{{ ago(entry.lastOpened) || '–' }}</span>
                <span :class="$style.num">{{ entry.openCount || '' }}</span>
              </template>
              <template #actions="{ item: entry }">
                <!-- Open always on; the rest on hover (WRowActs, the same in every saved list). -->
                <WRowActs>
                  <template #hover>
                    <button type="button" class="w-icon-btn" :class="{ 'w-icon-btn--on': entry.pinned }" :title="entry.pinned ? 'Unpin' : 'Pin to the top'" data-tip-keys="P" data-row-act="pin"><i class="fas fa-thumbtack" /></button>
                    <button type="button" class="w-icon-btn" title="Rename" data-tip-keys="F2" data-row-act="rename"><i class="fas fa-pen" /></button>
                    <button type="button" class="w-icon-btn" title="Remove" data-tip-keys="Del" data-row-act="remove"><i class="fas fa-trash" /></button>
                  </template>
                  <button type="button" data-row-act="open" class="w-icon-btn" title="Open in your browser">
                    <i class="fas fa-external-link-alt" />
                  </button>
                </WRowActs>
              </template>
              <template #after-folder="{ path }">
                <div v-if="pickingIcon === path" :class="$style.icons" role="group" :aria-label="`Icon for ${path}`">
                  <button v-for="key in iconChoices" :key="key" type="button" :class="[$style.iconBtn, { [$style.on]: folderIcon(searchList, path) === key }]"
                    :title="key.slice(key.indexOf(':') + 1)" @click="setIcon(path, key)">
                    <img :src="iconSrc(key)!" class="w-game-icon" alt="" @error="(($event.target as HTMLElement).parentElement as HTMLElement).style.display = 'none'">
                  </button>
                  <button type="button" :class="$style.iconBtn" title="Plain folder" @click="setIcon(path, undefined)"><i class="fas fa-folder" /></button>
                </div>
              </template>
            </SavedTree>
            <div v-else :style="{ height: `${rowsHeight}px` }" data-rows-away />
            <WNoMatch v-if="!tree.rows.value.length && filter" :query="filter" @clear="filter = ''" />
            <WEmpty v-else-if="!tree.rows.value.length && searchList.entries.length" icon="far fa-folder-open" data-empty="view">
              Nothing here yet
              <template v-if="view !== 'all'" #actions>
                <WButton size="sm" @click="pickView('all')"><i class="fas fa-list" /> Show all</WButton>
              </template>
            </WEmpty>
            <WEmpty v-else-if="!tree.rows.value.length && !(searchList.folders ?? []).length && !seeding" :art="{ currency: 'exalted' }" data-empty="searches" title="Save one with the bookmark next to Trade in price check, or paste a trade link in Settings.">
              No saved searches
              <span :class="$style.how" title="The bookmark next to Trade in price check saves its search into a folder here">
                <i class="far fa-bookmark" /> in price check <i class="fas fa-long-arrow-alt-right" /> a folder here
              </span>
              <template #actions>
                <WButton size="sm" title="Paste a pathofexile.com/trade search link in Settings › Trade searches" @click="openSettingsPage(wm, 'Trade searches')"><i class="fas fa-paste" /> Paste a trade link</WButton>
              </template>
            </WEmpty>
          </div>
        </div>
      </WPanel>

      <WPanel v-if="openEntry" size-key="browser" :title="openEntry.name || openEntry.url" :scroll="false" width="60vw" height="75vh" max-height="none"
        :class="{ [$style.flash]: flashing }">
        <template #actions>
          <WChip v-if="isLiveSearch(openEntry.url)" clickable :active="!!config.liveAlert" class="mr-1"
            :title="config.liveAlert ? 'Beeps when a new result appears' : 'Beep and flash when a new result appears on this page'"
            :data-tip-acts="config.liveAlert ? 'click:Turn off' : 'click:Turn on'"
            @click="config.liveAlert = !config.liveAlert"><i class="fas fa-bell" /> Ping</WChip>
          <button @click="open(openEntry, 'external')" class="w-icon-btn" title="Open in your browser">
            <i class="fas fa-external-link-alt" />
          </button>
          <button @click="closeBrowser" class="w-icon-btn" title="Close">
            <i class="fas fa-times" />
          </button>
        </template>
        <webview ref="webviewEl" class="pointer-events-auto w-full h-full flex"
          width="100%" height="100%" @woke-over="onSiteOver" />
      </WPanel>
    </div>
  </Widget>
</template>

<script lang="ts">
import { widgetTradeSearchesSpec } from '../widget-specs'
import type { TradeSearchesWidget } from './widget'

export default { widget: widgetTradeSearchesSpec }
</script>

<script setup lang="ts">
import { savedListKeys } from '../shared/saved-list'
import { useWidgetVisible } from '../shared/visible-clock'
import { useGoto } from '../tab-bar/goto'
import { popupAnchor } from '../ui/window-anchor'
import { inject, computed, watch, shallowRef, nextTick, onUnmounted } from 'vue'
import { removeEntries } from '../shared/saved-list'
import { useSavedTree } from '../shared/use-saved-tree'
import { onSavedOpen } from '../shared/saved-open'
import { cleanPath, isUnder, movedPath } from '../shared/saved-tree'
import SavedTree from '../shared/SavedTree.vue'
import { nextId } from '../shared/library'
import { Host, MainProcess } from '@/web/background/IPC'
import { AppConfig, pushHostConfig, saveConfig } from '@/web/Config'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import WSortButton from '../ui/WSortButton.vue'
import WRowActs from '../ui/WRowActs.vue'
import WSearchField from '../ui/WSearchField.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import { WPanel, WChip, WKbd, WEmpty, WButton, WIcon, ago, gameIcon, mechanicIcon, itemRefFromText, openMenu, toast, vItemTip } from '../ui'
import GlyphCue from '../trade/GlyphCue.vue'
import { tradeArt } from '../trade/art'
import { searchArt, searchItem } from './search-art'
import { copyText } from '../ui/copy'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { every, hideWhilePlaying, openSettingsPage, saveDock } from '../dock/dock'
import { useLeagues } from '@/web/background/Leagues'
import { FOLDER_ICONS, TRADE_SEARCHES_TYPE, ensureFolder, folderIcon, inView, isLiveSearch, isValidUrl, matchesFilter, parseHotkeyTarget, pinnedFirst, sortEntries } from './widget'
import { gameLeagueOf, gameList, gameWithLeague } from './game-list'
import { isPoe2Data } from '@/assets/data'
import { moveBuildFolderLinks } from './build-links'
import type { OpenTarget, SearchSort, TradeSearchEntry } from './widget'
import { folderMenuEntries } from '../shared/folder-menu'

// The window's "?": the saved list's keys.
const LIST_KEYS = [...savedListKeys({ copy: true }), { keys: 'P', label: 'Pin to the top (again: unpin)' }]

const props = defineProps<{
  config: TradeSearchesWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Trade searches'
  props.config.anchor = popupAnchor()
  props.config.enableHotkeys = true
  props.config.entries = []
  wm.show(props.config.wmId)
}

// PoE 1's list, or PoE 2's own in PoE 2.
// PoE 2's list is made here, before the computed reads it.
if (isPoe2Data()) gameList(props.config, true)
const searchList = computed(() => gameList(props.config))
// Past the window's closing fade (OverlayWindow's w-close, 120 ms).
const AWAY_MS = 400
// The rows are drawn only while the window is on screen: a list left open keeps
// no page elements while you play. An empty box their height holds the scroll.
const onScreen = useWidgetVisible(() => props.config)
const rowsEl = shallowRef<{ $el: HTMLElement } | null>(null)
const rowsHeight = shallowRef(0)
const drawn = shallowRef(onScreen.value)
let awayTimer: ReturnType<typeof setTimeout> | undefined
watch(onScreen, (on) => {
  clearTimeout(awayTimer)
  if (on) { drawn.value = true; return }
  rowsHeight.value = rowsEl.value?.$el.offsetHeight ?? rowsHeight.value
  awayTimer = setTimeout(() => {
    // A drag whose row goes may never hear its end.
    if (tree.drag.value) tree.dragEnd()
    drawn.value = false
  }, AWAY_MS)
})
onUnmounted(() => { clearTimeout(awayTimer) })
const leagues = useLeagues()
const league = computed(() => leagues.selectedId.value)
// The ready-made Levelling folder (levelling.ts), added once per game the first
// time the window shows.
const seeding = shallowRef(false)
watch(() => props.config.wmWants === 'show' && wm.active.value ? searchList.value : null, (list) => {
  if (!list || list.levelling || seeding.value) return
  seeding.value = true
  import('./levelling')
    .then(m => m.seedLevelling(list, league.value ?? 'Standard'))
    .then(() => { saveConfig() })
    .catch(e => { console.warn('[trade searches] Levelling folder', e) })
    .finally(() => { seeding.value = false })
}, { immediate: true })
const filter = shallowRef('')
const openId = shallowRef<number | null>(null)
const webviewEl = shallowRef<HTMLElement & { src: string, executeJavaScript?: (code: string) => Promise<unknown> } | null>(null)

// Saved league differs from the current one (and we'll rewrite it).
function otherLeague (entry: TradeSearchEntry): string | null {
  if (props.config.followLeague === false || entry.preset || !league.value) return null
  const saved = gameLeagueOf(entry.url)
  return saved && saved !== league.value ? saved : null
}

function urlFor (entry: TradeSearchEntry): string {
  return props.config.followLeague === false && !entry.preset ? entry.url : gameWithLeague(entry.url, league.value)
}

// Live-search ping: counts result rows on the page that's already open (no
// extra requests) and beeps when the count goes up.
const flashing = shallowRef(false)
let lastCount = -1
const ROWS_JS = "document.querySelectorAll('.resultset > .row[data-id]').length"
// The newest few results (name, price), for the dock card.
const LATEST_JS = `JSON.stringify(Array.from(document.querySelectorAll('.resultset > .row[data-id]')).slice(0, 3).map(r => ({
  name: (r.querySelector('.itemName') || {}).innerText || '',
  price: ((r.querySelector('[data-field="price"]') || {}).innerText || '').replace(/\\s+/g, ' ').trim()
})))`
const unseen = shallowRef(0)
const total = shallowRef(-1)
const latest = shallowRef<Array<{ name: string, price: string }>>([])
const dockRef = shallowRef<InstanceType<typeof DockItem> | null>(null)
// Ticks only while a live search is open (it used to tick all the time).
async function pollLive () {
  const el = webviewEl.value
  if (!liveOpen.value || !el?.executeJavaScript) {
    lastCount = -1
    return
  }
  try {
    const n = Number(await el.executeJavaScript(ROWS_JS))
    if (lastCount >= 0 && n > lastCount) {
      unseen.value += n - lastCount
      if (props.config.liveAlert) ping()
      latest.value = JSON.parse(String(await el.executeJavaScript(LATEST_JS))) as Array<{ name: string, price: string }>
      const top = latest.value[0]
      if (top && !wm.active.value) dockRef.value?.peek(`${top.name || 'New result'} · ${top.price}`)
    }
    lastCount = n
    total.value = n
  } catch {}
}
let livePoll: (() => void) | undefined
function onCard (open: boolean) {
  if (!open) unseen.value = 0
}
onUnmounted(() => { livePoll?.() })

function ping () {
  flashing.value = true
  setTimeout(() => { flashing.value = false }, 900)
  try {
    const ctx = new AudioContext()
    const osc = ctx.createOscillator()
    const gain = ctx.createGain()
    osc.frequency.value = 880
    gain.gain.setValueAtTime(0.15, ctx.currentTime)
    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.35)
    osc.connect(gain).connect(ctx.destination)
    osc.start()
    osc.stop(ctx.currentTime + 0.35)
    osc.onended = () => { ctx.close().catch(() => {}) }
  } catch {}
}

const openEntry = computed(() => searchList.value.entries.find(e => e.id === openId.value))
// The rail: views, then folders (each one the `category` its searches share).
const VIEWS = [
  { id: 'all', label: 'All', icon: 'fas fa-list' },
  { id: 'pinned', label: 'Pinned', icon: 'fas fa-thumbtack' },
  { id: 'recent', label: 'Recently opened', icon: 'fas fa-history' },
  { id: 'live', label: 'Live searches', icon: 'fas fa-bolt' }
]
const SORTS: Array<{ value: SearchSort, label: string }> = [
  { value: 'manual', label: 'My order' },
  { value: 'opened', label: 'Last opened' },
  { value: 'name', label: 'Name' },
  { value: 'count', label: 'Times opened' },
  { value: 'added', label: 'Newest' }
]
const view = computed(() => searchList.value.view ?? 'all')
const sort = computed({
  get: () => searchList.value.sort ?? 'opened',
  set: (v: string) => { searchList.value.sort = v as SearchSort; saveConfig() }
})
const counts = computed(() => {
  const now = Date.now()
  const out: Record<string, number> = {}
  for (const v of VIEWS) out[v.id] = searchList.value.entries.filter(e => inView(e, v.id, now)).length
  return out
})
// A folder view from before folders moved into the list: All, with it open.
if (view.value.startsWith('folder:')) searchList.value.view = 'all'
function pickView (id: string) {
  filter.value = ''
  searchList.value.view = id
  saveConfig()
}

const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
// The folder records (icons, order), by path.
function folderNamesNow (): string[] {
  return (searchList.value.folders ?? []).map(f => f.name)
}
function setFolderNames (names: string[]) {
  // Two records for one folder (a rename into another): the first, with any icon.
  const byName = new Map<string, NonNullable<typeof searchList.value.folders>[number]>()
  for (const f of searchList.value.folders ?? []) {
    const had = byName.get(f.name)
    byName.set(f.name, had ? { ...had, icon: had.icon ?? f.icon } : f)
  }
  searchList.value.folders = [...new Set(names)].map(n => byName.get(n) ?? { name: n })
}
// A view other than All shows only its searches, with their folders.
const shownBy = computed(() => {
  if (filter.value || view.value === 'all') return null
  const now = Date.now()
  const v = view.value
  return (e: TradeSearchEntry) => inView(e, v, now)
})

// The list (shared/use-saved-tree, as Atlas strategies): nested folders, drag,
// picks, Alt + arrows, inline names. Pinned lead in every sort but My order.
const tree = useSavedTree<TradeSearchEntry>({
  root: () => panel.value?.el,
  items: () => searchList.value.entries,
  setItems: (list) => { searchList.value.entries = list; pushHostConfig() },
  folderOf: e => e.category,
  setFolder: (e, folder) => { e.category = folder },
  nameOf: e => e.name || e.url,
  setName: (e, name) => { e.name = name },
  extraFolders: folderNamesNow,
  setExtraFolders: setFolderNames,
  folderOrder: folderNamesNow,
  setFolderOrder: setFolderNames,
  closed: () => searchList.value.closedFolders ?? [],
  setClosed: (list) => { searchList.value.closedFolders = list },
  query: () => filter.value,
  matches: matchesFilter,
  only: () => shownBy.value,
  sorted: (list) => sort.value === 'manual' ? list : pinnedFirst(sortEntries(list, sort.value)),
  manual: () => sort.value === 'manual',
  toManual: () => { sort.value = 'manual'; toast('Sorted by My order', { anchor: panel.value?.el }) },
  foldersByName: () => sort.value === 'name',
  selected: () => pickedFrom.value,
  select: (id) => { pickedFrom.value = id },
  open: (e) => { open(e, 'overlay') },
  remove: (list) => { removeMany(list) },
  note: (text) => { toast(text, { anchor: panel.value?.el }) },
  // Builds whose Trades tab shows a folder keep showing it; so do the view and the save box.
  onFolderMoved (from, to) {
    // Folder records (icons) go with their folders.
    searchList.value.folders = (searchList.value.folders ?? []).map(f => isUnder(f.name, from) ? { ...f, name: movedPath(f.name, from, to) } : f)
    // Build links (PoB builds' Trades tab) follow, in either game: both hold this game's.
    moveBuildFolderLinks(AppConfig().widgets, from, to)
    if (searchList.value.lastFolder && isUnder(searchList.value.lastFolder, from)) searchList.value.lastFolder = movedPath(searchList.value.lastFolder, from, to)
    pickingIcon.value = null
    saveConfig()
  }
})
// What's new's Show me: the ready-made folder, open in the full list.
useGoto(props.config, 'woke-trade-searches', { list: () => { pickView('all') }, spots: { levelling: () => { tree.openFolder('Levelling') } } })
// The anchor for Shift picks: the last row clicked.
const pickedFrom = shallowRef<number | null>(null)

// Only icons the item data has art for.
const iconChoices = computed(() => FOLDER_ICONS.filter(key => iconSrc(key)))

// ts-art: the item's art, else its folder's icon at half strength.
function rowArt (entry: TradeSearchEntry): { src: string, ghost: boolean } | null {
  const art = searchArt(entry)
  if (art) return { src: art, ghost: false }
  const folderArt = iconSrc(folderIcon(searchList.value, cleanPath(entry.category)))
  return folderArt ? { src: folderArt, ghost: true } : null
}

function toggleAlert () {
  props.config.liveAlert = !props.config.liveAlert
  saveDock()
}

function iconSrc (key: string | undefined): string | null {
  if (!key) return null
  const at = key.indexOf(':')
  const kind = key.slice(0, at)
  const name = key.slice(at + 1)
  return kind === 'mechanic' ? mechanicIcon(name).src : gameIcon(name)
}

const pickingIcon = shallowRef<string | null>(null)

function setIcon (folder: string, key: string | undefined) {
  ensureFolder(searchList.value, folder).icon = key
  pickingIcon.value = null
  saveConfig()
}

function folderMenu (e: MouseEvent, folder: string) {
  openMenu(e, folderMenuEntries(tree, folder, {
    extra: [{ label: 'Change icon', icon: 'far fa-image', action: () => { pickingIcon.value = pickingIcon.value === folder ? null : folder } }],
    // Its searches move up to the top (with Undo), not away.
    remove: { label: 'Remove folder, keep searches', action: () => removeFolder(folder) }
  }))
}

// No "are you sure": its searches (and folders) move up to the top, with Undo.
function removeFolder (folder: string) {
  // Undo puts back only what the delete changed, so opens and renames since stay.
  const moved = searchList.value.entries.filter(e => isUnder(cleanPath(e.category), folder)).map(e => ({ id: e.id, category: e.category }))
  const records = JSON.parse(JSON.stringify(searchList.value.folders ?? [])) as typeof searchList.value.folders
  const { lastFolder } = searchList.value
  const closedBefore = searchList.value.closedFolders
  for (const e of searchList.value.entries) if (isUnder(cleanPath(e.category), folder)) e.category = ''
  searchList.value.folders = (searchList.value.folders ?? []).filter(f => !isUnder(f.name, folder))
  searchList.value.closedFolders = (closedBefore ?? []).filter(p => !isUnder(p, folder))
  if (lastFolder && isUnder(lastFolder, folder)) searchList.value.lastFolder = undefined
  saveConfig()
  toast(`Deleted "${folder}". Its searches are at the top.`, {
    anchor: panel.value?.el,
    undo: () => {
      for (const m of moved) {
        const e = searchList.value.entries.find(e => e.id === m.id)
        if (e && !e.category) e.category = m.category
      }
      searchList.value.folders = records
      searchList.value.closedFolders = closedBefore
      searchList.value.lastFolder = lastFolder
      saveConfig()
    }
  })
}

watch(() => props.config.enableHotkeys, () => { pushHostConfig() })

const liveOpen = computed(() => !!openEntry.value && isLiveSearch(openEntry.value.url))
watch(liveOpen, (open) => {
  livePoll?.()
  livePoll = undefined
  lastCount = -1
  if (open) livePoll = every(pollLive, 1500)
}, { immediate: true })

// The list and an open search both go away with the overlay and come back
// with it: a page left over the game couldn't be clicked. A live search keeps
// running out of sight and its dock icon shows new results.
hideWhilePlaying(props.config)
watch(openEntry, () => {
  unseen.value = 0
  total.value = -1
  latest.value = []
})

function open (entry: TradeSearchEntry, where: OpenTarget) {
  // Only http(s): the host passes window.open URLs to the OS shell.
  const url = urlFor(entry)
  if (!isValidUrl(url)) return
  entry.lastOpened = Date.now()
  entry.openCount = (entry.openCount ?? 0) + 1
  saveConfig()
  if (where === 'external' || !Host.isElectron) {
    window.open(url)
    return
  }
  openId.value = entry.id
  lastCount = -1
  wm.show(props.config.wmId)
  nextTick(() => {
    if (webviewEl.value) webviewEl.value.src = url
  })
}

// Picked in the search palette: open it, as a click on it would.
onSavedOpen(TRADE_SEARCHES_TYPE, (id) => {
  const entry = searchList.value.entries.find(e => String(e.id) === id)
  if (entry) open(entry, 'overlay')
})

function closeBrowser () {
  openId.value = null
}
// Only the native app says this: the page of a live search is gone for good (you
// signed out, or it kept crashing). Its icon would go on counting nothing.
function onSiteOver () {
  if (!liveOpen.value) return
  closeBrowser()
  toast('The live search stopped. Open it again from the list.', { anchor: panel.value?.el })
}

const hotkeyController = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const parsed = parseHotkeyTarget(e.target)
  if (!parsed || parsed.wmId !== props.config.wmId) return
  const entry = searchList.value.entries.find(en => en.id === parsed.entryId)
  if (entry) open(entry, parsed.where)
})
onUnmounted(() => { hotkeyController.abort() })

function copyLink (entry: TradeSearchEntry) {
  copyText(urlFor(entry)).then(ok => { if (ok) toast('Copied the trade link', { anchor: panel.value?.el, ms: 1800 }) })
}

function copyLinks (list: TradeSearchEntry[]) {
  if (list.length === 1) { copyLink(list[0]); return }
  copyText(list.map(urlFor).join('\n')).then(ok => { if (ok) toast(`Copied ${list.length} trade links`, { anchor: panel.value?.el, ms: 1800 }) }).catch(() => {})
}

// No "are you sure": remove now, offer Undo (P9), which puts back just these
// where they were (shared/saved-list): changes made since stay.
function remove (entry: TradeSearchEntry) { removeMany([entry]) }
function togglePin (entry: TradeSearchEntry) {
  entry.pinned = !entry.pinned
  saveConfig()
}
// P pins, as in every saved list that has pins.
function onEntryKey (e: KeyboardEvent, entry: TradeSearchEntry) {
  if (e.key.toLowerCase() === 'p' && !e.ctrlKey && !e.altKey && !e.metaKey) { e.preventDefault(); togglePin(entry) }
}
function removeMany (list: TradeSearchEntry[]) {
  const out = removeEntries(searchList.value.entries, list.map(e => e.id))
  if (!out) return
  if (list.some(e => e.id === openId.value)) closeBrowser()
  searchList.value.entries = out.list
  tree.forgetPicks(list.map(e => e.id))
  pushHostConfig()
  toast(list.length === 1 ? `Removed "${list[0].name || 'search'}"` : `Removed ${list.length} searches`, {
    anchor: panel.value?.el,
    undo: () => { searchList.value.entries = out.restore(searchList.value.entries, l => nextId([...l])); pushHostConfig() }
  })
}

// The row buttons (WRowActs), through SavedTree's one listener.
function onRowAct (act: string, entry: TradeSearchEntry) {
  if (act === 'pin') togglePin(entry)
  else if (act === 'rename') tree.startEdit('item', String(entry.id), 'rename')
  else if (act === 'remove') remove(entry)
  else if (act === 'open') open(entry, 'external')
}

function rowMenu (e: MouseEvent, entry: TradeSearchEntry) {
  const group = tree.groupOf(entry)
  if (group.length > 1) {
    openMenu(e, [
      { label: `Move ${group.length} to folder`, icon: 'fas fa-folder-open', action: () => tree.startEdit('item', String(entry.id), 'move', group.map(g => g.id)) },
      { label: 'Copy links', icon: 'far fa-copy', keys: 'Ctrl + C', action: () => copyLinks(group) },
      { separator: true },
      { label: `Remove ${group.length} searches`, icon: 'fas fa-trash', keys: 'Del', danger: true, action: () => removeMany(group) }
    ])
    return
  }
  openMenu(e, [
    { label: 'Open here', icon: 'far fa-window-maximize', keys: entry.hotkeyOverlay ?? 'Enter', action: () => open(entry, 'overlay') },
    { label: 'Open in browser', icon: 'fas fa-external-link-alt', keys: entry.hotkeyExternal ?? undefined, action: () => open(entry, 'external') },
    { label: 'Copy link', icon: 'far fa-copy', keys: 'Ctrl + C', action: () => copyLink(entry) },
    { label: entry.pinned ? 'Unpin' : 'Pin to the top', icon: 'fas fa-thumbtack', keys: 'P', action: () => togglePin(entry) },
    { label: 'Rename', icon: 'fas fa-pen', keys: 'F2', action: () => tree.startEdit('item', String(entry.id), 'rename') },
    { label: 'Move to folder', icon: 'fas fa-folder-open', action: () => tree.startEdit('item', String(entry.id), 'move') },
    { separator: true },
    { label: 'Remove', icon: 'fas fa-trash', keys: 'Del', danger: true, action: () => remove(entry) }
  ])
}

function tooltip (entry: TradeSearchEntry) {
  return [entry.url, entry.category ? `Folder: ${entry.category}` : '', entry.tags.length ? `Tags: ${entry.tags.join(', ')}` : '', entry.notes]
    .filter(Boolean).join('\n')
}

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  { label: 'Stop live search', icon: 'fas fa-stop', action: closeBrowser },
  { label: 'Mark results as seen', icon: 'fas fa-check-double', disabled: unseen.value === 0, action: () => { unseen.value = 0 } },
  {
    label: 'Beep on new results',
    icon: 'fas fa-volume-up',
    checked: !!props.config.liveAlert,
    action: () => { props.config.liveAlert = !props.config.liveAlert; saveDock() }
  },
  { label: 'Open in your browser', icon: 'fas fa-external-link-alt', action: () => { if (openEntry.value) open(openEntry.value, 'external') } }
])
</script>

<style module>
.split { display: flex; align-items: flex-start; min-height: 100%; }
.rail {
  position: sticky; top: 0; width: 11.5rem; flex: none; align-self: stretch;
  display: flex; flex-direction: column; gap: 1px; padding: var(--w-s1);
  border-right: 1px solid var(--w-line);
}
.rl {
  display: flex; align-items: center; gap: var(--w-s2); width: 100%; height: var(--w-row-h);
  padding: 0 var(--w-s2); border-radius: var(--w-r-sm); text-align: left; color: var(--w-fg);
  font-family: var(--w-label); font-size: var(--w-fs-md);
}
.rl:hover { background: var(--w-accent-soft); }
.on { background: var(--w-accent-soft); box-shadow: inset 2px 0 0 var(--w-accent); }
.add { color: var(--w-dim); }
.ic { width: 18px; flex: none; text-align: center; font-size: var(--w-fs-xs); color: var(--w-dim); }
.art { width: 18px; height: 18px; flex: none; object-fit: contain; }
.n { margin-left: auto; font-family: var(--w-num); font-size: var(--w-fs-xs); color: var(--w-faint); }
.edit { width: 100%; height: var(--w-row-h); padding: 0 var(--w-s2); }
.icons { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 2px; padding: 2px var(--w-s1) var(--w-s2); }
.iconBtn { display: grid; place-items: center; height: 28px; border-radius: var(--w-r-sm); color: var(--w-dim); }
.iconBtn img { width: 22px; height: 22px; object-fit: contain; }
.iconBtn:hover { background: var(--w-accent-soft); }
.list { flex: 1; min-width: 0; }
.note { padding: var(--w-s1) var(--w-pad) 0; }
.head {
  display: flex; gap: var(--w-s2); padding: var(--w-s1) 40px 2px var(--w-pad);
  font-family: var(--w-label); font-size: var(--w-fs-sm); color: var(--w-dim);
}
.head span:first-child { margin-right: auto; }
.head span:not(:first-child), .num { width: 3rem; flex: none; text-align: right; }
.num { font-family: var(--w-num); font-size: var(--w-fs-xs); color: var(--w-faint); }
.rowArt { width: var(--w-icon-sm); height: var(--w-icon-sm); flex: none; object-fit: contain; }
.ghost { opacity: .45; }
.lchip { flex: none; padding: 0 5px; font-size: var(--w-fs-xs); color: var(--w-faint); }
.how { display: flex; justify-content: center; align-items: center; gap: 5px; margin-top: 4px; font-size: var(--w-fs-xs); color: var(--w-faint); }
.card { display: flex; flex-direction: column; gap: 3px; padding: 4px var(--w-pad) 6px; }
.cardHead { display: flex; align-items: center; gap: 6px; }
.badge {
  display: inline-grid; place-items: center; min-width: calc(18px * var(--w-text-scale, 1)); height: calc(18px * var(--w-text-scale, 1)); padding: 0 4px;
  border-radius: 999px; border: 1px solid var(--w-gold); box-shadow: 0 0 4px color-mix(in srgb, var(--w-gold) 50%, transparent);
  background: color-mix(in srgb, var(--w-gold) 18%, var(--w-panel-solid, transparent)); color: var(--w-gold);
  font-family: var(--w-num); font-size: var(--w-fs-xs); font-weight: 600;
}
.cardRow { display: flex; align-items: center; gap: 6px; min-width: 0; }
.newMark { flex: none; padding: 0 4px; border-radius: var(--w-r-sm); font-size: var(--w-fs-xs); color: var(--w-gold); border: 1px solid color-mix(in srgb, var(--w-gold) 45%, transparent); }
.cardFoot { display: flex; align-items: center; justify-content: space-between; gap: 6px; margin-top: 2px; }
.flash { box-shadow: 0 0 0 2px var(--w-accent); transition: box-shadow 0.2s; }
</style>
