<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- Town and hideout: your hotkeyed strings at a glance. -->
    <DockItem :menu="dockMenu" id="regex-library" title="Regex library" :show="dockShow" :wm-id="config.wmId" card-width="20rem">
      <template #card>
        <div style="padding: 4px 0 6px;">
          <!-- Pick A (2026-12-19): a search glyph per row and the click in the hover, no hint line. -->
          <button v-for="e in glance" :key="e.id" type="button" class="w-row w-full text-left" style="grid-template-columns: auto minmax(0, 1fr) auto;"
            :title="effectiveText(e)" data-tip-acts="click:Search stash" data-regex-card-row @click="stashSearch(effectiveText(e))">
            <i class="fas fa-search w-faint text-xs" aria-hidden="true" />
            <span class="w-trunc">{{ e.name || effectiveText(e) }}</span>
            <WKbd v-if="e.hotkey && config.enableHotkeys" :keys="e.hotkey" />
          </button>
        </div>
      </template>
    </DockItem>
    <!-- One click listener for the panel's own buttons (data-act). -->
    <WPanel ref="panel" :keys="LIST_KEYS" :title="config.wmTitle || 'Regex library'" icon="stash" width="22rem" max-height="70vh" @click="onAction">
      <template #actions>
        <WSortButton :model-value="sortBy" :options="SORTS" @update:model-value="setSort" />
      </template>
      <template #toolbar>
        <WSearchField v-model="filter" things="searches" placeholder="Filter by name, tag, category…" class="grow" />
        <WButton size="sm" icon="fas fa-plus" title="Add a search string" data-qa="regex-new" data-act="new">New</WButton>
      </template>

      <RegexEntryForm v-if="editing === 'new'" :key="'new'" :entry="newDraft" @save="saveEntry" @cancel="editing = null" />

      <!-- The list (shared/SavedTree): folders that fold, drag, Ctrl / Shift
           picks, Alt + arrows, F2 rename. A click searches the stash. -->
      <SavedTree :tree="tree" list-id="regex-folders" :active-id="selectedId" :editor-for="typeof editing === 'number' ? editing : null"
        :copy="copyMany" :title-of="tooltip" :sub-for="e => !!e.name || rowMarks(e).meter != null" @item-menu="rowMenu" @folder-menu="folderMenu">
        <template #editor="{ item: entry }">
          <RegexEntryForm :entry="entry" @save="saveEntry" @cancel="editing = null" />
        </template>
        <template #item="{ item: entry }">
          <span class="w-trunc">{{ entry.name || effectiveText(entry) }}</span>
          <WChip v-if="entry.negate && canNegate(entry.text)" title="Highlights items WITHOUT this">not</WChip>
          <WChip v-for="tag in entry.tags.slice(0, 2)" :key="tag">{{ tag }}</WChip>
          <!-- Pick A (2026-12-19): an old patch is a clock chip, a string past the limit a red
               scissors chip; the words and numbers are in their hovers. -->
          <WChip v-if="rowMarks(entry).oldPatch" :class="[$style.mark, $style.warn]" data-regex-old-patch
            :title="`Saved in ${entry.patch}: mods may be worded differently in ${GAME_PATCH}`"><i class="far fa-clock" aria-hidden="true" />{{ entry.patch }}</WChip>
          <WChip v-if="rowMarks(entry).tooLong" :class="[$style.mark, $style.bad]" data-regex-too-long
            :title="`Too long: ${rowMarks(entry).length} of ${MAX_SEARCH_LENGTH} characters. The game cuts the search off at ${MAX_SEARCH_LENGTH}`"><i class="fas fa-scissors" aria-hidden="true" />{{ rowMarks(entry).length }}</WChip>
          <!-- Every row ends in the same key slot: its hotkey, or "+ key" on the hovered row. -->
          <span v-if="config.enableHotkeys" :class="$style.keySlot">
            <WKbd v-if="entry.hotkey" :keys="entry.hotkey" />
            <button v-else type="button" class="w-kbd" :class="$style.addKey" data-qa="regex-add-key"
              title="Give it a hotkey: press it in game and the string goes into the stash search" @click.stop="edit(entry)">+ key</button>
          </span>
        </template>
        <template #sub="{ item: entry }">
          <span v-if="entry.name" class="w-mono" :class="$style.sub">{{ effectiveText(entry) }}</span>
          <span v-if="rowMarks(entry).meter != null" :class="[$style.meter, rowMarks(entry).tooLong && $style.over]" data-regex-meter
            :title="`${rowMarks(entry).length} of ${MAX_SEARCH_LENGTH} characters`"><i :style="{ width: `${(rowMarks(entry).meter ?? 0) * 100}%` }" /></span>
        </template>
        <template #actions="{ item: entry }">
          <!-- Copy always on; Edit and Remove on hover (WRowActs, the same in every saved list). -->
          <WRowActs>
            <template #hover>
              <button type="button" class="w-icon-btn" title="Edit" data-qa="regex-edit" @click.stop="edit(entry)">
                <i class="fas fa-pen" />
              </button>
              <button type="button" class="w-icon-btn" title="Remove (Undo for a moment after)" data-qa="regex-remove" @click.stop="remove(entry)">
                <i class="fas fa-trash" />
              </button>
            </template>
            <button @click.stop="copy(entry)" class="w-icon-btn" :class="{ 'w-up': copied === String(entry.id) }" title="Copy to clipboard">
              <i :class="copied === String(entry.id) ? 'fas fa-check' : 'far fa-copy'" />
            </button>
          </WRowActs>
        </template>
      </SavedTree>
      <WNoMatch v-if="!tree.rows.value.length && lib.entries.length && searching" :query="filter" @clear="filter = ''" />
      <WEmpty v-else-if="!lib.entries.length && !(lib.folders ?? []).length && editing !== 'new'" :art="{ mechanic: 'stash' }">
        No saved searches yet. Add one, or build one on {{ site }} and save it from there.
        <template #actions>
          <WButton size="sm" icon="fas fa-plus" data-act="new">New</WButton>
          <WButton size="sm" data-act="poe-re" :title="`Opens ${site} inside the app`">Open {{ site }}</WButton>
        </template>
      </WEmpty>

      <template #footer>
        <WButton size="sm" icon="fas fa-up-right-from-square" class="ml-auto" data-qa="regex-poe-re" data-goto-spot="generate" data-act="poe-re" :title="`Opens ${site} inside the app; save what you build straight to this list`">Generate on {{ site }}</WButton>
      </template>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { popupAnchor } from '../ui/window-anchor'
import { widgetRegexLibrarySpec } from '../widget-specs'
import { starterEntries } from './widget'
import type { RegexLibraryWidget } from './widget'

export default { widget: widgetRegexLibrarySpec }
</script>

<script setup lang="ts">
import { savedListKeys } from '../shared/saved-list'
import { inject, computed, watch, shallowRef, defineAsyncComponent } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { AppConfig, pushHostConfig, saveConfig } from '@/web/Config'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WPanel, WChip, WKbd, WEmpty, WButton, openMenu, toast } from '../ui'
import WSortButton from '../ui/WSortButton.vue'
import WRowActs from '../ui/WRowActs.vue'
import WSearchField from '../ui/WSearchField.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import { removeEntries } from '../shared/saved-list'
import { useSavedTree } from '../shared/use-saved-tree'
import { onSavedOpen } from '../shared/saved-open'
import { isUnder, itemKey } from '../shared/saved-tree'
import SavedTree from '../shared/SavedTree.vue'
import { ATLAS_FOLDER, POB_FOLDER } from './folder-names'
import { openPoeReWindow } from './poe-re'
import { useCopy } from '../ui/copy'
import { GAME_PATCH, MAX_SEARCH_LENGTH, REGEX_LIBRARY_TYPE, canNegate, effectiveText, emptyEntry, matchesFilter, rowMarks } from './widget'
import type { RegexEntry } from './widget'
import DockItem from '../dock/DockItem.vue'
import { saveDock } from '../dock/dock'
import type { DockMenuAction } from '../dock/dock'
import { useZone } from '../shared/zone'
import { folderMenuEntries } from '../shared/folder-menu'
import { isPoe2Data } from '@/assets/data'
import { useGoto } from '../tab-bar/goto'
import { gameList, poeReSite } from './game-list'

// The window's "?": the saved list's keys.
const LIST_KEYS = savedListKeys({ copy: true })

const props = defineProps<{
  config: RegexLibraryWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Regex library'
  props.config.anchor = popupAnchor()
  props.config.enableHotkeys = true
  props.config.entries = starterEntries()
  wm.show(props.config.wmId)
}

// The list this game uses (game-list.ts): PoE 1's is the widget itself, PoE 2
// has its own, so neither game sees the other's strings.
const libraries = () => AppConfig().widgets.filter(w => w.wmType === REGEX_LIBRARY_TYPE) as RegexLibraryWidget[]
// PoE 2's list is made here, before anything reads it.
if (isPoe2Data()) gameList(props.config, true, AppConfig().widgets)
const lib = computed(() => gameList(props.config, undefined, AppConfig().widgets))
// The site that builds strings for this game: poe2.re in PoE 2.
const site = poeReSite()

// PoE 2's starters (waystones, rares, runes) go into its list once, in a
// "PoE 2" folder; a player whose PoE 2 starters went into PoE 1's list before
// has the untouched ones taken out of it, once. Their own chunk: PoE 1 never
// loads it.
if (isPoe2Data() && (!lib.value.starters || (props.config.poe2Starters && !props.config.poe2StartersMoved))) {
  import('./poe2/starters')
    .then(m => {
      const others = libraries().filter(l => l.poe2).map(l => l.poe2!)
      const added = m.addPoe2Starters(gameList(props.config, true, AppConfig().widgets), others)
      const dropped = m.dropOldPoe2Starters(props.config)
      if (added || dropped) {
        saveConfig()
        pushHostConfig()
      }
    })
    .catch(e => console.warn('[regex-library] PoE 2 starters did not load', e))
}

// The edit form's code loads the first time a form opens.
const RegexEntryForm = defineAsyncComponent(() => import('./RegexEntryForm.vue'))

const filter = shallowRef('')
// The entry open in the form: an id, 'new' for one being added, or none.
const editing = shallowRef<number | 'new' | null>(null)
const newDraft = shallowRef<RegexEntry>(emptyEntry([]))
const { copied, copy: copyText } = useCopy(1200)

const searching = computed(() => filter.value.trim().length > 0)
// The open (last clicked) string: new ones go in its folder.
const selectedId = shallowRef<number | null>(null)

const zone = useZone()
const dockShow = computed(() => lib.value.entries.length > 0 && (zone.kind === 'town' || zone.kind === 'hideout'))
// Strings with a hotkey first, then the rest, six at most.
const glance = computed(() => [...lib.value.entries]
  .sort((a, b) => Number(b.hotkey != null) - Number(a.hotkey != null))
  .slice(0, 6))

const hasHotkeys = computed(() => lib.value.entries.some(e => e.hotkey != null))

watch(() => props.config.enableHotkeys, () => { pushHostConfig() })

function stashSearch (text: string) {
  MainProcess.sendEvent({
    name: 'CLIENT->MAIN::user-action',
    payload: { action: 'stash-search', text }
  })
}

async function copy (entry: RegexEntry) {
  await copyText(effectiveText(entry), String(entry.id))
}

const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)

// Atlas strategies and PoB builds file their regexes in folders of their own.
const isLocked = (path: string) => [ATLAS_FOLDER, POB_FOLDER].some(root => isUnder(path, root))

// The list's folders (categories with "/" nest), picking, drag and drop,
// Alt + arrows and inline names: shared/use-saved-tree, as Atlas strategies.
// The list's orders, as Atlas strategies sorts (WSortButton). Dragging and
// Alt + arrows work on My order: other sorts switch back to it.
type RegexSort = NonNullable<RegexLibraryWidget['sortBy']>
const SORTS: Array<{ value: RegexSort, label: string }> = [
  { value: 'manual', label: 'My order' },
  { value: 'name', label: 'Name' },
  { value: 'hotkey', label: 'Hotkeyed first' }
]
const sortBy = computed<RegexSort>(() => SORTS.some(s => s.value === lib.value.sortBy) ? lib.value.sortBy! : 'manual')
function setSort (v: string) {
  lib.value.sortBy = v as RegexSort
  saveConfig()
}
const byName = (a: RegexEntry, b: RegexEntry) => (a.name || effectiveText(a)).localeCompare(b.name || effectiveText(b), undefined, { numeric: true })

const tree = useSavedTree<RegexEntry>({
  root: () => panel.value?.el,
  sorted: (list) => sortBy.value === 'name'
    ? [...list].sort(byName)
    : sortBy.value === 'hotkey' ? [...list].sort((a, b) => Number(b.hotkey != null) - Number(a.hotkey != null)) : list,
  manual: () => sortBy.value === 'manual',
  toManual: () => { setSort('manual'); toast('Sorted by My order', { anchor: panel.value?.el }) },
  foldersByName: () => sortBy.value === 'name',
  items: () => lib.value.entries,
  setItems: (list) => { lib.value.entries = list; pushHostConfig() },
  folderOf: e => e.category,
  setFolder: (e, folder) => { e.category = folder },
  nameOf: e => e.name || effectiveText(e),
  setName: (e, name) => { e.name = name },
  extraFolders: () => lib.value.folders ?? [],
  setExtraFolders: (list) => { lib.value.folders = list },
  folderOrder: () => lib.value.folderOrder,
  setFolderOrder: (order) => { lib.value.folderOrder = order },
  closed: () => lib.value.closedFolders ?? [],
  setClosed: (list) => { lib.value.closedFolders = list },
  query: () => filter.value,
  // The entry open in the form stays listed while you filter, so its edits aren't lost.
  matches: (e, q) => e.id === editing.value || matchesFilter(e, q),
  selected: () => selectedId.value,
  select: (id) => { selectedId.value = id },
  open: (e) => { stashSearch(effectiveText(e)) },
  remove: (list) => { removeMany(list) },
  note: (text) => { toast(text, { anchor: panel.value?.el }) },
  folderLocked: path => isLocked(path)
    ? 'Atlas strategies and PoB builds keep their regexes in this folder: rename or move them there'
    : null
})

// What's new's Show me: the list is the one place; the spot is Generate (poe2.re in PoE 2).
useGoto(props.config, 'woke-regex-library', { list: () => {}, spots: { generate: () => {} } })

// Picked in the search palette: show it, unfolded and selected.
onSavedOpen(REGEX_LIBRARY_TYPE, (id) => {
  const e = lib.value.entries.find(e => String(e.id) === id)
  if (!e) return
  filter.value = ''
  tree.openFolder(e.category)
  selectedId.value = e.id
  wm.show(props.config.wmId)
  tree.focusRow(itemKey(e.id))
})

function copyMany (list: RegexEntry[]) {
  if (list.length === 1) { copy(list[0]).catch(() => {}); return }
  copyText(list.map(effectiveText).join('\n'), 'many').catch(() => {})
}
function startNew (inFolder?: string) {
  // A new entry lands in the category you're filtering by, if that's one.
  const cats = new Set(lib.value.entries.map(e => e.category).filter(Boolean))
  const draft = emptyEntry(lib.value.entries)
  if (cats.has(filter.value.trim())) draft.category = filter.value.trim()
  else if (inFolder != null) draft.category = inFolder
  else {
    const open = lib.value.entries.find(e => e.id === selectedId.value)
    if (open && !searching.value) draft.category = open.category
  }
  newDraft.value = draft
  editing.value = 'new'
}

function edit (entry: RegexEntry) {
  editing.value = entry.id
}

function onAction (e: MouseEvent) {
  const btn = (e.target as Element).closest<HTMLElement>('[data-act]')
  if (!btn) return
  if (btn.dataset.act === 'new') { startNew(); return }
  if (btn.dataset.act === 'poe-re') openPoeRe()
}

function saveEntry (entry: RegexEntry) {
  const list = lib.value.entries
  if (editing.value === 'new') {
    // Ids can move on while the form is open (a save from poe.re): take a fresh one.
    lib.value.entries = [...list, { ...entry, id: emptyEntry(list).id }]
  } else if (list.some(e => e.id === entry.id)) {
    lib.value.entries = list.map(e => e.id === entry.id ? entry : e)
  } else {
    // Removed (in Settings, say) while the form was open: keep the edit as a new entry.
    lib.value.entries = [...list, { ...entry, id: emptyEntry(list).id }]
  }
  editing.value = null
  // A new entry must show even if the filter would hide it.
  if (!matchesFilter(entry, filter.value)) filter.value = ''
  saveConfig()
  pushHostConfig()
}

function openPoeRe () {
  openPoeReWindow(wm, props.config.wmId, panel.value?.el)
}

// No "are you sure": remove now, offer Undo (P9), which puts back just this
// entry where it was (shared/saved-list): edits and saves made since stay.
function remove (entry: RegexEntry) { removeMany([entry]) }

function removeMany (list: RegexEntry[]) {
  if (typeof editing.value === 'number' && list.some(e => e.id === editing.value)) editing.value = null
  const out = removeEntries(lib.value.entries, list.map(e => e.id))
  if (!out) return
  lib.value.entries = out.list
  tree.forgetPicks(list.map(e => e.id))
  pushHostConfig()
  const text = list.length === 1 ? `Removed "${list[0].name || effectiveText(list[0])}"` : `Removed ${list.length} strings`
  toast(text, {
    anchor: panel.value?.el,
    undo: () => {
      lib.value.entries = out.restore(lib.value.entries, l => emptyEntry([...l]).id)
      pushHostConfig()
    }
  })
}

function rowMenu (e: MouseEvent, entry: RegexEntry) {
  const group = tree.groupOf(entry)
  if (group.length > 1) {
    openMenu(e, [
      { label: `Move ${group.length} to folder`, icon: 'fas fa-folder-open', action: () => tree.startEdit('item', String(entry.id), 'move', group.map(g => g.id)) },
      { label: 'Copy strings', icon: 'far fa-copy', keys: 'Ctrl + C', action: () => copyMany(group) },
      { separator: true },
      { label: `Remove ${group.length} strings`, icon: 'fas fa-trash', keys: 'Del', danger: true, action: () => removeMany(group) }
    ])
    return
  }
  openMenu(e, [
    { label: 'Search stash', icon: 'fas fa-search', keys: 'Enter', action: () => stashSearch(effectiveText(entry)) },
    { label: 'Copy string', icon: 'far fa-copy', keys: 'Ctrl + C', action: () => { copy(entry).catch(() => {}) } },
    { label: 'Edit', icon: 'fas fa-pen', action: () => edit(entry) },
    { label: 'Rename', icon: 'fas fa-pen', keys: 'F2', action: () => tree.startEdit('item', String(entry.id), 'rename') },
    { label: 'Move to folder', icon: 'fas fa-folder-open', action: () => tree.startEdit('item', String(entry.id), 'move') },
    ...(entry.tags.length ? [{ label: `Filter by "${entry.tags[0]}"`, icon: 'fas fa-filter', action: () => { filter.value = entry.tags[0] } }] : []),
    { separator: true },
    { label: 'Remove', icon: 'fas fa-trash', keys: 'Del', danger: true, action: () => remove(entry) }
  ])
}

function folderMenu (e: MouseEvent, path: string) {
  openMenu(e, folderMenuEntries(tree, path, {
    newHere: { label: 'New string here', action: () => startNew(path) },
    remove: { action: () => removeFolder(path) },
    locked: isLocked(path)
  }))
}

// Takes the folder and every string in it; Undo puts all of it back.
function removeFolder (path: string) {
  const inIt = tree.inFolder(path)
  const goneFolders = (lib.value.folders ?? []).filter(f => isUnder(f, path))
  const out = removeEntries(lib.value.entries, inIt.map(e => e.id))
  if (out) lib.value.entries = out.list
  lib.value.folders = (lib.value.folders ?? []).filter(f => !goneFolders.includes(f))
  pushHostConfig()
  toast(inIt.length ? `Removed "${path}" and ${inIt.length} ${inIt.length === 1 ? 'string' : 'strings'}` : `Removed "${path}"`, {
    anchor: panel.value?.el,
    undo: () => {
      if (out) lib.value.entries = out.restore(lib.value.entries, l => emptyEntry([...l]).id)
      lib.value.folders = [...new Set([...(lib.value.folders ?? []), ...goneFolders])]
      pushHostConfig()
    }
  })
}

function tooltip (entry: RegexEntry) {
  return [effectiveText(entry), entry.tags.length ? `Tags: ${entry.tags.join(', ')}` : '', entry.notes]
    .filter(Boolean).join('\n')
}

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  // Each types one stash search, from this click.
  ...glance.value.slice(0, 3).map(e => ({
    label: `Search stash: ${e.name || effectiveText(e)}`,
    icon: 'fas fa-search',
    action: () => { stashSearch(effectiveText(e)) }
  })),
  ...(hasHotkeys.value
    ? [{
        label: 'Entry hotkeys',
        icon: 'far fa-keyboard',
        checked: !!props.config.enableHotkeys,
        action: () => { props.config.enableHotkeys = !props.config.enableHotkeys; saveDock() }
      }]
    : [])
])
</script>

<style module>
/* Mock A: pencil and bin show on the row under the mouse (or with focus). */
/* Edit and Remove: shaded, over the row just left of Copy; shown on hover or focus. */
/* A long string wraps inside its row, two lines at most; the row's hover
   shows it whole. */
.sub {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
  white-space: normal;
  overflow-wrap: anywhere;
}
/* Pick A (2026-12-19): the clock and scissors chips. */
:root .mark.mark { flex: none; gap: 3px; }
:root .warn.warn.warn { color: var(--w-warn); border-color: color-mix(in srgb, var(--w-warn) 55%, transparent); }
:root .bad.bad.bad { color: var(--w-bad-fg, var(--w-down)); border-color: var(--w-bad-line, var(--w-down)); }
/* Every row ends in the same place: a fixed key slot. */
.keySlot { flex: none; margin-left: auto; min-width: 3.4rem; display: inline-flex; justify-content: flex-end; }
/* "+ key": in the slot on the hovered or focused row only; it never moves the row. */
.addKey {
  visibility: hidden; cursor: pointer; color: var(--w-dim); background: transparent;
  font-family: var(--w-num); font-size: var(--w-fs-xs); line-height: calc(14px * var(--w-text-scale, 1));
  padding: 0 5px; border: 1px dashed var(--w-line-strong); border-radius: var(--w-r-sm); white-space: nowrap;
}
.addKey:hover { color: var(--w-fg); }
:global([data-rows]) > :hover .addKey,
:global([data-rows]) > :focus-within .addKey { visibility: visible; }
/* The length meter under a string past LENGTH_METER_FROM: red past the game's limit. */
.meter { display: block; height: 2px; margin: 3px 0 1px; border-radius: 1px; background: var(--w-line); overflow: hidden; }
.meter > i { display: block; height: 100%; background: var(--w-warn); }
.meter.over > i { background: var(--w-bad-fg, var(--w-down)); }
</style>
