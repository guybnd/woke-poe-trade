<template>
  <!-- Always on (Guy's pick A1, 2026-11-29): what Strictness and prices don't
       decide, from every page, with Reset on what you set. Tidy-up C
       (2026-11-30): by page, art and a reason icon per row, detail on hover. -->
  <div :class="[$style.wrap, { [$style.wide]: anyUnfolded }]" class="w-scroll" data-always-on>
    <div :class="$style.head">
      <span :class="$style.title">Always on</span>
      <WInfo text="Strictness and prices don't decide these: they show (or hide) whatever an item's price says." />
      <div class="flex gap-1" role="tablist" aria-label="Always on" :class="$style.tabs">
        <button type="button" role="tab" :aria-selected="tab === 'shown'" :class="$style.tab" data-always-tab="shown" :title="tabTip('shown')" :aria-label="tabTip('shown')" @click="tab = 'shown'">
          <i class="fas fa-eye" aria-hidden="true" />{{ alwaysCount(lists.shown) }}<span v-if="mineIn(lists.shown)" :class="$style.yours"> · {{ mineIn(lists.shown) }} yours</span>
        </button>
        <button type="button" role="tab" :aria-selected="tab === 'hidden'" :class="$style.tab" data-always-tab="hidden" :title="tabTip('hidden')" :aria-label="tabTip('hidden')" @click="tab = 'hidden'">
          <i class="fas fa-eye-slash" aria-hidden="true" />{{ alwaysCount(lists.hidden) }}<span v-if="mineIn(lists.hidden)" :class="$style.yours"> · {{ mineIn(lists.hidden) }} yours</span>
        </button>
      </div>
    </div>
    <div :class="$style.tools">
      <WChip clickable :active="only" :aria-pressed="only" title="Only what you set yourself" data-always-mine @click="only = !only"><i class="fas fa-user" aria-hidden="true" /> Yours</WChip>
      <WSearchField v-model="query" things="this list" data-always-search />
    </div>
    <WEmpty v-if="!view.pages.length && !view.steps.length" :icon="tab === 'shown' ? 'fas fa-eye' : 'fas fa-eye-slash'">{{ empty }}</WEmpty>
    <section v-for="p in view.pages" :key="p.kind" :class="$style.group" :data-always-group="p.kind">
      <div :class="$style.gh" data-no-item-tip="a loot page's name, not an item">
        <WIcon v-if="p.art" :item="p.art" size="sm" :fallback="REASON.default.icon" /><span>{{ p.name }}</span><span :class="$style.n">{{ p.rows.length }}</span>
      </div>
      <template v-for="r in p.rows" :key="r.key">
      <div :class="$style.row" :data-always-row="r.key" @contextmenu="onMenu($event, r)">
        <!-- 1A (Guy 2026-11-30): a section unfolds its own rows here. -->
        <button v-if="canUnfold(r)" type="button" class="w-icon-btn" :class="$style.caret" :aria-expanded="unfolded.has(r.key)" :aria-label="`${unfolded.has(r.key) ? 'Fold' : 'Unfold'} ${r.name}`" :title="unfolded.has(r.key) ? 'Fold' : 'Unfold its rows here'" data-always-unfold @click="toggleUnfold(r)"><i :class="unfolded.has(r.key) ? 'fas fa-chevron-down' : 'fas fa-chevron-right'" aria-hidden="true" /></button>
        <span v-else :class="$style.caret" />
        <i :class="[REASON[r.reason].icon, $style.why, { [$style.whyMine]: r.mine }]" role="img" :title="`${REASON[r.reason].word}: ${r.why}`" :aria-label="`${REASON[r.reason].word}: ${r.why}`" />
        <WIcon v-if="r.art" :item="r.art" size="sm" fallback="fas fa-square" />
        <button v-if="r.item && r.open" v-item-tip="{ name: r.art ?? r.item }" type="button" :class="$style.name" data-always-name :aria-label="`Open ${r.item} on its page. ${r.why}`" @click="emit('open', { kind: r.kind, item: r.item })">{{ r.item }}</button>
        <span v-else-if="r.item" v-item-tip="{ name: r.art ?? r.item }" :class="$style.name">{{ r.item }}</span>
        <button v-else-if="r.open" type="button" :class="$style.name" data-always-name data-no-item-tip="a section's name, not an item" :title="`${r.why}. Click to open`" @click="emit('open', { kind: r.kind, item: null })">{{ r.name }}</button>
        <span v-else :class="$style.name" data-no-item-tip="a section's name, not an item" :title="r.why">{{ r.name }}</span>
        <span :class="$style.fill" />
        <span v-if="r.count != null" :class="$style.count" :title="r.why">{{ r.count }}</span>
        <span v-if="isSection(r) && r.step" :class="$style.step" :style="{ background: STEP_CSS[r.step], color: r.step >= 3 ? '#140f08' : '#efe4cc' }" :title="`Shows at least ${CSTEP_NAMES[r.step]}`">{{ CSTEP_NAMES[r.step] }}</span>
        <!-- 2C (Guy 2026-11-30): change a section's mode or a row's step right here, or on right-click. -->
        <StateChip v-if="isSection(r)" :model-value="sectionMode(c, r.cat)" :options="SECTION_MODES" :title="r.name" :dflt="sectionMode({ catMode: {} }, r.cat)" data-always-mode @update:model-value="v => setSectionMode(c, r.cat, v)" />
        <StateChip v-else-if="isStepRow(r) && r.item" :model-value="String(r.step ?? 0)" :options="STEP_OPTIONS" :title="r.item" data-always-step @update:model-value="v => setItemStep(c, r.item!, Number(v) as CStep)" />
        <span v-else-if="r.step" :class="$style.step" :style="{ background: STEP_CSS[r.step], color: r.step >= 3 ? '#140f08' : '#efe4cc' }" :title="r.why">{{ CSTEP_NAMES[r.step] }}</span>
        <button v-if="r.mine && r.reset" type="button" class="w-icon-btn" :class="$style.reset" :title="`Reset: back to what Strictness and prices say for ${r.item ?? r.name}`" :aria-label="`Reset ${r.item ?? r.name}`" @click="resetAlways(c, r)"><i class="fas fa-undo" aria-hidden="true" /></button>
      </div>
      <CurrencyTab v-if="unfolded.has(r.key)" :class="$style.unfold" :store="store" :config="config" :kind="r.kind" :only-cat="r.cat" :data-always-unfolded="r.cat" />
      </template>
    </section>
    <!-- O1: pages and sections with their own steps fold into one row. -->
    <div v-if="view.steps.length" :class="[$style.group, $style.row, $style.stepsRow]" data-always-row="ownsteps" :title="stepsTip">
      <i :class="[REASON.steps.icon, $style.why, $style.whyMine]" aria-hidden="true" />
      <span :class="$style.name" data-no-item-tip="a count of sections, not an item">Custom steps on {{ view.steps.length }}</span>
      <span :class="$style.fill" />
      <button type="button" class="w-icon-btn" :class="$style.reset" :title="`Reset all ${view.steps.length} back to All loot's steps: ${view.steps.map(r => r.name).join(', ')}`" :aria-label="`Reset all ${view.steps.length} custom steps`" @click="resetSteps"><i class="fas fa-undo" aria-hidden="true" /></button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { LOOT_STEP_CSS } from './step-css'
import { computed, defineAsyncComponent, ref } from 'vue'
import { WChip, WEmpty, WIcon, WInfo, openMenu, vItemTip } from '../ui'
import type { MenuEntry } from '../ui/layer'
import StateChip from './StateChip.vue'
import { SECTION_MODES } from './section-modes'
import { sectionMode } from './loot-sections'
import type { CStep } from './currency-settings'
import WSearchField from '../ui/WSearchField.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { LootKind } from './loot-sections'
import { CSTEP_NAMES } from './currency-settings'
import { alwaysCount, alwaysOf, byPage, isSection, isStepRow, mineIn, resetAlways, setItemStep, setSectionMode } from './always-on'
import type { AlwaysReason, AlwaysRow } from './always-on'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
}>()
const emit = defineEmits<{
  (e: 'open', at: { kind: LootKind, item: string | null }): void
}>()

// The section's own rows, the same as on its page (loaded on first unfold).
const CurrencyTab = defineAsyncComponent(() => import('./CurrencyTab.vue'))
const unfolded = ref(new Set<string>())
// One at a time: each unfolded section prices its rows like a whole page.
const canUnfold = (r: AlwaysRow) => isSection(r) && r.kind !== 'special' && !!r.count
function toggleUnfold (r: AlwaysRow) {
  unfolded.value = unfolded.value.has(r.key) ? new Set() : new Set([r.key])
}
// Wide only while an unfolded section is on screen (it may have left the list).
const anyUnfolded = computed(() => view.value.pages.some(p => p.rows.some(r => unfolded.value.has(r.key))))
const STEP_CSS = LOOT_STEP_CSS
const REASON: Record<AlwaysReason, { icon: string, word: string }> = {
  default: { icon: 'fas fa-thumbtack', word: 'Default' },
  mine: { icon: 'fas fa-user', word: 'You set it' },
  floor: { icon: 'fas fa-level-up-alt', word: 'Floor' },
  steps: { icon: 'fas fa-sliders-h', word: 'Custom steps' }
}
// An item row's step choices: Hidden to Tink, each in its step's colour.
const STEP_OPTIONS = CSTEP_NAMES.map((label, i) => ({ value: String(i), label, dot: STEP_CSS[i], ...(i === 0 ? { icon: 'fas fa-eye-slash', hollow: true } : {}) }))
const c = computed(() => props.config.presets.currency)
const lists = computed(() => alwaysOf(props.store, props.config).value)
const tab = ref<'shown' | 'hidden'>('shown')
const only = ref(false)
const query = ref('')
const view = computed(() => byPage(lists.value[tab.value], { only: only.value, q: query.value }))
const empty = computed(() => query.value.trim() || only.value ? 'Nothing here matches.' : tab.value === 'shown' ? 'Nothing always shows.' : 'Nothing is hidden by hand.')
function tabTip (t: 'shown' | 'hidden') {
  const n = alwaysCount(lists.value[t])
  const m = mineIn(lists.value[t])
  return `${t === 'shown' ? 'Always shown' : 'Hidden by hand'}: ${n}${m ? `, ${m} you set` : ''}`
}
const stepsTip = computed(() => view.value.steps.map(r => `${r.name}: ${r.why}`).join('\n'))
// Right-click: the same choices as the chip, then Open its page and Reset.
function onMenu (e: MouseEvent, r: AlwaysRow) {
  const items: MenuEntry[] = []
  if (isSection(r)) {
    const now = sectionMode(c.value, r.cat)
    for (const o of SECTION_MODES) items.push({ label: o.label, icon: o.icon, checked: o.value === now, action: () => setSectionMode(c.value, r.cat, o.value) })
  } else if (isStepRow(r) && r.item) {
    const now = r.step ?? 0
    const item = r.item
    CSTEP_NAMES.forEach((label, i) => items.push({ label, checked: i === now, action: () => setItemStep(c.value, item, i as CStep) }))
  }
  if (items.length && (r.open || (r.mine && r.reset))) items.push({ separator: true })
  if (r.open) items.push({ label: 'Open its page', icon: 'fas fa-external-link-alt', action: () => emit('open', { kind: r.kind, item: r.item }) })
  if (r.mine && r.reset) items.push({ label: 'Reset', icon: 'fas fa-undo', action: () => resetAlways(c.value, r) })
  if (items.length) openMenu(e, items)
}
function resetSteps () {
  for (const r of view.value.steps) resetAlways(c.value, r)
}
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px; min-width: 0; max-width: 40rem; }
.wide { max-width: none; }
.head { display: flex; align-items: center; gap: 8px; }
.title { font-family: var(--w-head); font-size: var(--w-fs-lg); }
.tabs { margin-left: auto; }
.tab { display: inline-flex; align-items: center; gap: 5px; font-size: var(--w-fs-xs); padding: 2px 9px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); color: var(--w-dim); cursor: pointer; font-variant-numeric: tabular-nums; }
.tab[aria-selected='true'] { color: var(--w-text); border-color: var(--w-accent); }
.yours { color: var(--w-accent); }
.tools { display: flex; align-items: center; gap: 6px; }
.tools > :last-child { flex: 1 1 auto; min-width: 0; }
.tab:focus-visible, .name:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.group { border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.gh { display: flex; align-items: center; gap: 6px; padding: 3px 9px; font-size: var(--w-fs-xs); color: var(--w-accent); text-transform: uppercase; letter-spacing: .06em; border-bottom: 1px solid var(--w-line); }
.n { margin-left: auto; color: var(--w-faint); }
.row { display: flex; align-items: center; gap: 7px; padding: 2px 9px; border-bottom: 1px solid var(--w-line); min-height: 24px; }
.row:last-child { border-bottom: 0; }
.caret { width: 14px; flex: none; font-size: var(--w-fs-xs); padding: 0; }
.unfold { border-bottom: 1px solid var(--w-line); background: var(--w-panel-2); }
.why { width: 12px; flex: none; text-align: center; font-size: var(--w-fs-xs); color: var(--w-faint); }
.whyMine { color: var(--w-accent); }
.name { background: none; border: 0; padding: 0; text-align: left; color: #e2d3ad; font-size: var(--w-fs-sm); cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
button.name:hover { text-decoration: underline; }
.fill { flex: 1 1 auto; }
.count { color: var(--w-faint); font-size: var(--w-fs-xs); font-variant-numeric: tabular-nums; }
.step { font-size: var(--w-fs-xs); padding: 0 6px; border-radius: 2px; white-space: nowrap; text-shadow: none; }
.reset { opacity: .45; }
.row:hover .reset, .reset:focus-visible { opacity: 1; }
.stepsRow { border-bottom: 1px solid var(--w-line); }
</style>
