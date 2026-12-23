<template>
  <button v-if="target" ref="btn" type="button" @click="toggle" class="w-btn-soft w-dim rounded px-2"
    :title="justSaved ? 'Saved to your trade searches' : 'Save this search to your trade searches'">
    <i :class="justSaved ? 'fas fa-check' : 'far fa-bookmark'" class="text-xs" />
  </button>
  <Teleport to="body">
    <template v-if="open">
      <div :class="$style.backdrop" @mousedown="close" />
      <form ref="box" :class="[$style.box, 'w-surface', 'w-corners', 'w-enter']" :style="pos" @submit.prevent
        @keydown.esc.stop.prevent="close">
        <div class="w-group-label" :class="$style.head">{{ savedAs ? 'Saved search' : 'Save search' }}</div>
        <label :class="$style.row">
          <span :class="$style.label">Name</span>
          <input ref="nameInput" v-model="name" @keydown.enter.prevent="save" class="w-field" :class="$style.input" maxlength="120" spellcheck="false">
        </label>
        <!-- ts-save: folders as one-click chips; New types a new one. -->
        <div :class="[$style.row, $style.top]">
          <span :class="$style.label">Folder</span>
          <div :class="$style.chips" role="group" aria-label="Folder" data-qa="save-search-folders" data-no-item-tip="folder names you typed">
            <button v-for="f in folders" :key="f" type="button" class="w-chip" :class="[$style.fchip, { on: !typingFolder && folder === f }]"
              :aria-pressed="!typingFolder && folder === f" :data-folder="f" @click="pickFolder(f)">
              <img v-if="folderArt(f)" :src="folderArt(f)!" alt="" class="w-game-icon" :class="$style.fart">
              <i v-else :class="f === SAVED_FROM_PRICE_CHECK ? 'fas fa-bookmark' : 'fas fa-folder'" />
              <span class="w-trunc">{{ f }}</span>
            </button>
            <button type="button" class="w-chip" :class="[$style.fchip, { on: typingFolder }]" :aria-pressed="typingFolder" data-qa="save-folder-new"
              @click="startNewFolder"><i class="fas fa-plus" /> New</button>
          </div>
        </div>
        <label v-if="typingFolder" :class="$style.row">
          <span :class="$style.label">New</span>
          <input ref="folderInput" v-model="folder" @keydown.enter.prevent="save" class="w-field" :class="$style.input" aria-label="New folder"
            data-qa="save-search-folder" :placeholder="blankFolder || UNCATEGORIZED" spellcheck="false">
        </label>
        <!-- ts-save: a game-look Replace list (arrows, Home/End, Enter, Esc, or type a letter). -->
        <div v-if="entries.length" :class="$style.row">
          <span :class="$style.label">Replace</span>
          <div :class="$style.pick" @keydown="onReplaceKey" @focusout="onReplaceBlur">
            <button ref="replaceBtn" type="button" class="w-field" :class="[$style.input, $style.gsel]" role="combobox" aria-haspopup="listbox"
              :aria-expanded="listOpen" :aria-controls="listOpen ? listId : undefined" :aria-activedescendant="listOpen ? `${listId}-${activeIdx}` : undefined"
              aria-label="Replace a saved search" data-qa="save-search-replace" @click="toggleList">
              <i class="fas fa-exchange-alt w-faint" />
              <span class="w-trunc" :class="$style.gselText">{{ replacing ? optionLabel(replacing) : 'New search' }}</span>
              <i class="fas fa-chevron-down w-faint" />
            </button>
            <div v-if="listOpen" :id="listId" role="listbox" :class="$style.list" data-qa="save-search-replace-list" @mousedown.prevent>
              <div v-for="(o, i) in replaceOptions" :id="`${listId}-${i}`" :key="o.id ?? 'new'" role="option" :aria-selected="o.id === replaceId"
                :class="[$style.opt, { [$style.optOn]: i === activeIdx, [$style.optPicked]: o.id === replaceId }]" :data-value="o.id ?? ''"
                @mousedown.prevent @mouseenter="activeIdx = i" @click="choose(o.id)">
                <i v-if="o.id == null" class="fas fa-plus w-faint" />
                <span class="w-trunc">{{ o.label }}</span>
              </div>
            </div>
          </div>
        </div>
        <!-- What saving will do, as a chip; the sentence is its hover. Its own line,
             under the fields: beside Cancel and Save it pushed Save onto a second line. -->
        <div v-if="stateChip" :class="$style.row">
          <span :class="$style.label" />
          <span class="w-chip" :class="$style.state" :title="stateChip.title" data-qa="save-state"><i :class="stateChip.icon" /> {{ stateChip.text }}</span>
        </div>
        <div :class="$style.foot">
          <span class="grow" />
          <WButton size="sm" variant="ghost" @click="close">Cancel <WKbd keys="Esc" /></WButton>
          <WButton size="sm" variant="primary" :disabled="!name.trim()" @click="save">Save <WKbd keys="Enter" /></WButton>
        </div>
      </form>
    </template>
  </Teleport>
</template>

<script setup lang="ts">
// Next to the Trade button: opens a small box to name the search and pick its
// folder, then saves it into the first Trade searches widget.
import { computed, inject, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import { AppConfig, saveConfig } from '@/web/Config'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { WButton, WKbd, gameIcon, mechanicIcon } from '../ui'
import { TRADE_SEARCHES_TYPE, SAVED_FROM_PRICE_CHECK, UNCATEGORIZED, emptyEntry, folderIcon, folderNames, isValidUrl, nameFromTradeUrl } from './widget'
import type { TradeSearchEntry, TradeSearchesWidget } from './widget'
import { gameList } from './game-list'

const props = defineProps<{ getLink: () => string, suggestName?: () => string }>()
// Saved: the name it was saved under (a tool can keep its own copy by it).
const emit = defineEmits<{ (e: 'saved', name: string): void }>()

// PoE 1's list, or PoE 2's own in PoE 2.
const target = computed(() => {
  const widget = AppConfig<TradeSearchesWidget>(TRADE_SEARCHES_TYPE)
  return widget ? gameList(widget) : undefined
})
const open = shallowRef(false)
const justSaved = shallowRef(false)
const name = shallowRef('')
const folder = shallowRef('')
const url = shallowRef('')
const btn = shallowRef<HTMLElement | null>(null)
const box = shallowRef<HTMLElement | null>(null)
const nameInput = shallowRef<HTMLInputElement | null>(null)
const pos = shallowRef<Record<string, string>>({ visibility: 'hidden' })
// An existing search to overwrite with this one (its link, name and folder).
const replaceId = shallowRef<number | null>(null)
const entries = computed(() => [...(target.value?.entries ?? [])].filter(e => e.url).sort((a, b) => a.category.localeCompare(b.category) || a.name.localeCompare(b.name)))
const replacing = computed(() => replaceId.value == null ? undefined : target.value?.entries.find(e => e.id === replaceId.value))
function pickReplace (id: number | null) {
  const e = id == null ? undefined : target.value?.entries.find(x => x.id === id)
  replaceId.value = e ? e.id : null
  if (e) {
    name.value = e.name
    folder.value = e.category
    typingFolder.value = !folders.value.includes(e.category)
  } else fillDefaults()
}
const listId = `w-save-replace-${Math.random().toString(36).slice(2, 8)}`
const optionLabel = (e: TradeSearchEntry) => e.category ? `${e.category} › ${e.name}` : e.name
const replaceOptions = computed(() => [
  { id: null as number | null, label: 'New search' },
  ...entries.value.map(e => ({ id: e.id as number | null, label: optionLabel(e) }))
])

// The Replace list, drawn in the game look instead of the system's dropdown.
const listOpen = shallowRef(false)
const activeIdx = shallowRef(0)
const replaceBtn = shallowRef<HTMLButtonElement | null>(null)
function toggleList () {
  if (listOpen.value) { listOpen.value = false; return }
  activeIdx.value = Math.max(0, replaceOptions.value.findIndex(o => o.id === replaceId.value))
  listOpen.value = true
  scrollActive()
}
function choose (id: number | null) {
  pickReplace(id)
  listOpen.value = false
  replaceBtn.value?.focus()
}
function onReplaceKey (e: KeyboardEvent) {
  const n = replaceOptions.value.length
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault()
    if (!listOpen.value) { toggleList(); return }
    activeIdx.value = (activeIdx.value + (e.key === 'ArrowDown' ? 1 : n - 1)) % n
    scrollActive()
  } else if ((e.key === 'Home' || e.key === 'End') && listOpen.value) {
    e.preventDefault()
    activeIdx.value = e.key === 'Home' ? 0 : n - 1
    scrollActive()
  } else if (e.key === 'Enter' || e.key === ' ') {
    e.preventDefault()
    if (listOpen.value) choose(replaceOptions.value[activeIdx.value].id)
    else toggleList()
  } else if (e.key === 'Escape') {
    // Closes the list, not the box.
    if (!listOpen.value) return
    e.preventDefault()
    e.stopPropagation()
    listOpen.value = false
  } else if (e.key === 'Tab') {
    listOpen.value = false
  } else if (e.key.length === 1 && /\S/.test(e.key) && !e.ctrlKey && !e.altKey && !e.metaKey) {
    // Type a letter: the next option starting with it, as the system list did.
    const k = e.key.toLowerCase()
    const starts = (o: { label: string }) => o.label.toLowerCase().startsWith(k)
    const from = listOpen.value ? activeIdx.value : replaceOptions.value.findIndex(o => o.id === replaceId.value)
    const after = replaceOptions.value.findIndex((o, i) => i > from && starts(o))
    const i = after >= 0 ? after : replaceOptions.value.findIndex(starts)
    if (i < 0) return
    e.preventDefault()
    if (listOpen.value) {
      activeIdx.value = i
      scrollActive()
    } else pickReplace(replaceOptions.value[i].id)
  }
}
function scrollActive () {
  nextTick(() => document.getElementById(`${listId}-${activeIdx.value}`)?.scrollIntoView({ block: 'nearest' }))
}
function onReplaceBlur (e: FocusEvent) {
  const to = e.relatedTarget as Node | null
  if (!to || !(e.currentTarget as HTMLElement).contains(to)) listOpen.value = false
}

// The link in the box, if it's saved already: saving then renames it.
const savedAs = computed(() => {
  const widget = target.value
  if (!widget || !url.value) return undefined
  return widget.entries.find(e => e.url === url.value)
})

// The rail's folders, empty ones too.
const folders = computed(() => {
  const widget = target.value
  const list = widget ? folderNames(widget).filter(f => f !== UNCATEGORIZED) : []
  return list.includes(SAVED_FROM_PRICE_CHECK) ? list : [...list, SAVED_FROM_PRICE_CHECK]
})

// No folder typed: a saved search that has none keeps none, all others go to
// the price check's.
const blankFolder = computed(() => { const e = replacing.value ?? savedAs.value; return e && !e.category.trim() ? '' : SAVED_FROM_PRICE_CHECK })

// Folder chips: one click picks a folder; New types a new one.
const typingFolder = shallowRef(false)
const folderInput = shallowRef<HTMLInputElement | null>(null)
function pickFolder (f: string) {
  folder.value = f
  typingFolder.value = false
}
function startNewFolder () {
  if (!typingFolder.value) folder.value = ''
  typingFolder.value = true
  nextTick(() => folderInput.value?.focus())
}
function folderArt (f: string): string | null {
  const key = target.value ? folderIcon(target.value, f) : undefined
  if (!key) return null
  const at = key.indexOf(':')
  const kind = key.slice(0, at)
  const art = key.slice(at + 1)
  return kind === 'mechanic' ? mechanicIcon(art).src : gameIcon(art)
}

// What saving will do, short; the sentence is the chip's hover.
const stateChip = computed(() => {
  if (replacing.value) {
    return savedAs.value && savedAs.value !== replacing.value
      ? { icon: 'fas fa-exchange-alt', text: 'replaces it, drops the copy', title: `Saving replaces it and removes the copy saved as "${savedAs.value.name}".` }
      : { icon: 'fas fa-exchange-alt', text: 'replaces its search', title: 'Saving replaces its search.' }
  }
  if (savedAs.value) return { icon: 'fas fa-pen', text: 'renames the saved one', title: 'Already saved. Saving renames it.' }
  return null
})

function proposedName (link: string): string {
  return props.suggestName?.() || nameFromTradeUrl(link) || 'Saved search'
}

// What the box starts with: the saved copy's name and folder, or a new name.
function fillDefaults () {
  const existing = savedAs.value
  name.value = existing?.name || proposedName(url.value)
  folder.value = existing ? existing.category : (target.value?.lastFolder ?? SAVED_FROM_PRICE_CHECK)
  // A folder that isn't listed (gone since) shows in the New box.
  typingFolder.value = !folders.value.includes(folder.value)
}

async function toggle () {
  if (open.value) { close(); return }
  const link = props.getLink()
  if (!isValidUrl(link) || !target.value) return
  url.value = link
  replaceId.value = null
  fillDefaults()
  open.value = true
  await nextTick()
  place()
  // It's hidden until placed, and a hidden field can't take focus.
  await nextTick()
  nameInput.value?.focus()
  nameInput.value?.select()
}

// Under the button, right edges lined up, kept on screen. With CSS zoom, left
// and top are in zoomed units.
function place () {
  const b = btn.value?.getBoundingClientRect()
  const el = box.value
  if (!b || !el) return
  const scale = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
  const r = el.getBoundingClientRect()
  const left = Math.max(4, Math.min(b.right - r.width, window.innerWidth - r.width - 4))
  const below = b.bottom + 4
  const top = below + r.height > window.innerHeight - 4 ? Math.max(4, b.top - r.height - 4) : below
  pos.value = { left: `${left / scale}px`, top: `${top / scale}px` }
}

function close () {
  open.value = false
  listOpen.value = false
  pos.value = { visibility: 'hidden' }
}

function save () {
  const widget = target.value
  const label = name.value.trim()
  if (!widget || !label || !open.value) return
  const category = folder.value.trim() || blankFolder.value
  const existing = replacing.value ?? savedAs.value
  // Replacing B with a link already saved as A: one entry keeps it, not two.
  const twin = replacing.value && savedAs.value && savedAs.value !== replacing.value ? savedAs.value : undefined
  if (twin) widget.entries.splice(widget.entries.indexOf(twin), 1)
  if (existing) {
    existing.name = label
    existing.category = category
    existing.url = url.value
    delete existing.preset
  } else {
    widget.entries.push({ ...emptyEntry(widget.entries), name: label, url: url.value, category })
  }
  if (category) widget.lastFolder = category
  saveConfig()
  emit('saved', label)
  close()
  justSaved.value = true
  setTimeout(() => { justSaved.value = false }, 1500)
}

// The overlay gets no keys or clicks once the game has focus: never leave the
// box over the game.
const wm = inject<WidgetManager | undefined>('wm', undefined)
watch(() => wm?.active.value, (active) => { if (!active) close() })
const onBlur = () => { close() }
window.addEventListener('blur', onBlur)
onUnmounted(() => { window.removeEventListener('blur', onBlur) })
</script>

<style module>
.backdrop { position: fixed; inset: 0; z-index: 1000; }
.box {
  position: fixed; z-index: 1001; width: 22rem; padding: var(--w-s2) var(--w-s3) var(--w-s3);
  background: var(--w-panel); backdrop-filter: var(--w-blur);
  border: 1px solid var(--w-line-strong); border-radius: var(--w-r-md); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-md); color: var(--w-fg);
  zoom: var(--w-ui-scale, 1);
  display: flex; flex-direction: column; gap: var(--w-s2);
}
.head { padding: 0; }
.row { display: flex; align-items: center; gap: var(--w-s2); }
.top { align-items: flex-start; }
.label { width: 3.5rem; flex: none; color: var(--w-dim); font-size: var(--w-fs-sm); }
.top .label { line-height: calc(22px * var(--w-text-scale, 1)); }
.input { flex: 1; min-width: 0; height: calc(26px * var(--w-text-scale, 1)); padding: 0 8px; }
.foot { display: flex; flex-wrap: wrap; align-items: center; gap: var(--w-s2); margin-top: var(--w-s1); }
.chips { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; gap: 4px; max-height: 6.5rem; overflow-y: auto; }
.fchip { display: inline-flex; align-items: center; gap: 4px; max-width: 100%; cursor: pointer; }
.fart { width: var(--w-icon-sm); height: var(--w-icon-sm); object-fit: contain; flex: none; }
.pick { position: relative; flex: 1; min-width: 0; display: flex; }
.gsel { display: flex; align-items: center; gap: 6px; text-align: left; cursor: pointer; }
.gselText { flex: 1; min-width: 0; }
.list {
  position: absolute; z-index: 2; top: calc(100% + 2px); left: 0; right: 0; max-height: 12rem; overflow-y: auto; padding: 2px 0;
  background: var(--w-panel-solid, var(--w-panel)); border: 1px solid var(--w-line-strong); border-radius: var(--w-r-sm); box-shadow: var(--w-shadow);
}
.opt { display: flex; align-items: center; gap: 6px; min-height: calc(24px * var(--w-text-scale, 1)); padding: 0 8px; font-size: var(--w-fs-sm); cursor: pointer; }
.optOn { background: var(--w-accent-soft); }
.optPicked { color: var(--w-gold); }
.state { display: inline-flex; align-items: center; gap: 4px; font-size: var(--w-fs-xs); }
</style>
