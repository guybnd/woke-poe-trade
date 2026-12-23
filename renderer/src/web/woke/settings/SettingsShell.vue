<template>
  <div ref="winEl" class="w-corners" :class="$style.window" :style="sizeStyle" data-w-settings data-w-window-sized @keydown="onKeydown">
    <header :class="$style.bar">
      <span :class="$style.title">Settings</span>
      <span :class="$style.barEnd">
        <!-- Undo for this visit's changes (settings polish pick A): no note over the page. -->
        <w-button size="sm" icon="fas fa-undo" :disabled="!undoStack.length" data-settings-undo
          :title="undoStack.length ? `Undo ${undoStack[undoStack.length - 1].label} (Ctrl + Z)` : 'Changes save as you go. Nothing to undo yet.'"
          @click="undo">Undo</w-button>
        <w-kbd keys="Esc" />
        <button type="button" class="w-icon-btn" title="Close" @click="close"><i class="fas fa-times" /></button>
      </span>
    </header>

    <div :class="$style.body">
      <nav class="w-rule-r" :class="$style.nav">
        <label class="w-search" :class="[$style.search, { [$style.searchOn]: query }]">
          <i class="fas fa-search" />
          <input ref="searchEl" v-model="query" placeholder="Search settings" spellcheck="false"
            @keydown.enter.prevent="results[lit] && go(results[lit])" @keydown.esc.stop.prevent="query = ''"
            @keydown.down.prevent="moveLit(1)" @keydown.up.prevent="moveLit(-1)">
          <w-kbd v-if="!query" keys="Ctrl + F" />
          <button v-else type="button" class="w-icon-btn" title="Clear" @click="query = ''"><i class="fas fa-times" /></button>
        </label>
        <template v-for="g in nav" :key="g.id">
          <div class="w-category" :class="$style.group">{{ g.label }}</div>
          <template v-for="item in g.items" :key="item.page.id">
            <div v-if="item.sub" :class="$style.sub">{{ item.sub }}</div>
            <div :class="[$style.item, { [$style.active]: item.page.id === pageId, [$style.dim]: item.off }]" :title="item.off ? `${item.page.name} is off` : undefined"
              role="button" tabindex="0" @click="open(item.page.id)" @keydown.enter="open(item.page.id)">
              <span :class="$style.icon"><w-icon :src="item.page.icon.art ?? undefined" :item="item.page.icon.item" :fallback="item.page.icon.fa" size="md" /></span>
              <span :class="$style.name">{{ item.page.name }}</span>
              <span v-if="item.page.id === 'hotkeys' && hotkeyProblems" :class="$style.badge" :title="`${hotkeyProblems} hotkey problem${hotkeyProblems > 1 ? 's' : ''}`">{{ hotkeyProblems }}</span>
              <!-- Switch the module here without opening its page (settings polish pick A). -->
              <button v-if="item.navSwitch.length" type="button" :class="[$style.navSw, { [$style.navSwOn]: !item.off }]" :aria-pressed="!item.off"
                :title="`${item.off ? 'Turn on' : 'Turn off'} ${item.page.name}`" data-nav-switch
                @click.stop="switchPage(item)" @keydown.enter.stop>{{ item.off ? 'Off' : 'On' }}</button>
            </div>
          </template>
        </template>
        <button type="button" :class="$style.quit" @click="quit">Quit the app</button>
      </nav>

      <main ref="mainEl" :class="$style.main" @input.capture="onTouch" @change.capture="onTouch" @click.capture="onTouch" @keydown.capture="onTouch">
        <template v-if="query">
          <div :class="$style.head"><div><div :class="$style.pageTitle">Search</div><div class="w-dim" :class="$style.small">
            <template v-if="results.length">{{ results.length }} match{{ results.length > 1 ? 'es' : '' }} · <w-kbd keys="Up" /> <w-kbd keys="Down" /> move · <w-kbd keys="Enter" /> open</template>
            <template v-else>Nothing matches. Try a shorter word.</template>
          </div></div></div>
          <!-- Grouped under their page, the matched letters lit, the value on the right (settings polish pick A). -->
          <div :class="$style.results" data-search-results>
            <template v-for="g in resultGroups" :key="g.page.id">
              <div :class="$style.rHead" data-search-group>
                <span :class="$style.icon"><w-icon :src="g.page.icon.art ?? undefined" :item="g.page.icon.item" :fallback="g.page.icon.fa" size="sm" /></span>
                {{ g.page.name }}<span class="w-faint" :class="$style.small">{{ groupLabel(g.page) }}</span>
              </div>
              <button v-for="r in g.rows" :key="r.i" type="button" :class="[$style.result, { [$style.lit]: r.i === lit }]" :data-lit="r.i === lit ? '' : undefined"
                @click="go(r.r)" @mousemove="hoverLit($event, r.i)">
                <span :class="$style.rLabel">{{ r.parts[0] }}<mark :class="$style.hit">{{ r.parts[1] }}</mark>{{ r.parts[2] }}</span>
                <w-kbd v-if="r.r.key" :keys="r.r.key" />
                <span v-else-if="r.r.value" :class="$style.rValue">{{ r.r.value }}</span>
              </button>
            </template>
          </div>
        </template>
        <template v-else-if="clone && current">
          <div class="w-rule-b" :class="$style.head" data-page-head>
            <span class="w-socket" :class="$style.headIcon"><w-icon :src="current.icon.art ?? undefined" :item="current.icon.item" :fallback="current.icon.fa" size="lg" /></span>
            <div>
              <div :class="$style.pageTitle">{{ current.name }}</div>
              <div class="w-dim" :class="$style.small">{{ descriptionOf(current, gameProfile().id) }}</div>
            </div>
          </div>
          <module-page :key="current.id" :config="clone" :page="current" :widget-id="currentWidgetId" @open="open" @add="addWidget" />
        </template>
      </main>
    </div>

    <span :class="[$style.grip, $style.gripE]" @pointerdown="startResize($event, 'e')" />
    <span :class="[$style.grip, $style.gripS]" @pointerdown="startResize($event, 's')" />
    <span :class="[$style.grip, $style.gripSE]" @pointerdown="startResize($event, 'se')" />
  </div>
</template>

<script setup lang="ts">
// The settings window (L1): General / Modules / App in a sidebar, search over
// every page, changes applied as you make them with Undo (S1), resizable (W1).
import { computed, inject, nextTick, onMounted, onUnmounted, reactive, shallowRef, watch } from 'vue'
import { AppConfig, updateConfig, saveConfig, saveConfigQuietly, beforeQuitSave, pushHostConfig } from '@/web/Config'
import type { Config } from '@/web/Config'
import type { Widget, WidgetManager } from '@/web/overlay/interfaces'
import { Host } from '@/web/background/IPC'
import { WButton, WIcon, WKbd, provideHotkeyContext } from '../ui'
import { useWindowKeys } from '../ui/window-keys'
import { MODULES, ensureWokeConfig, isModuleOn, setModuleOn } from '../modules'
import { searchValue } from './search-values'
import { gameProfile } from '../game'
import { markSaved, rowLabelOf } from './saved-mark'
import { useHotkeyHealth } from '../switchboard/hotkey-health'
import { allowsCopies } from '../tab-bar/tools'
import { hotkeyFields, hotkeyUses } from './hotkey-fields'
import { mergeConfigs, placedHere } from './merge-live'
import { keepAdopted, onBasePatch } from './live-list'
import { PAGES, PAGE_BY_ID, descriptionOf, labelsOf, pageByName, pageForWidgetType, pageInGame } from './pages'
import type { SettingsPage } from './pages'
import ModulePage from './ModulePage.vue'
import { followPointer } from '../ui/pointer-drag'

const props = defineProps<{ widget: Widget }>()
const wm = inject<WidgetManager>('wm')!

// ---------- working copy, applied as you go ----------
const clone = shallowRef<Config | null>(null)
let lastApplied = ''
let timer: ReturnType<typeof setTimeout> | null = null
let restoring = false
// Pages fill in missing defaults when they open; that isn't the user's change.
let quietUntil = 0
// PoE 2 lists taken from live (live-list.ts), as wmId + key.
const adopted = new Set<string>()
const winEl = shallowRef<HTMLElement | null>(null)

function snapshot (): string { return JSON.stringify(clone.value) }

function mergeLive (next: Config, since: Config, drop?: ReadonlySet<number>): Config {
  return mergeConfigs(next, since, AppConfig(), drop)
}

// Widgets created while the window is open (Add buttons) join our copy.
function adoptNewWidgets () {
  if (!clone.value) return
  for (const l of AppConfig().widgets) {
    if (l.wmFlags.includes('uninitialized')) continue
    if (!clone.value.widgets.some(w => w.wmId === l.wmId)) clone.value.widgets.push(JSON.parse(JSON.stringify(l)))
  }
}

function commit (snap: string, since: string, drop?: ReadonlySet<number>) {
  const next = mergeLive(JSON.parse(snap) as Config, JSON.parse(since) as Config, drop)
  updateConfig(next)
  pushHostConfig()
  // On disk now, so "Change saved" is true whatever happens next.
  saveConfigQuietly()
}

function apply (silent = false) {
  if (timer) { clearTimeout(timer); timer = null }
  if (!clone.value) return
  adoptNewWidgets()
  const snap = snapshot()
  if (snap === lastApplied) return
  const prev = lastApplied
  lastApplied = snap
  commit(snap, prev)
  if (!silent && !restoring && Date.now() > quietUntil) remember(prev, snap)
}

// ---------- Undo: this visit's changes, newest last ----------
// A config step keeps the copy before and after it: undoing it takes back only
// what it changed (merge-live's three-way merge), so changes made since, and
// defaults a page filled in, stay. A setting kept outside the config (sizes,
// panel opacity: storedPref) undoes with its own closure (pref-undo.ts).
interface UndoStep { label: string, at: number, slider: boolean, before?: string, after?: string, undo?: () => void }
const undoStack = shallowRef<UndoStep[]>([])
// The row last touched, for the tick beside it and Undo's name. Only for the
// change that follows at once (the 250 ms save timer), then forgotten.
let touched: { el: Element, at: number, slider: boolean } | null = null
let nextLabel: string | null = null
const TOUCH_MS = 800
function onTouch (e: Event) {
  const t = e.target as Element | null
  const row = t?.closest?.('[data-setting], [data-hotkey-label]')
  touched = row && mainEl.value?.contains(row)
    ? { el: row, at: Date.now(), slider: !!t?.matches?.('input[type=range]') }
    : null
}
function takeTouched () {
  const t = touched && Date.now() - touched.at < TOUCH_MS ? touched : null
  touched = null
  return t
}
function push (step: UndoStep) {
  const list = undoStack.value
  const last = list[list.length - 1]
  // A slider dragged slowly is one change, not ten. Clicks never merge.
  if (last && step.slider && last.slider && last.label === step.label && step.at - last.at < 1500 && !!last.undo === !!step.undo) {
    undoStack.value = [...list.slice(0, -1), { ...last, at: step.at, after: step.after }]
    return
  }
  undoStack.value = [...list, step].slice(-50)
}
function remember (before: string, after: string) {
  const row = takeTouched()
  const label = nextLabel ?? (row ? rowLabelOf(row.el) : 'the last change')
  nextLabel = null
  if (row) markSaved(row.el)
  push({ label, at: Date.now(), slider: !!row?.slider, before, after })
}
// A storedPref change (pref-undo.ts): its own undo, its row ticked by label.
let prefRestoring = false
function rememberPref (label: string, undo: () => void, slider: boolean) {
  if (prefRestoring || restoring || props.widget.wmWants !== 'show') return
  touched = null
  const row = mainEl.value?.querySelector(`[data-setting="${CSS.escape(label)}"]`)
  if (row) markSaved(row)
  push({ label, at: Date.now(), slider, undo })
}
let stopPrefs: (() => void) | null = null
onUnmounted(() => { stopPrefs?.() })
function undo () {
  if (timer) apply()
  const list = undoStack.value
  const step = list[list.length - 1]
  if (!step) return
  undoStack.value = list.slice(0, -1)
  if (step.undo) {
    prefRestoring = true
    try { step.undo() } finally { nextTick(() => { prefRestoring = false }) }
    return
  }
  if (!clone.value || step.before == null || step.after == null) return
  // This step's change taken back from the copy as it is now.
  const now = JSON.parse(snapshot()) as Config
  const back = mergeConfigs(JSON.parse(step.before) as Config, JSON.parse(step.after) as Config, now)
  restore(JSON.stringify(back))
}

function restore (snap: string) {
  restoring = true
  const since = lastApplied
  const restored = JSON.parse(snap) as Config
  // A list taken from live after that snapshot stays (live-list.ts).
  keepAdopted(restored, JSON.parse(since) as Config, adopted)
  snap = JSON.stringify(restored)
  clone.value = reactive(restored) as Config
  lastApplied = snap
  // A widget this window placed after that snapshot goes again (Undo of
  // setting the map check key). Widgets added elsewhere stay.
  const drop = new Set([...placedHere.keys()].filter(id => !restored.widgets.some(w => w.wmId === id)))
  commit(snap, since, drop)
  for (const id of drop) placedHere.delete(id)
  nextTick(() => { restoring = false })
}

watch(clone, () => {
  if (restoring || !clone.value) return
  if (timer) clearTimeout(timer)
  timer = setTimeout(() => apply(), 250)
}, { deep: true })

watch(() => props.widget.wmWants, (wants) => {
  if (wants === 'show') {
    placedHere.clear()
    adopted.clear()
    undoStack.value = []
    touched = null
    nextLabel = null
    if (!stopPrefs) {
      import('./pref-undo').then(m => {
        if (!stopPrefs && props.widget.wmWants === 'show') stopPrefs = m.watchPrefs(rememberPref)
      }).catch(() => {})
    }
    clone.value = reactive(JSON.parse(JSON.stringify(AppConfig()))) as Config
    ensureWokeConfig(clone.value)
    lastApplied = snapshot()
    quietUntil = Date.now() + 800
    nextTick(() => searchEl.value?.focus())
  } else if (clone.value) {
    stopPrefs?.()
    stopPrefs = null
    apply(true)
    clone.value = null
    query.value = ''
    nextTick(() => saveConfig())
  }
}, { immediate: true })

function close () { wm.hide(props.widget.wmId) }

// Quitting goes through main's save step; a change still on its timer joins it.
const applyBeforeQuit = () => { apply(true) }
beforeQuitSave.add(applyBeforeQuit)
onUnmounted(() => { beforeQuitSave.delete(applyBeforeQuit) })

// A PoE 2 list Settings made on the live widget (live-list.ts) joins the
// snapshot last committed too, so committing doesn't read it as our change.
onBasePatch((wmId, key, value) => {
  adopted.add(`${wmId}\n${key}`)
  if (!lastApplied) return
  const base = JSON.parse(lastApplied) as Config
  const w = base.widgets.find(w => w.wmId === wmId) as unknown as Record<string, unknown> | undefined
  if (!w) return
  w[key] = value
  lastApplied = JSON.stringify(base)
})
onUnmounted(() => { onBasePatch(null) })

function quit () {
  Host.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'quit' } })
}

// ---------- pages and sidebar ----------
const pageId = shallowRef('game')

// APT's stopwatch can be placed many times: one page each. (Stash search
// strings live in the Regex library.)
const dynamicPages = computed<SettingsPage[]>(() => (clone.value?.widgets ?? [])
  .filter(w => w.wmType === 'timer')
  .map(w => ({
    id: `widget:${w.wmId}`,
    name: w.wmTitle || 'Stopwatch',
    description: 'A stopwatch on the overlay.',
    group: 'modules',
    sub: 'Tools',
    icon: { fa: 'fas fa-stopwatch' },
    find: ['Stopwatch']
  })))

const allPages = computed(() => [...PAGES.filter(pageInGame), ...dynamicPages.value])
const current = computed(() => allPages.value.find(p => p.id === pageId.value) ?? PAGES[0])
const currentWidgetId = computed(() => pageId.value.startsWith('widget:') ? Number(pageId.value.slice(7)) : undefined)

const GROUPS = [{ id: 'general', label: 'General' }, { id: 'modules', label: 'Modules' }, { id: 'app', label: 'App' }] as const
const nav = computed(() => GROUPS.map(g => {
  let lastSub: string | undefined
  const items = allPages.value.filter(p => p.group === g.id).map(page => {
    const sub = page.sub !== lastSub ? page.sub : undefined
    lastSub = page.sub
    // Pages of a module get its switch; APT features keep theirs on the page.
    const switchIds = page.group === 'modules' ? (page.modules ?? []).filter(id => !id.startsWith('apt-')) : []
    const off = !!clone.value && switchIds.length > 0 && switchIds.every(id => !isModuleOn(clone.value!, id))
    // Opt-in modules switch in All modules only, as on their page.
    // Only this game's modules (MODULES drops the other game's); opt-in ones switch in All modules.
    const navSwitch = switchIds.filter(id => MODULES.some(m => m.id === id && !m.optIn))
    return { page, sub, switchIds, navSwitch, off }
  })
  return { ...g, items }
}))

// The sidebar's On/Off: all of the page's modules on, or all off.
function switchPage (item: { page: SettingsPage, navSwitch: string[], off: boolean }) {
  if (!clone.value) return
  touched = null
  nextLabel = `${item.page.name} ${item.off ? 'on' : 'off'}`
  const woke = ensureWokeConfig(clone.value)
  for (const id of item.navSwitch) setModuleOn(woke, id, item.off)
}

// Up here, before the flag watch: a page asked for by flag opens as this
// window mounts (lazy.ts), and open() below needs them then.
const query = shallowRef('')
const searchEl = shallowRef<HTMLInputElement | null>(null)
const mainEl = shallowRef<HTMLElement | null>(null)

function open (id: string) {
  // A scroll-to-a-setting still waiting for its row is for the page left behind.
  clearTimeout(goTimer)
  query.value = ''
  if (id.startsWith('widget:') || PAGE_BY_ID.has(id)) {
    if (pageId.value !== id) quietUntil = Date.now() + 800
    pageId.value = id
  }
  mainEl.value?.scrollTo({ top: 0 })
}

function groupLabel (p: SettingsPage) { return GROUPS.find(g => g.id === p.group)?.label ?? '' }

// A pending scroll-to-a-setting (go, flash below); before the flag watch, which runs at once.
let goTimer: ReturnType<typeof setTimeout> | undefined

// Other windows open a page by flag: a widget's gear, or the hotkey warning.
watch(() => props.widget.wmFlags, (flags) => {
  const pageFlag = flags.find(f => f.startsWith('settings::page='))
  if (pageFlag) {
    const page = pageByName(pageFlag.slice('settings::page='.length))
    if (page) open(page.id)
    wm.setFlag(props.widget.wmId, pageFlag, false)
  }
  // The search palette: a setting's row to scroll to and flash, on the page just opened.
  const findFlag = flags.find(f => f.startsWith('settings::find='))
  if (findFlag) {
    const label = findFlag.slice('settings::find='.length)
    if (label) flash(label)
    wm.setFlag(props.widget.wmId, findFlag, false)
  }
  const widgetFlag = flags.find(f => f.startsWith('settings::widget='))
  if (widgetFlag) {
    const wmId = Number(widgetFlag.split('=')[1])
    const w = AppConfig().widgets.find(x => x.wmId === wmId)
    if (w) {
      const page = pageForWidgetType(w.wmType) ??
        (w.wmType === 'price-check' ? PAGE_BY_ID.get('price-check') : w.wmType === 'item-check' ? PAGE_BY_ID.get('item-info') : undefined)
      open(page ? page.id : `widget:${wmId}`)
    }
    wm.setFlag(props.widget.wmId, widgetFlag, false)
  }
}, { deep: true, immediate: true })

// ---------- adding a module's widget from its page ----------
function addWidget (wmType: string) {
  if (!clone.value) return
  // A woke window has one copy: one placed meanwhile (the stash reader turned
  // on) joins this window's copy instead of a second one being added.
  if (!allowsCopies(wmType) && AppConfig().widgets.some(w => w.wmType === wmType)) {
    adoptNewWidgets()
    return
  }
  const page = pageForWidgetType(wmType)
  for (const id of page?.modules ?? []) setModuleOn(ensureWokeConfig(clone.value), id, true)
  apply(true)
  wm.create(wmType)
  // The new widget fills in its defaults when it mounts; take it then.
  let tries = 0
  const poll = setInterval(() => {
    tries++
    const before = clone.value?.widgets.length ?? 0
    adoptNewWidgets()
    if ((clone.value?.widgets.length ?? 0) > before || tries > 40) {
      clearInterval(poll)
      lastApplied = snapshot()
    }
  }, 50)
}

// ---------- hotkeys: clashes for every key cell on every page ----------
const health = useHotkeyHealth()
const uses = computed(() => clone.value ? hotkeyUses(hotkeyFields(clone.value)) : new Map<string, string[]>())
provideHotkeyContext({ uses, failed: health.failedNorm, poeBinds: health.poeBinds })
const hotkeyProblems = computed(() => {
  let n = 0
  for (const [norm, labels] of uses.value) if (labels.length > 1 || health.failedNorm.value.has(norm)) n++
  return n
})

// ---------- search ----------
interface Result { page: SettingsPage, label: string, highlight: string | null, value?: string | null, key?: string | null }
const results = computed<Result[]>(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return []
  const out: Result[] = []
  for (const page of allPages.value) {
    if (page.name.toLowerCase().includes(q) || descriptionOf(page, gameProfile().id).toLowerCase().includes(q)) out.push({ page, label: page.name, highlight: null, value: pageValue(page) })
    for (const label of labelsOf(page, gameProfile().id)) if (label.toLowerCase().includes(q)) out.push({ page, label, highlight: label, value: clone.value ? searchValue(clone.value, label, gameProfile().id) : null })
  }
  const hk = PAGE_BY_ID.get('hotkeys')!
  if (clone.value) {
    for (const f of hotkeyFields(clone.value)) {
      const key = f.get() ?? ''
      if (f.label.toLowerCase().includes(q) || key.toLowerCase().replace(/\s/g, '').includes(q.replace(/\s/g, ''))) {
        out.push({ page: hk, label: f.label, highlight: f.label, key: key || null, value: key ? null : 'Not set' })
      }
    }
  }
  // Grouped by page (hotkeys join the Hotkeys page's own matches), so the arrow keys follow the groups.
  const order = allPages.value.map(p => p.id)
  return out.map((r, i) => ({ r, i })).sort((a, b) => order.indexOf(a.r.page.id) - order.indexOf(b.r.page.id) || a.i - b.i).map(x => x.r).slice(0, 40)
})

// A module page's value: on or off.
function pageValue (page: SettingsPage): string | null {
  if (!clone.value || page.group !== 'modules') return null
  const ids = (page.modules ?? []).filter(id => !id.startsWith('apt-'))
  if (!ids.length) return null
  return ids.some(id => isModuleOn(clone.value!, id)) ? 'On' : 'Off'
}

// The lit result: arrow keys move it, Enter opens it.
const lit = shallowRef(0)
watch(query, () => { lit.value = 0 })
// Scrolling the lit row into view sends a mousemove with the mouse still: only a real move takes the lit row.
let lastMouse = ''
function hoverLit (e: MouseEvent, i: number) {
  const at = `${e.screenX},${e.screenY}`
  if (at === lastMouse) return
  lastMouse = at
  lit.value = i
}
function moveLit (by: number) {
  const n = results.value.length
  if (!n) return
  lit.value = (lit.value + by + n) % n
  nextTick(() => mainEl.value?.querySelector('[data-lit]')?.scrollIntoView({ block: 'nearest' }))
}

// Results under their page, in page order; each label split at the match.
const resultGroups = computed(() => {
  const q = query.value.trim().toLowerCase()
  const groups: Array<{ page: SettingsPage, rows: Array<{ r: Result, i: number, parts: [string, string, string] }> }> = []
  results.value.forEach((r, i) => {
    let g = groups.find(x => x.page.id === r.page.id)
    if (!g) groups.push(g = { page: r.page, rows: [] })
    const at = r.label.toLowerCase().indexOf(q)
    const parts: [string, string, string] = at < 0 ? [r.label, '', ''] : [r.label.slice(0, at), r.label.slice(at, at + q.length), r.label.slice(at + q.length)]
    g.rows.push({ r, i, parts })
  })
  return groups
})

function go (r: Result) {
  open(r.page.id)
  clearTimeout(goTimer)
  if (r.highlight) flash(r.highlight)
}

function flash (label: string) {
  clearTimeout(goTimer)
  const needle = label.toLowerCase()
  // Pages render on the next tick, and some load first: find the row by its
  // label and flash it, trying for a second.
  let tries = 0
  const attempt = () => {
    const el = mainEl.value ? findRow(mainEl.value, needle) : null
    if (!el) {
      if (++tries < 20) goTimer = setTimeout(attempt, 60)
      return
    }
    el.scrollIntoView({ block: 'center' })
    el.classList.remove('w-flash')
    el.getBoundingClientRect()
    el.classList.add('w-flash')
  }
  goTimer = setTimeout(attempt, 60)
}
onUnmounted(() => { clearTimeout(goTimer) })

function findRow (root: HTMLElement, needle: string): Element | null {
  const el = [...root.querySelectorAll('[data-setting]')]
    .find(e => (e.getAttribute('data-setting') ?? '').toLowerCase().includes(needle))
  if (el) return el
  // Any text on the page, past its title and description.
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  let n: Node | null
  while ((n = walker.nextNode())) {
    if (n.parentElement?.closest('[data-page-head]')) continue
    if ((n.textContent ?? '').toLowerCase().includes(needle)) return n.parentElement
  }
  return null
}

function onKeydown (e: KeyboardEvent) {
  if (e.defaultPrevented) return
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
    e.preventDefault()
    searchEl.value?.focus()
    searchEl.value?.select()
  }
}

// Esc closes, from anywhere while Settings is up (ui/window-keys); the search
// box's Esc clears it first.
// Ctrl + Z: this window's Undo, unless a field is being typed in or a note's Undo is up (window-keys.ts).
useWindowKeys(() => winEl.value, { close, undo }, { shown: () => props.widget.wmWants === 'show', closeAnywhere: true })

// Ctrl + F also works when nothing inside the window has focus.
function onWindowKey (e: KeyboardEvent) {
  if (props.widget.wmWants !== 'show' || e.defaultPrevented) return
  if (winEl.value?.contains(document.activeElement)) return
  onKeydown(e)
}
onMounted(() => window.addEventListener('keydown', onWindowKey))
onUnmounted(() => window.removeEventListener('keydown', onWindowKey))

// ---------- size (W1): drag the right or bottom edge; remembered ----------
const SIZE_KEY = 'woke.settings.size'
const size = shallowRef<{ w: number, h: number }>({ w: 60, h: 42 })
try {
  const saved = JSON.parse(localStorage.getItem(SIZE_KEY) ?? 'null')
  if (saved && typeof saved.w === 'number' && typeof saved.h === 'number') size.value = saved
} catch {}
const sizeStyle = computed(() => ({
  width: `min(${size.value.w}rem, calc(100vw - 2rem))`,
  // 8rem, not 2rem: the game art's Options crest rises above the title bar and must stay on screen.
  height: `min(${size.value.h}rem, calc(100vh - 8rem))`
}))

let stopResize: (() => void) | null = null
onUnmounted(() => { stopResize?.() })
function startResize (e: PointerEvent, edge: 'e' | 's' | 'se') {
  e.preventDefault()
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16
  const start = { x: e.clientX, y: e.clientY, w: size.value.w, h: size.value.h }
  const move = (ev: PointerEvent) => {
    // The window is centred, so an edge moves half as far as the size grows.
    const w = edge !== 's' ? start.w + (2 * (ev.clientX - start.x)) / rem : start.w
    const h = edge !== 'e' ? start.h + (2 * (ev.clientY - start.y)) / rem : start.h
    size.value = { w: Math.max(40, Math.min(w, window.innerWidth / rem)), h: Math.max(28, Math.min(h, window.innerHeight / rem)) }
  }
  // Ends on letting go, or when the game takes the mouse back (pointer-drag.ts).
  stopResize?.()
  stopResize = followPointer(move, () => {
    stopResize = null
    try { localStorage.setItem(SIZE_KEY, JSON.stringify(size.value)) } catch {}
  })
}
</script>

<style module>
.window {
  position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%);
  /* clip, not hidden: focusing a visually hidden radio (the app icons) must not scroll the window itself. */
  display: flex; flex-direction: column; overflow: clip;
  background: var(--w-panel-solid); color: var(--w-fg);
  border: 1px solid var(--w-line-strong); border-radius: var(--w-r-md); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-md);
  animation: woke-settings-in var(--w-dur-in) var(--w-ease);
}
@keyframes woke-settings-in { from { opacity: 0; margin-top: var(--w-rise); } }
.bar {
  display: flex; align-items: center; gap: var(--w-s3); flex: none;
  padding: var(--w-s2) var(--w-s3); border-bottom: 1px solid var(--w-line); background: var(--w-header-bg);
}
.title { font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-accent); letter-spacing: var(--w-head-track); }
.search {
  flex: 1; max-width: 26rem; display: flex; align-items: center; gap: var(--w-s2); height: 28px; padding: 0 var(--w-s2);
  background: var(--w-panel-2); border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: var(--w-dim);
}
.search:focus-within, .searchOn { border-color: var(--w-accent); }
.nav > .search { flex: none; max-width: none; margin: var(--w-s2) var(--w-s2) var(--w-s1); }
.search input { flex: 1; min-width: 0; background: transparent; color: var(--w-fg); font-size: var(--w-fs-md); outline: none; }
.search input::placeholder { color: var(--w-faint); }
.barEnd { margin-left: auto; display: flex; align-items: center; gap: var(--w-s2); }
.small { font-size: var(--w-fs-sm); }
.body { flex: 1; min-height: 0; display: flex; }
.nav {
  width: 15rem; flex: none; overflow-y: auto; padding: var(--w-s1) var(--w-s2) var(--w-s3);
  border-right: 1px solid var(--w-line); background: var(--w-panel-2); display: flex; flex-direction: column; gap: 1px;
}
.group { font-size: var(--w-fs-caps); font-weight: 600; letter-spacing: 0.08em; text-transform: var(--w-caps-case); color: var(--w-faint); padding: var(--w-s3) var(--w-s2) var(--w-s1); font-family: var(--w-caps-face); }
.sub { font-size: var(--w-fs-xs); color: var(--w-faint); padding: var(--w-s2) var(--w-s2) 2px var(--w-s3); }
.item {
  display: flex; align-items: center; gap: var(--w-s2); min-height: var(--w-row-h); padding: 0 var(--w-s2);
  border-radius: var(--w-r-sm); color: var(--w-dim); cursor: pointer;
}
.item:hover { color: var(--w-fg); background: var(--w-panel-3); }
.item:focus-visible { outline: 1px solid var(--w-accent); }
.active { color: var(--w-fg); background: var(--w-panel-3); box-shadow: inset 2px 0 0 var(--w-accent); }
.dim .name { color: var(--w-faint); }
.icon { width: var(--w-icon-md); height: var(--w-icon-md); flex: none; display: grid; place-items: center; }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.badge { font-size: var(--w-fs-xs); font-weight: 600; color: #fff; background: var(--w-down); border-radius: var(--w-r-pill); padding: 0 6px; line-height: calc(16px * var(--w-text-scale, 1)); }
/* The game look (P5): bronze frame, dark header with a gold fade line, small caps
   group labels, the open page pressed in. */
:global([data-woke-look="game"]) .window { border-color: var(--w-frame); box-shadow: var(--w-frame-shadow); }
:global([data-woke-look="game"]) .bar { position: relative; background: var(--w-head-ground); border-bottom-color: transparent; }
:global([data-woke-look="game"]) .bar::after {
  content: ""; position: absolute; left: 12px; right: 12px; bottom: -1px; height: 1px; pointer-events: none; background: var(--w-gold-fade);
}
:global([data-woke-look="game"]) .title { font-family: var(--w-label); color: var(--w-gold-hi); letter-spacing: 0.04em; }
:global([data-woke-look="game"]) .search { background: var(--w-well); border-color: var(--w-well-line); box-shadow: var(--w-well-shadow); }
:global([data-woke-look="game"]) .search:focus-within, :global([data-woke-look="game"]) .searchOn { border-color: var(--w-frame-hi); }
:global([data-woke-look="game"]) .search input { font-family: var(--w-num); }
:global([data-woke-look="game"]) .group {
  font-family: var(--w-label); font-size: var(--w-fs-md); font-weight: 400; text-transform: none; letter-spacing: 0.04em; color: var(--w-gold);
}
:global([data-woke-look="game"]) .nav { gap: 0; padding: var(--w-s1) 0 var(--w-s3); background: none; }
/* Group heads are the Options window's category bars (poe-content.css). */
:global([data-woke-look="game"]) .group { margin: var(--w-s3) var(--w-s2) var(--w-s1); font-size: var(--w-fs-lg); }
:global([data-woke-look="game"]) .sub { padding: var(--w-s3) var(--w-s4) 2px; font-family: var(--w-label); font-size: var(--w-fs-sm); color: #6f5a43; }
/* Pages read like the Options window's labels: copper Fontin, the open one
   lit cream with the game's copper arrow before it. */
:global([data-woke-look="game"]) .item {
  position: relative; margin: 0; padding: 0 var(--w-s3) 0 28px; min-height: calc(30px * var(--w-text-scale, 1)); gap: 8px;
  border: 0; border-radius: 0; font-family: Fontin, Georgia, serif; font-size: var(--w-fs-lg); color: #ab774c;
}
:global([data-woke-look="game"]) .item:hover { background: none; color: #e7d3a8; }
:global([data-woke-look="game"]) .item .icon { width: 22px; height: 22px; }
:global([data-woke-look="game"]) .active, :global([data-woke-look="game"]) .active:hover { color: #fff3d6; background: none; box-shadow: none; }
:global([data-woke-look="game"]) .active::before {
  content: ""; position: absolute; left: 6px; top: 50%; width: 18px; height: 13px; margin-top: -6px;
  background: var(--art-marker) center / contain no-repeat;
}
:global(:root[data-woke-look="game"]:not([data-woke-art])) .active::before {
  content: "▸"; background: none; width: auto; height: auto; margin-top: -0.65em; left: 10px; color: var(--w-gold); font-size: var(--w-fs-md);
}
/* A module that's off: its icon goes dark, like a skill you can't use. */
:global([data-woke-look="game"]) .dim .icon :is(img, i) { filter: grayscale(1) brightness(0.5); }
:global([data-woke-look="game"]) .dim .name { color: #5e4c39; }
:global([data-woke-look="game"]) .pageTitle { font-family: var(--w-label); font-size: calc(var(--w-fs-xl) * 1.15); color: #e3c48d; }
:global([data-woke-look="game"]) .head { padding-bottom: var(--w-s3); }
:global([data-woke-look="game"]) .headIcon { width: 40px; height: 40px; }
.quit {
  margin-top: var(--w-s4); padding: var(--w-s1) var(--w-s2); text-align: left; color: var(--w-faint); font-size: var(--w-fs-sm);
  border-radius: var(--w-r-sm);
}
.quit:hover { color: var(--w-down); }
.main { position: relative; flex: 1; min-width: 0; overflow-y: auto; padding: var(--w-s4) var(--w-s5) var(--w-s6); display: flex; flex-direction: column; gap: var(--w-s4); }
.head { display: flex; align-items: center; gap: var(--w-s3); }
.headIcon { width: var(--w-icon-lg); height: var(--w-icon-lg); display: grid; place-items: center; flex: none; }
.pageTitle { font-family: var(--w-head); font-size: var(--w-fs-xl); color: var(--w-fg); line-height: 1.2; }
.results { display: flex; flex-direction: column; gap: 1px; }
.result {
  display: flex; align-items: center; gap: var(--w-s2); min-height: var(--w-row-h); padding: 0 var(--w-s2);
  text-align: left; border-radius: var(--w-r-sm); color: var(--w-fg);
}
.result:hover, .result:focus-visible { background: var(--w-panel-3); outline: none; }
.rLabel { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.lit { background: var(--w-panel-3); box-shadow: inset 2px 0 0 var(--w-accent); }
.hit { background: none; color: var(--w-accent); text-decoration: underline 1px; text-underline-offset: 3px; }
.rValue { flex: none; max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--w-num); font-size: var(--w-fs-sm); color: var(--w-dim); }
.rHead {
  display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s2) var(--w-s2) 2px; margin-top: var(--w-s1);
  border-bottom: 1px solid var(--w-line); color: var(--w-accent); font-family: var(--w-caps-face); font-size: var(--w-fs-sm);
}
.rHead .small { margin-left: auto; font-family: var(--w-body); }
:global([data-woke-look="game"]) .rHead { font-family: var(--w-label); color: var(--w-gold); font-size: var(--w-fs-md); }
:global([data-woke-look="game"]) .hit { color: var(--w-gold-hi); }
:global([data-woke-look="game"]) .rValue { color: var(--w-gold); }
:global([data-woke-look="game"]) .lit { background: var(--w-chip-on); box-shadow: inset 2px 0 0 var(--w-gold-hi); }
/* The sidebar's On/Off: a small pressed button in a fixed slot at the row's end. */
.navSw {
  flex: none; width: 2.6em; padding: 0; text-align: center; font-size: var(--w-fs-xs); line-height: calc(18px * var(--w-text-scale, 1));
  color: var(--w-faint); border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: transparent;
}
.navSw:hover { color: var(--w-fg); border-color: var(--w-line-strong); }
.navSwOn { color: var(--w-accent); border-color: var(--w-accent); background: var(--w-accent-soft); }
:global([data-woke-look="game"]) .navSw { font-family: var(--w-label); background: var(--w-chip-ground); border-color: var(--w-chip-line); color: #6f5a43; }
:global([data-woke-look="game"]) .navSwOn { background: var(--w-chip-on); border-color: var(--w-frame-hi); color: var(--w-gold-hi); box-shadow: inset 0 1px 3px rgba(0, 0, 0, 0.7); }
.grip { position: absolute; z-index: 2; }
.gripE { top: 0; right: 0; bottom: 0; width: 6px; cursor: ew-resize; }
.gripS { left: 0; right: 0; bottom: 0; height: 6px; cursor: ns-resize; }
.gripSE { right: 0; bottom: 0; width: 14px; height: 14px; cursor: nwse-resize; }
</style>
