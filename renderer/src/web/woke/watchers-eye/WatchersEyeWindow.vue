<template>
  <WPanel size-key="watchers-eye" title="Watcher's Eye finder" :icon="itemArt({ name: WATCHERS_EYE }) ?? undefined" width="34rem" max-height="80vh">
    <div :class="$style.wrap" data-qa="watchers-eye">
      <div :class="$style.row">
        <span class="w-trunc" data-qa="we-source">
          <template v-if="source.build"><span :class="$style.build">{{ source.build }}</span><span v-if="source.note" :class="$style.dim"> · {{ source.note }}</span></template>
          <span v-else :class="$style.dim">{{ source.note }}</span>
        </span>
        <WInfo text="Pick the auras you run, then the mods you want on your Watcher's Eye.
- Auras in your **PoB build** start ticked, marked with a gold dot. Click a chip to drop it.
- **+ Aura**: type to pick another; your build's come first.
- **Saved** keeps the auras and picks under a name, and loads them back.
- A mod matches **any roll**. Tick it and type a number to ask for at least that roll.
- **Price check** runs one trade search for a jewel with all your picks.
- With fewer than all picks needed, **Search on trade** finds jewels with some of them, on the trade site." />
        <span :class="$style.saves">
          <SavedMenu qa="we-setup" :names="savedNames" :current="current ?? undefined" :can-save="shown.size > 0" :suggest-name="defaultName"
            @load="loadSaved" @remove="removeSaved" @save="saveSetup" />
        </span>
      </div>

      <div :class="$style.chips" data-qa="we-auras">
        <WChip v-for="a in shownList" :key="a" clickable active v-item-tip="{ name: a }" data-item-tip
          :data-qa="`we-aura-${a}`" :title="`Remove ${a}`" @click="toggleAura(a)">
          <WIcon :src="itemArt({ name: a }) ?? undefined" fallback="fas fa-circle" size="sm" />{{ a }}<span v-if="fromBuild.has(a)" :class="$style.dot" title="In your PoB build" data-qa="we-build-dot">•</span><i class="fas fa-times" :class="$style.x" />
        </WChip>
        <div :class="$style.add" @focusout="onAddBlur">
          <input v-if="adding" ref="addBox" v-model="addText" class="w-input" :class="$style.addInput" placeholder="Aura" aria-label="Add aura" data-qa="we-add-aura"
            @input="addOpen = true; addAt = 0" @keydown.down.prevent="moveAdd(1)" @keydown.up.prevent="moveAdd(-1)"
            @keydown.enter.prevent="addOpen && pickAdd(addList[addAt])" @keydown.esc.stop="closeAdd">
          <WButton v-else size="sm" variant="ghost" icon="fas fa-plus" :class="$style.addBtn" title="Add an aura" data-qa="we-add-open" @click="openAdd">Aura</WButton>
          <div v-if="adding && addOpen && addList.length" :class="$style.drop" role="listbox" data-qa="we-add-list">
            <button v-for="(a, i) in addList" :key="a" type="button" role="option" :aria-selected="i === addAt" tabindex="-1"
              :class="[$style.opt, { [$style.optOn]: i === addAt }]" v-item-tip="{ name: a }" data-item-tip :data-qa="`we-add-${a}`"
              @mousedown.prevent @mouseenter="addAt = i" @click="pickAdd(a)">
              <WIcon :src="itemArt({ name: a }) ?? undefined" fallback="fas fa-circle" size="sm" /><span>{{ a }}</span>
              <span v-if="fromBuild.has(a)" :class="$style.dot" title="In your PoB build">•</span>
            </button>
          </div>
        </div>
      </div>

      <JewelLoad v-if="!mods.length" qa="we-list" :failed="failed" :value="false" @retry="loadMods" />
      <div v-else-if="!groups.length" :class="$style.dim">Add an aura to see its mods.</div>

      <section v-for="g in groups" :key="g.aura" :ref="el => groupRef(g.aura, el)" :class="$style.sec" data-qa="we-group">
        <div :class="$style.head">
          <WIcon :src="itemArt({ name: g.aura }) ?? undefined" fallback="fas fa-circle" size="sm" />
          <span v-item-tip="{ name: g.aura }" data-item-tip>{{ g.aura }}</span>
          <span :class="$style.count">{{ g.mods.length }}</span>
        </div>
        <div v-for="m in g.mods" :key="m.id" :class="[$style.mrow, { [$style.on]: picked(m), [$style.focus]: marked === m.id }]"
          role="checkbox" :aria-checked="picked(m)" :aria-label="m.line" tabindex="0" data-qa="we-mod"
          @click="toggle(m)" @keydown.enter.prevent="toggle(m)" @keydown.space.prevent="toggle(m)">
          <span :class="$style.box" />
          <span v-mod-tip="modTip(m)" :class="$style.line" data-qa="we-line">{{ parts(m).text }}</span>
          <span :class="$style.cell" data-qa="we-cell">
            <input v-if="picked(m) && m.tunable" :class="$style.min" class="w-input w-num" inputmode="decimal" :placeholder="String(m.ranges[0].lo)"
              :value="minOf(m) ?? ''" :title="`At least this roll (${m.ranges[0].lo} to ${m.ranges[0].hi}). Empty: any roll.`" :aria-label="`Lowest roll, ${m.ranges[0].lo} to ${m.ranges[0].hi}`" data-qa="we-min"
              @click.stop @keydown.stop @change="setMin(m, ($event.target as HTMLInputElement).value)">
            <span v-else :class="$style.range" data-qa="we-range">{{ parts(m).range }}</span>
          </span>
        </div>
      </section>
    </div>
    <template #footer>
      <div ref="bar" :class="$style.bar" data-qa="we-bar">
        <JewelFoot qa="we" :rule="rule" :tip="ruleTip" :clearable="active.length > 0" :can-search="active.length > 0"
          :search-label="priceMode ? 'Price check' : 'Search on trade'" :search-tip="searchTip" :external="!priceMode"
          :get-link="tradeUrl" :suggest-name="tradeName" @clear="clearPicks" @search="search">
          <WSegmented v-if="active.length >= 2" :model-value="String(need)" :options="matchOptions" data-qa="we-match"
            @update:model-value="config.atLeast = Number($event)" />
          <template #extra>
            <WButton size="sm" variant="ghost" icon="fas fa-up-right-from-square" :disabled="!active.length" title="Open on the trade site"
              aria-label="Open on the trade site" data-qa="we-trade" @click="openTrade" />
          </template>
        </JewelFoot>
      </div>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
// The Watcher's Eye finder: tick your auras (the PoB build's start ticked),
// see every mod Watcher's Eye can roll for them, pick some, and price a jewel
// with them, in the price check or on the trade site. PoE 1 only.
import { computed, nextTick, shallowRef, watch } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import { AppConfig, poeWebApi, saveConfig } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import { WButton, WChip, WIcon, WInfo, WPanel, WSegmented, itemArt, vItemTip } from '../ui'
import { vModTip } from '../ui/tooltip/mod-line-tip'
import type { ModLine } from '../ui/tooltip/mod-line-tip'
import { openPriceCheck } from '../ui/tooltip/item-price-check'
import { loadTipUniques } from '../ui/tooltip/item-tip'
import { priceCheckTradeStatus } from '../shared/trade-status'
import { useActiveBuild } from '../pob-builds/active'
import { loadoutOf } from '../pob-builds/build-model'
import JewelFoot from '../megalo/JewelFoot.vue'
import JewelLoad from '../megalo/JewelLoad.vue'
import SavedMenu from '../megalo/SavedMenu.vue'
import { WATCHERS_EYE, WATCHERS_EYE_BASE, WE_AURAS, WE_MAX_MODS, auraOfGem, byAura, clampMin, weItemText, weMods, weRowParts, weTradeQuery } from './mods'
import type { WeAura, WeMod } from './mods'
import { weStatId } from './trade'
import type { WatchersEyeWidget } from './widget'

const props = defineProps<{ config: WatchersEyeWidget }>()
const config = props.config

const leagues = useLeagues()
const active$ = useActiveBuild()

// ---- the mod list: grey rows while reading, a strip with Try again on failure ----
const mods = shallowRef<WeMod[]>([])
const failed = shallowRef<string | null>(null)
const FAILED = "Couldn't read Watcher's Eye's mods from the item data."
function loadMods () {
  failed.value = null
  loadTipUniques().then(u => {
    const v = u?.[WATCHERS_EYE]?.v ?? []
    mods.value = weMods(v.flatMap(r => r.e ?? []))
    if (!mods.value.length) failed.value = FAILED
  }).catch(() => { failed.value = FAILED })
}
loadMods()

// ---- auras ----
const fromBuild = computed(() => {
  const d = active$.details.value
  const out = new Set<WeAura>()
  if (!d) return out
  const set = loadoutOf(d, active$.level.value, active$.act.value, active$.loadout.value).skillSet?.item
  for (const g of set?.groups ?? []) {
    if (!g.enabled) continue
    for (const gem of g.gems) {
      if (!gem.enabled || gem.support) continue
      const a = auraOfGem(gem.name)
      if (a) out.add(a)
    }
  }
  return out
})
const shown = computed(() => new Set<string>([
  ...[...fromBuild.value].filter(a => !config.offAuras.includes(a)),
  ...config.auras
]))
// The head line names the build once; its auras are the chips under it.
const source = computed<{ build: string | null, note: string }>(() => {
  const path = active$.relPath.value
  if (!path) return { build: null, note: 'No PoB build in use: add the auras you run.' }
  const name = path.replace(/\.xml$/i, '').split(/[/\\]/).pop() ?? path
  if (!active$.details.value) return { build: null, note: `Reading ${name}…` }
  const n = fromBuild.value.size
  return { build: name, note: n ? `${n} aura${n === 1 ? '' : 's'}` : "runs no aura Watcher's Eye has mods for" }
})

function toggleAura (a: WeAura) {
  if (shown.value.has(a)) {
    config.auras = config.auras.filter(x => x !== a)
    if (fromBuild.value.has(a) && !config.offAuras.includes(a)) config.offAuras = [...config.offAuras, a]
  } else {
    config.offAuras = config.offAuras.filter(x => x !== a)
    if (!fromBuild.value.has(a)) config.auras = [...config.auras, a]
  }
}
function showAura (a: WeAura) {
  if (!shown.value.has(a)) toggleAura(a)
}

const groups = computed(() => byAura(mods.value, [...shown.value]))
const shownList = computed(() => WE_AURAS.filter(a => shown.value.has(a)))

// ---- + Aura: opens a type-to-pick box in its place, your build's auras first ----
const adding = shallowRef(false)
const addBox = shallowRef<HTMLInputElement | null>(null)
const addText = shallowRef('')
const addOpen = shallowRef(false)
const addAt = shallowRef(0)
const addList = computed(() => {
  const q = addText.value.trim().toLowerCase()
  const left = WE_AURAS.filter(a => !shown.value.has(a) && (!q || a.toLowerCase().split(' ').some(w => w.startsWith(q)) || a.toLowerCase().startsWith(q)))
  return [...left.filter(a => fromBuild.value.has(a)), ...left.filter(a => !fromBuild.value.has(a))]
})
async function openAdd () {
  adding.value = true
  addOpen.value = true
  addAt.value = 0
  await nextTick()
  addBox.value?.focus()
}
function closeAdd () {
  adding.value = false
  addOpen.value = false
  addText.value = ''
  addAt.value = 0
}
function moveAdd (d: number) {
  addOpen.value = true
  const n = addList.value.length
  if (n) addAt.value = (addAt.value + d + n) % n
}
function pickAdd (a: WeAura | undefined) {
  if (!a) return
  showAura(a)
  addText.value = ''
  addAt.value = 0
}
// Only the box losing focus closes it (the + Aura button leaving as the box
// opens loses focus too).
function onAddBlur (e: FocusEvent) {
  if (e.target !== addBox.value) return
  if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) closeAdd()
}

// ---- picks ----
const byId = computed(() => new Map(mods.value.map(m => [m.id, m])))
// Picks of auras still ticked, in list order.
const active = computed(() => config.picks.filter(p => { const m = byId.value.get(p.id); return m && shown.value.has(m.aura) }))
function picked (m: WeMod): boolean { return config.picks.some(p => p.id === m.id) }
function minOf (m: WeMod): number | null { return clampMin(m, config.picks.find(p => p.id === m.id)?.min) }
function parts (m: WeMod) { return weRowParts(m) }
function toggle (m: WeMod) {
  config.picks = picked(m) ? config.picks.filter(p => p.id !== m.id) : [...config.picks, { id: m.id, min: null }]
}
function setMin (m: WeMod, raw: string) {
  const n = raw.trim() === '' ? null : Number(raw.replace(',', '.'))
  const min = clampMin(m, n)
  config.picks = config.picks.map(p => p.id === m.id ? { ...p, min } : p)
}
function clearPicks () {
  config.picks = config.picks.filter(p => !active.value.includes(p))
  config.atLeast = null
}
// "At least 1, 2 or 3" of the picks (a jewel rolls 3 aura mods at most),
// 2 unless changed. Never more than the picks shown; the saved choice is kept
// as it is (a build still loading shows fewer picks for a moment).
const DEFAULT_NEED = 2
const need = computed(() => Math.max(1, Math.min(config.atLeast ?? DEFAULT_NEED, WE_MAX_MODS, active.value.length)))
// Fewer than all picks: a count search, which the price check can't do.
const atLeast = computed(() => need.value < active.value.length ? need.value : null)
// The price check reads the jewel's text in the client's language; this text is English.
const english = computed(() => AppConfig().language === 'en')
// The main button: Price check with all picks needed (English client), else
// the trade site's count search. Never greyed for the Need setting.
const priceMode = computed(() => atLeast.value == null && english.value)
const matchOptions = computed(() => [1, 2, 3].map(n => ({
  value: String(n),
  label: String(n),
  title: n > active.value.length ? `Pick ${n} mods for this` : `A jewel with at least ${n} of the picked mods`,
  attrs: { 'data-qa': `we-need-${n}`, ...(n > active.value.length ? { disabled: '' } : {}) } as Record<string, string>
})))
const rule = computed(() => active.value.length ? { text: `${need.value} of ${active.value.length}` } : null)
const ruleTip = computed(() => {
  const n = active.value.length
  if (!n) return 'Pick mods to search.'
  if (n === 1) return "A Watcher's Eye with the picked mod."
  return need.value >= n ? `A Watcher's Eye with all ${n} picked mods.` : `A Watcher's Eye with at least ${need.value} of the ${n} picked mods.`
})
const searchTip = computed(() => {
  if (!active.value.length) return 'Pick mods to search'
  if (priceMode.value) return "One trade search for a Watcher's Eye with all picked mods, in the price check"
  return english.value
    ? `Opens the trade site: at least ${need.value} of the ${active.value.length} picks`
    : 'Opens the trade site with these mods (the price check needs the English game client)'
})

// ---- saved setups ----
// The setup loaded or saved last, while nothing changed since.
const current = shallowRef<string | null>(null)
const savedNames = computed(() => config.saved.map(s => s.name))
// A name to start from, so Save keeps the setup even if no name is typed.
function defaultName (): string {
  const auras = shownList.value.join(', ')
  const n = active.value.length
  const base = n ? `${auras} · ${n} mod${n === 1 ? '' : 's'}` : auras
  // Never over another saved setup: a typed name may replace one, this one won't.
  let name = base
  for (let i = 2; config.saved.some(s => s.name === name); i++) name = `${base} (${i})`
  return name
}
function saveSetup (typed: string) {
  const name = typed.trim() || defaultName()
  if (!name) return
  const entry = { name, auras: [...shownList.value], picks: active.value.map(p => ({ ...p })), atLeast: need.value }
  config.saved = [...config.saved.filter(s => s.name !== name), entry].sort((a, b) => a.name.localeCompare(b.name))
  setCurrent(name)
  // To disk now: the overlay otherwise saves only when it loses focus or
  // quits cleanly, and a restart in between would lose the setup.
  saveConfig()
}
function loadSaved (name: string) {
  const s = config.saved.find(s => s.name === name)
  if (!s) return
  const want = new Set(s.auras)
  config.auras = s.auras.filter(a => !fromBuild.value.has(a as WeAura))
  config.offAuras = [...fromBuild.value].filter(a => !want.has(a))
  config.picks = s.picks.map(p => ({ ...p }))
  config.atLeast = s.atLeast
  setCurrent(name)
}
function removeSaved (name: string) {
  config.saved = config.saved.filter(s => s.name !== name)
  if (current.value === name) current.value = null
  saveConfig()
}
// What the setup looks like when saved or loaded: a change after that drops the name.
let currentShape = ''
const shape = () => JSON.stringify([shownList.value, active.value, config.atLeast])
function setCurrent (name: string) { current.value = name; currentShape = shape() }
watch(shape, (now) => { if (current.value && now !== currentShape) current.value = null })

// ---- the row the search palette asked for ----
const sections = new Map<string, HTMLElement>()
function groupRef (aura: string, el: unknown) { if (el instanceof HTMLElement) sections.set(aura, el); else sections.delete(aura) }
const marked = shallowRef<string | null>(null)
watch([() => config.focus, mods], async ([focus]) => {
  if (!focus) return
  if (!mods.value.length) { if (failed.value) config.focus = null; return }
  config.focus = null
  let aura: WeAura | null = null
  if (focus.startsWith('aura:')) {
    aura = (WE_AURAS as readonly string[]).includes(focus.slice(5)) ? focus.slice(5) as WeAura : null
  } else if (focus.startsWith('mod:')) {
    const m = byId.value.get(focus.slice(4))
    if (m) {
      aura = m.aura
      if (!picked(m)) toggle(m)
      marked.value = m.id
    }
  }
  if (!aura) return
  showAura(aura)
  await nextTick()
  sections.get(aura)?.scrollIntoView({ block: 'start' })
}, { immediate: true })

// ---- searching ----
const picksFor = () => active.value.map(p => ({ id: p.id, min: p.min ?? null }))
const bar = shallowRef<HTMLElement | null>(null)

function search () {
  if (priceMode.value) priceCheck()
  else openTrade()
}

function priceCheck () {
  // The price check opens by the main button, as a click on it would.
  const r = bar.value?.querySelector('[data-qa="we-search"]')?.getBoundingClientRect()
  const at = r ? { x: window.screenX + r.x + r.width / 2, y: window.screenY + r.y + r.height / 2 } : { x: window.screenX, y: window.screenY }
  openPriceCheck({ name: WATCHERS_EYE, text: weItemText(mods.value, picksFor()) }, at).catch(() => {})
}

// The trade site's search for the picks with the Need rule, '' with no league.
function tradeUrl (): string {
  const league = leagues.selectedId.value
  if (!league) return ''
  const q = weTradeQuery(mods.value, picksFor(), weStatId, { atLeast: atLeast.value, status: priceCheckTradeStatus().option })
  const host = poeWebApi()
  // The international site takes English names, a regional one its own.
  if (host !== 'www.pathofexile.com') {
    q.query.name = ITEM_BY_REF('UNIQUE', WATCHERS_EYE)?.[0]?.name ?? WATCHERS_EYE
    q.query.type = ITEM_BY_REF('ITEM', WATCHERS_EYE_BASE)?.[0]?.name ?? WATCHERS_EYE_BASE
  }
  return `https://${host}/trade/search/${encodeURIComponent(league)}?q=${encodeURIComponent(JSON.stringify(q))}`
}
function tradeName (): string { return `${WATCHERS_EYE}: ${defaultName()}` }

function openTrade () {
  const url = tradeUrl()
  if (url) window.open(url)
}

// ---- tooltip: the full line with its numbers ----
function modTip (m: WeMod): ModLine {
  return {
    head: `Watcher's Eye · ${m.aura}`,
    text: m.line,
    notes: [
      m.ranges.length ? `Rolls ${m.ranges.map(r => `${r.lo} to ${r.hi}`).join(', ')}.` : 'A fixed roll.',
      `Only while you have ${m.aura} up.`,
      weStatId(m) ? null : 'Not found on the trade site: left out of the trade search.'
    ]
  }
}
</script>

<style module>
.wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; font-size: var(--w-fs-sm); }
.row { display: flex; align-items: center; gap: 8px; min-width: 0; }
.saves { display: inline-flex; align-items: center; gap: 4px; margin-left: auto; flex: none; }
.build { color: var(--w-gold-hi); }
.dim { color: var(--w-dim); }
.chips { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; }
.chips :global(.w-chip) { display: inline-flex; align-items: center; gap: 4px; }
.dot { color: var(--w-gold-hi); margin-left: 1px; line-height: 1; }
.x { font-size: 0.75em; opacity: 0.6; margin-left: 2px; }
/* The + Aura button and its box take the same room: opening it moves nothing. */
.add { position: relative; flex: none; width: 6.5rem; }
.addBtn { width: 100%; justify-content: center; }
.addInput { width: 100%; box-sizing: border-box; }
.drop { position: absolute; z-index: 5; top: calc(100% + 2px); left: 0; min-width: 14rem; max-height: 16rem; overflow-y: auto; background: var(--w-panel-solid-base); border: 1px solid var(--w-frame, var(--w-line)); display: grid; padding: 2px 0; }
.opt { display: flex; align-items: center; gap: 6px; padding: 3px 8px; text-align: left; color: var(--w-fg); background: none; border: 0; cursor: pointer; }
.opt .dot { margin-left: auto; }
.optOn { background: var(--w-well); }
.sec { display: grid; gap: 1px; scroll-margin-top: 4px; }
.head { display: flex; align-items: center; gap: 6px; color: var(--w-label); border-bottom: 1px solid var(--w-line); padding-bottom: 2px; }
.count { color: var(--w-dim); font-size: 0.85em; }
.mrow { display: flex; align-items: center; gap: 8px; min-height: 24px; padding: 1px 4px; cursor: pointer; border-bottom: 1px solid var(--w-line-soft); }
.mrow:hover, .mrow:focus-visible { background: var(--w-well); outline: none; }
.mrow.on { background: var(--w-well); }
.mrow.focus { box-shadow: inset 2px 0 0 var(--w-gold-hi); }
.box { flex: none; width: 11px; height: 11px; border: 1px solid var(--w-chip-line, var(--w-line)); }
.mrow.on .box { background: var(--w-gold-hi); border-color: var(--w-gold-hi); }
.line { flex: 1 1 auto; min-width: 0; color: var(--w-r-magic, #8888ff); }
/* The range, or the Min box once ticked: one fixed cell, so the row keeps its size. */
.cell { flex: none; width: 3.6rem; height: calc(20px * var(--w-text-scale, 1)); display: flex; align-items: center; justify-content: flex-end; }
.range { color: var(--w-dim); font-variant-numeric: tabular-nums; white-space: nowrap; }
.min { width: 100%; height: 100%; box-sizing: border-box; text-align: right; }
.bar { flex: 1 1 auto; width: 100%; min-width: 0; }
/* The panel's footer has its own rule and padding: the shared bar's are dropped here. */
.bar > div { padding-bottom: 0; }
.bar [data-qa="we-foot"] { border-top: 0; padding-top: 0; }
</style>
