<template>
  <!-- PoE 2's loot filter editor: NeverSink's PoE 2 filter at your strictness,
       the Loot tab's rail of loot classes on the left (PoE 1's layout A), the
       picked class's sections, each on its ruler, on the right. -->
  <WPanel title="Loot filter" icon="wisdom" width="52rem" height="36rem" :scroll="false" fill data-loot2-editor @keydown="onKey">
    <template v-if="store.error.value" #banner>
      <WBanner>{{ store.error.value }}<template #actions><WButton size="sm" @click="store.load()">Retry</WButton></template></WBanner>
    </template>
    <template v-else-if="store.newFile.value" #banner>
      <WBanner>Saved as a new filter file. The game only sees new filters after a refresh: in Options › Game, press the refresh button by the item filter list, then pick "{{ stem(state.output) }}".</WBanner>
    </template>
    <div :class="$style.top">
      <span class="text-xs w-dim">Strictness</span>
      <WSegmented :model-value="String(state.ns.level)" :options="levelOptions" data-loot2-level @update:model-value="v => pickLevel(Number(v))" />
      <Loot2StrictMaps :store="store" :state="state" />
      <Loot2StartChip :start="store.leagueStart.value" @off="startOff" />
      <span class="grow" />
      <span class="text-xs w-dim">Style</span>
      <WSelect :model-value="state.ns.style" :options="styleOptions" data-loot2-style @update:model-value="store.setStyle" />
      <span class="text-xs w-faint w-num" :title="store.updateWaiting.value ? `NeverSink ${state.ns.latest} is out` : 'NeverSink\'s PoE 2 filter, from GitHub'">NeverSink {{ state.ns.version ?? '…' }}</span>
      <WButton v-if="store.updateWaiting.value" size="sm" variant="ghost" icon="fas fa-download" @click="store.updateNeverSink()">Update to {{ state.ns.latest }}</WButton>
    </div>
    <div :class="$style.wrap">
      <nav :class="$style.rail" class="w-scroll" aria-label="Loot classes" data-no-item-tip="loot class names, not items">
        <!-- Your rules first: they win over everything below (PoE 1's R1). -->
        <button type="button" :class="$style.cls" :aria-pressed="sel === 'own'" data-loot2-class="own" data-goto-spot="poe2-pages" @click="sel = 'own'">
          <i :class="['fas fa-sliders-h', $style.fa]" aria-hidden="true" />
          <span :class="$style.name">Your rules</span>
          <span :class="$style.state">{{ state.rules.length || '' }}</span>
        </button>
        <button type="button" :class="$style.cls" :aria-pressed="sel === 'always'" data-loot2-class="always" title="What Strictness doesn't decide" @click="sel = 'always'">
          <i :class="['fas fa-thumbtack', $style.fa]" aria-hidden="true" />
          <span :class="$style.name">Always on</span>
          <span :class="$style.state">{{ alwaysMine || '' }}</span>
        </button>
        <button v-for="k in classes" :key="k.id" type="button" :class="$style.cls" :aria-pressed="k.id === sel" :data-loot2-class="k.id" @click="sel = k.id">
          <WIcon v-if="k.art" :item="k.art" :title="k.name" :fallback="k.fa" />
          <i v-else :class="[k.fa, $style.fa]" aria-hidden="true" />
          <span :class="$style.name">{{ k.name }}</span>
          <span :class="$style.state">{{ hiddenIn(k.id) }}</span>
        </button>
        <span :class="$style.gap" />
        <button v-for="p in PAGES" :key="p.id" type="button" :class="$style.cls" :aria-pressed="sel === p.id" :data-loot2-class="p.id" :data-goto-spot="p.id === 'preview' ? 'poe2-preview' : p.id === 'charms' ? 'poe2-charms' : p.id === 'gearranks' ? 'poe2-gear' : undefined" @click="sel = p.id">
          <i :class="[p.fa, $style.fa]" aria-hidden="true" />
          <span :class="$style.name">{{ p.name }}</span>
          <span :class="$style.state">{{ p.id === 'history' && store.history.value.at ? store.history.value.at : '' }}</span>
        </button>
        <button v-if="shadow" type="button" :class="$style.cls" :aria-pressed="sel === SHADOW" data-loot2-class="shadow"
          title="Our own PoE 2 filter, judged beside NeverSink's: where they disagree" @click="sel = SHADOW">
          <i :class="['fas fa-adjust', $style.fa]" aria-hidden="true" />
          <span :class="$style.name">Shadow</span>
          <span :class="$style.state">{{ shadowOpen || '' }}</span>
        </button>
      </nav>
      <Loot2OwnRules v-if="sel === 'own'" :store="store" :state="state" :focus-id="focusRule" />
      <Loot2History v-else-if="sel === 'history'" :store="store" />
      <Loot2Share v-else-if="sel === 'share'" :store="store" :state="state" />
      <Loot2Preview v-else-if="sel === 'preview'" :store="store" @open="openAt" />
      <Loot2Always v-else-if="sel === 'always'" :store="store" :state="state" @open="openAt" @page="id => sel = id" />
      <Loot2Charms v-else-if="sel === 'charms'" :store="store" :state="state" />
      <Loot2Gear v-else-if="sel === 'gearranks'" :store="store" :state="state" />
      <Loot2Weights v-else-if="sel === 'weights'" :store="store" :state="state" />
      <Loot2Style v-else-if="sel === 'style'" :store="store" :state="state" @open="openAt" />
      <div v-else-if="sel === SHADOW && shadow" :class="$style.main" class="w-scroll">
        <Loot2Shadow :shadow="shadow" :state="shadow.state()" />
      </div>
      <div v-else :class="$style.main" class="w-scroll">
        <WSkeleton v-if="store.loading.value && !store.source.value" :rows="5" />
        <template v-else>
          <Loot2Section v-for="s in shown" :key="`${s.type}:${state.ns.level}`" :section="s" :store="store" :state="state" :focus-tier="at?.type === s.type ? at.tier : null" />
          <WEmpty v-if="!shown.length && store.source.value" :art="{ item: 'Orb of Chance' }">NeverSink's filter has no rules here at this strictness.</WEmpty>
        </template>
      </div>
    </div>
    <template #footer>
      <span class="text-xs w-dim" data-loot2-changes>{{ store.changes.value ? `${store.changes.value} change${store.changes.value === 1 ? '' : 's'} of yours` : 'NeverSink as is' }}</span>
      <WButton v-if="store.changes.value" size="sm" variant="ghost" icon="fas fa-undo" title="Back to NeverSink's filter as it is" @click="store.resetAll()">Undo all</WButton>
      <span v-if="store.buildBlocks.value.length" class="text-xs w-faint" data-loot2-build
        title="Rules from your active PoB build, at the top of the filter. Turn them on or off in PoB builds › Filter.">
        <i class="fas fa-diagram-project" /> {{ store.buildBlocks.value.length }} build rule{{ store.buildBlocks.value.length === 1 ? '' : 's' }}
      </span>
      <span class="grow" />
      <template v-if="noAppDone">
        <span class="text-xs w-dim" data-loot2-noapp-saved>Saved {{ noAppDone.name }}, {{ LEVEL_NAMES[noAppDone.level] }}<template v-if="noAppDone.created">. Refresh the item filter list in game to pick it</template></span>
        <WButton v-if="!noAppDone.created" size="sm" variant="ghost" title="Type /itemfilter in chat now to play on the offline copy" data-loot2-noapp-use @click="useNoApp">Use it now</WButton>
      </template>
      <template v-else>
        <span v-if="!store.dirty.value && state.savedSig != null" class="text-xs w-faint">Saved to {{ state.output }}</span>
        <WButton size="sm" variant="ghost" icon="fas fa-file-export" :disabled="!store.doc.value || store.exportingNoApp.value || store.loading.value" data-loot2-noapp
          title="Save a copy: pick its Strictness" @click="pickNoApp">Offline copy</WButton>
        <WInfo :text="NO_APP_HELP" data-loot2-noapp-info />
      </template>
      <WButton v-if="store.pendingReload.value && !store.newFile.value" size="sm" variant="ghost" icon="fas fa-sync" @click="store.reloadInGame()">Reload in game</WButton>
      <WButton size="sm" variant="primary" :disabled="!store.doc.value || store.saving.value || (!store.dirty.value && state.savedSig != null)" data-loot2-save @click="saveAndReload">
        {{ state.savedSig == null ? 'Save filter' : 'Save' }}
      </WButton>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef, watch } from 'vue'
import { WBanner, WButton, WEmpty, WIcon, WInfo, WPanel, WSegmented, WSelect, WSkeleton, openMenu, toast } from '../../ui'
import { choiceLabel, copyChoices } from '../noapp'
import Loot2Section from './Loot2Section.vue'
import Loot2StrictMaps from './Loot2StrictMaps.vue'
import Loot2StartChip from './Loot2StartChip.vue'
import Loot2OwnRules from './Loot2OwnRules.vue'
import Loot2History from './Loot2History.vue'
import Loot2Share from './Loot2Share.vue'
import Loot2Preview from './Loot2Preview.vue'
import Loot2Always from './Loot2Always.vue'
import Loot2Charms from './Loot2Charms.vue'
import Loot2Gear from './Loot2Gear.vue'
import Loot2Weights from './Loot2Weights.vue'
import { charmsCount } from './charms2'
import Loot2Style from './Loot2Style.vue'
import { RULE_TYPE } from '../rules'
import Loot2Shadow from './shadow/Loot2Shadow.vue'
import { activeShadow2 } from './shadow/active'
import { CLASSES2, sectionsOf } from './sections'
import { LEVEL_NAMES, LEVEL_SHORT, STYLES2, styleName } from './levels'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{
  store: Loot2Store
  state: Poe2LootState
  // Alt+F's "Open in editor": the group and step to show.
  focus: { type: string, tier: string } | null
  // What's new's Show me: a rail page to open.
  page?: { id: string } | null
}>()

const stem = (n: string) => n.replace(/\.filter$/i, '')

function startOff () {
  props.store.leagueStartOff()
  toast('League start mode off for this league: Strictness and currency are back to your settings.')
}

// The no-app copy (../noapp.ts): the footer says what it wrote, with Use it
// now, for a little while.
// The "i" beside No-app copy (Guy 2026-12-01: "what does it actually mean").
const NO_APP_HELP = `A frozen copy of your filter for when woke isn't running. Woke never rewrites it, and your woke filter stays as it is.
- NeverSink with your changes and build rules.
- Pick its Strictness as you save it: yours, or looser for weeks off.
- Pick it in the game's item filter list.`
const noAppDone = shallowRef<{ name: string, level: number, created: boolean } | null>(null)
let noAppTimer: ReturnType<typeof setTimeout> | undefined
// Pick the copy's Strictness first (Guy's pick C).
function pickNoApp (e: MouseEvent) {
  openMenu(e, copyChoices(props.state.ns.level).map(c => ({ label: choiceLabel(c, LEVEL_NAMES[c.level]), icon: 'fas fa-file-export', action: () => { exportNoApp(c.level).catch(() => {}) } })))
}
async function exportNoApp (level?: number) {
  const got = await props.store.exportNoApp(level)
  if (!got) return
  noAppDone.value = got
  clearTimeout(noAppTimer)
  noAppTimer = setTimeout(() => { noAppDone.value = null }, 20000)
}
function useNoApp () {
  const name = noAppDone.value?.name
  noAppDone.value = null
  if (name) props.store.useFilter(name)
}
onUnmounted(() => { clearTimeout(noAppTimer) })

const levelOptions = LEVEL_SHORT.map((s, i) => ({ value: String(i), label: s, title: LEVEL_NAMES[i] }))
const styleOptions = STYLES2.map(s => ({ value: s, label: styleName(s) }))

// Only classes NeverSink's file has rules for.
const classes = computed(() => CLASSES2.filter(k => sectionsOf(props.store.sections.value, k.id).length))
// The pages below the loot classes (Guy's lf-pages pick A, 2026-12-01).
const PAGES = [
  { id: 'gearranks', name: 'Gear ranks', fa: 'fas fa-shield-alt' },
  { id: 'weights', name: 'Weights', fa: 'fas fa-balance-scale' },
  { id: 'charms', name: 'Charms', fa: 'fas fa-flask' },
  { id: 'preview', name: 'Preview', fa: 'fas fa-eye' },
  { id: 'style', name: 'Style', fa: 'fas fa-palette' },
  { id: 'history', name: 'History', fa: 'fas fa-history' },
  { id: 'share', name: 'Share', fa: 'fas fa-share-alt' }
]
const OWN_PAGES = new Set(['own', 'always', 'charms', 'gearranks', 'weights', 'history', 'share', 'preview', 'style'])
// Yours among the Always on rows: steps you showed or hid, rules on, charm picks.
const alwaysMine = computed(() => Object.keys(props.state.vis).length + props.state.rules.filter(r => r.on).length + charmsCount(props.state.charms))
const sel = ref('currency')
const focusRule = ref<number | null>(null)
const shown = computed(() => sectionsOf(props.store.sections.value, sel.value))

// A step to open from the Preview or Style page (Alt+F's comes in `focus`).
const localFocus = shallowRef<{ type: string, tier: string } | null>(null)
const at = computed(() => localFocus.value ?? props.focus)
function openAt (f: { type: string, tier: string }) {
  localFocus.value = { ...f }
  goTo(f)
}

watch(() => props.focus, (f) => {
  localFocus.value = null
  goTo(f)
}, { immediate: true })
function goTo (f: { type: string, tier: string } | null) {
  if (!f) return
  if (f.type === RULE_TYPE) {
    sel.value = 'own'
    focusRule.value = Number(f.tier.replace(/^r/, ''))
    return
  }
  const sec = props.store.sections.value.find(s => s.type === f.type)
  if (sec) sel.value = sec.cls
}
watch(classes, (list) => {
  if (list.length && !OWN_PAGES.has(sel.value) && sel.value !== SHADOW && !list.some(k => k.id === sel.value)) sel.value = list[0].id
})

// Shadow mode's page: our own filter beside NeverSink's (WOKEPOET-853).
const SHADOW = 'shadow'
const shadow = activeShadow2
// Items checked in game the two disagree on.
const shadowOpen = computed(() => shadow.value?.state().live.filter(r => r.diff).length ?? 0)

watch(() => props.page, (p) => { if (p) sel.value = p.id })

// A strictness press of yours pauses the tier ladder.
function pickLevel (level: number) {
  props.store.pickByHand(level)
  props.store.setLevel(level)
}

// Ctrl+Z / Ctrl+Y, outside text boxes (they keep their own undo).
function onKey (e: KeyboardEvent) {
  if (!e.ctrlKey || e.altKey || e.shiftKey) return
  const t = e.target as HTMLElement | null
  if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable)) return
  const k = e.key.toLowerCase()
  if (k === 'z') { e.preventDefault(); props.store.undoStep() } else if (k === 'y') { e.preventDefault(); props.store.redoStep() }
}

function hiddenIn (cls: string) {
  const n = sectionsOf(props.store.sections.value, cls).reduce((sum, s) => sum + s.steps.filter(st => st.visibility === 'Hide' && !st.disabled).length, 0)
  return n ? `${n} hidden` : ''
}

async function saveAndReload () {
  const res = await props.store.save()
  // The game only reloads a file it already lists.
  if (res && !res.created) props.store.reloadIfAllowed()
}
</script>

<style module>
.top { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 6px 8px; border-bottom: 1px solid var(--w-line); }
.gap { flex: 1 1 auto; min-height: 8px; }
.wrap { display: flex; flex: 1 1 auto; min-height: 0; }
.rail { flex: 0 0 11rem; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; padding: 6px; border-right: 1px solid var(--w-line); }
.cls { display: flex; align-items: center; gap: 7px; padding: 4px 7px; border: 1px solid transparent; border-radius: var(--w-r-sm); background: none; color: var(--w-text); font-size: var(--w-fs-sm); text-align: left; cursor: pointer; }
.cls:hover { background: var(--w-panel-2); }
.cls[aria-pressed='true'] { border-color: var(--w-accent); background: var(--w-panel-2); }
.cls:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.fa { width: 18px; text-align: center; color: var(--w-dim); flex: none; }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.state { font-size: var(--w-fs-xs); color: var(--w-dim); }
.main { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding: 8px; }
</style>
