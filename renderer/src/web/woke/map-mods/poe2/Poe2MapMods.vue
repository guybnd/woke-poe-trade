<template>
  <!-- PoE 2's Map mods window (Guy's picks A, 2026-11-30): PoE 1's layout, with
       a Waystones and a Tablets tab. Left: rate mods, each row showing what the
       mod adds. Right: the stash search and, on waystones, its minimums. Juice
       (pick B, 2026-12-01): tablet and waystone mods by what you want more of. Trials: your own trial modifier ratings. -->
  <WPanel :title="config.wmTitle || 'Map mods'" icon="map" width="60rem" max-height="85vh" :scroll="false" fill>
    <template #tabs>
      <WTabs :model-value="state.tab" :options="TAB_LIST" @update:model-value="state.tab = $event as Poe2Tab" />
    </template>
    <!-- The Planner tab (Guy picked Build on the feature map, 2026-12-01). -->
    <Poe2Planner v-if="state.tab === 'planner'" :state="state" />
    <Poe2Juice v-else-if="state.tab === 'juice'" :state="state" />
    <Poe2Trials v-else-if="state.tab === 'trials'" :state="state" />
    <Poe2ExpeditionTab v-else-if="state.tab === 'expedition'" :config="config" />
    <div v-else :class="$style.split" data-testid="poe2-map-mods">
      <div :class="$style.left">
        <div :class="$style.tools">
          <div class="flex items-center gap-2 w-full">
            <WField v-model="search" type="search" icon="fas fa-search" :placeholder="tab === 'waystone' ? 'Find a waystone mod' : 'Find a tablet mod'" class="flex-1" />
            <WSegmented v-model="filter" :options="filterOptions" title="Which mods to list" />
          </div>
          <!-- Build weaknesses rated together, as PoE 1's presets (WOKEPOET-865). -->
          <div v-if="tab === 'waystone'" class="flex items-center gap-1 flex-wrap w-full" data-testid="poe2-waystone-presets" data-goto-spot="poe2-presets">
            <button type="button" :class="$style.fold" :aria-expanded="presetsOpen" title="Groups of mods rated together"
              @click="presetsOpen = !presetsOpen">
              Presets <i class="fas" :class="presetsOpen ? 'fa-chevron-up' : 'fa-chevron-down'" />
            </button>
            <button v-for="p in shownPresets" :key="p.preset.id" type="button"
              :class="[$style.preset, $style[p.rating]]" :title="`${p.preset.why}. Click: Care → Bad → off`"
              @click="cyclePreset(p.preset, p.rating)">{{ p.preset.label }}</button>
            <button v-if="!presetsOpen && presets.length > shownPresets.length" type="button" :class="$style.preset"
              @click="presetsOpen = true">+{{ presets.length - shownPresets.length }}</button>
          </div>
          <div v-if="tab === 'tablet'" class="flex items-center gap-1 flex-wrap w-full" data-testid="poe2-tablet-types">
            <WChip v-for="t in tabletTypes" :key="t.value" clickable :active="(state.tablet.type ?? '') === t.value"
              :title="t.value ? `Mods that roll on a ${t.value} Tablet` : 'Mods on every tablet type'"
              @click="state.tablet.type = t.value || null">
              <WIcon v-if="t.value" :item="`${t.value} Tablet`" size="sm" />{{ t.label }}
            </WChip>
          </div>
        </div>
        <div :class="$style.list" class="w-scroll">
          <WEmpty v-if="!data" icon="fas fa-spinner">Loading the mod list…</WEmpty>
          <template v-for="row in rows" v-else :key="row.kind === 'head' ? `head:${row.rating}` : row.matcher">
            <div v-if="row.kind === 'head'" :class="[$style.groupHead, $style[row.rating]]">{{ RATE_HEAD[row.rating] }} · {{ row.count }}</div>
            <div v-else :class="$style.row" data-poe2-mod>
              <WRateChip :rating="ratings[row.matcher] ?? 'ok'" @rate="setRating(row.matcher, $event)" />
              <span v-mod-tip="tipOf(row.matcher)" class="flex-1 min-w-0" :class="{ 'w-dim': !ratings[row.matcher] }">
                {{ modText(row.matcher) }}<span v-if="onlyOn(row.matcher)" :class="$style.tag">{{ onlyOn(row.matcher) }}</span>
              </span>
              <RewardIcons v-if="rewardsOf(row.matcher)" :rewards="rewardsOf(row.matcher)!" />
              <span v-if="regex.tokens[row.matcher]" :class="$style.cost"
                :title="`Searched as &quot;${regex.tokens[row.matcher]}&quot;, ${tokenCost(regex.tokens[row.matcher])} characters`">{{ regex.tokens[row.matcher] }}</span>
              <span v-else-if="regex.dropped.includes(row.matcher)" class="w-warn text-xs" title="Left out to fit the search">trimmed</span>
            </div>
          </template>
          <WEmpty v-if="data && !rows.length" icon="fas fa-search">No mods here.</WEmpty>
        </div>
      </div>

      <div :class="$style.right" class="w-scroll">
        <section :class="$style.pane" data-testid="poe2-stash-search">
          <span class="w-group-label" style="padding: 0;">Stash search</span>
          <div class="flex items-center gap-2 text-xs">
            <span class="w-dim">Lights up</span>
            <WSegmented :model-value="tabState.highlight" :options="highlightOptions"
              title="Which items the search lights up in the stash"
              @update:model-value="tabState.highlight = $event as 'good' | 'bad'" />
          </div>
          <code :class="[$style.regex, { 'w-dim': !regex.text }]" :title="regex.text">{{ regex.text || emptyText }}</code>
          <div :class="$style.meter">
            <span :class="$style.bar"><span :class="{ [$style.over]: regex.tooLong }" :style="{ width: meterWidth }" /></span>
            <span class="w-num" :class="regex.tooLong ? 'w-down' : 'w-dim'">{{ regex.length }} / {{ MAX_SEARCH_LENGTH }}</span>
          </div>
          <div v-if="regex.tooLong" class="w-down text-xs">Too long by {{ regex.length - MAX_SEARCH_LENGTH }}.</div>
          <div v-else-if="regex.dropped.length" class="w-warn text-xs" :title="regex.dropped.join('\n')">
            Left out {{ regex.dropped.length }} to fit: {{ regex.dropped.slice(0, 3).join(', ') }}{{ regex.dropped.length > 3 ? '…' : '' }}
          </div>
          <div v-if="regex.missing.length" class="w-warn text-xs">No unique text found for: {{ regex.missing.join(', ') }}</div>
          <div class="flex items-center gap-2 flex-wrap">
            <WButton size="sm" variant="primary" :icon="copied ? 'fas fa-check' : 'far fa-copy'" :disabled="!regex.text" @click="copy">Copy</WButton>
            <WButton size="sm" icon="fas fa-search" :disabled="!regex.text" title="Type it into the open stash's search box" @click="paste">Paste in stash</WButton>
            <span class="flex-1" />
            <WChip clickable :active="tabState.autoTrim" title="When the search is too long, leave out wanted mods first, then avoided ones, longest first"
              @click="tabState.autoTrim = !tabState.autoTrim">
              <i class="fas fa-cut" /> Trim to fit
            </WChip>
          </div>
        </section>

        <section v-if="tab === 'waystone'" :class="$style.pane" data-testid="poe2-waystone-mins">
          <span class="w-group-label" style="padding: 0;">Rewards</span>
          <div v-if="skipMins" class="w-dim text-xs" data-testid="poe2-mins-skip-note">Minimums apply to Waystones to run, so they are off while the search lights up Waystones to skip.</div>
          <div v-else class="w-dim text-xs">What a waystone must have. Minimums apply to Waystones to run: the stash search lights up only waystones that meet every one<template v-if="config.hotkey">, and the <WKbd :keys="config.hotkey" /> card shows them</template>.</div>
          <!-- A disabled fieldset turns every field in it off. -->
          <fieldset :disabled="skipMins" :class="[$style.minsSet, { [$style.minsOff]: skipMins }]">
            <table :class="$style.rw">
              <tbody>
                <tr v-for="key in WAYSTONE_MINS" :key="key">
                  <td><RewardIcons :rewards="{ [MIN_REWARD[key]]: null }" />{{ MIN_WORD[key] }}</td>
                  <td>
                    <WField type="number" :model-value="state.waystone.mins[key] ?? ''" placeholder="–" :suffix="key === 'revives' ? '' : '%'"
                      :label="MIN_TITLE[key]" :class="$style.min" @update:model-value="setMin(key, $event)" />
                  </td>
                </tr>
              </tbody>
            </table>
          </fieldset>
        </section>
      </div>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { pushHostConfig } from '@/web/Config'
import { WPanel, WButton, WChip, WEmpty, WField, WIcon, WKbd, WSegmented, WTabs } from '../../ui'
import WRateChip from '../../ui/WRateChip.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { useCopy } from '../../ui/copy'
import { GOTO_TARGETS } from '../../tab-bar/goto-targets'
import { useGoto } from '../../tab-bar/goto'
import { RATE_HEAD, modListRows, nextPresetRating } from '../rules'
import type { ModRating } from '../rules'
import { MAX_SEARCH_LENGTH, tokenCost } from '../regex'
import type { MapModsWidget } from '../widget'
import { mapModsPasteText } from '../widget'
import Poe2Juice from './Poe2Juice.vue'
import Poe2Trials from './Poe2Trials.vue'
import Poe2ExpeditionTab from './Poe2ExpeditionTab.vue'
import RewardIcons from './RewardIcons.vue'
import { tabletTip, waystoneTip } from './mod-tips'
import Poe2Planner from './Poe2Planner.vue'
import { loadWaystoneData, poe2State, waystoneData } from './state'
import type { Poe2ModKind, Poe2Tab } from './state'
import { WAYSTONE_PRESETS, familyKey, waystonePresetRating, withPreset, withRating } from './waystone-rules'
import type { RewardKey, TabletMod, WaystoneFamily, WaystonePreset } from './waystone-rules'
import { useFold } from '../../ui/fold'
import { MIN_TITLE, MIN_WORD, WAYSTONE_MINS, TABLET_MIN_TOKEN, waystoneSearch } from './waystone-regex'
import type { WaystoneMin } from './waystone-regex'

const props = defineProps<{ config: MapModsWidget }>()

const state = computed(() => poe2State(props.config))
// The mod tab in use: the Planner keeps the waystone list's search; Juice and
// Trials keep the last mod tab's for the paste hotkey, saved so a restart on
// either doesn't swap it for the waystone search.
const isKind = (t: Poe2Tab): t is Poe2ModKind => t === 'waystone' || t === 'tablet'
watch(() => state.value.tab, t => { if (isKind(t) && state.value.kind !== t) state.value.kind = t }, { immediate: true })
const tab = computed<Poe2ModKind>(() => isKind(state.value.tab) ? state.value.tab : state.value.tab === 'planner' ? 'waystone' : state.value.kind)
const tabState = computed(() => tab.value === 'waystone' ? state.value.waystone : state.value.tablet)
// The search applies minimums only to Waystones to run (waystoneSearch).
const skipMins = computed(() => state.value.waystone.highlight === 'bad')
const ratings = computed(() => tabState.value.ratings)

loadWaystoneData()
const data = waystoneData

const TAB_LIST = [
  { value: 'waystone', label: 'Waystones', title: 'Waystone mods: rate them, see what each adds, and search the stash' },
  { value: 'tablet', label: 'Tablets', title: 'Precursor tablet mods, by tablet type' },
  { value: 'planner', label: 'Planner', title: 'Pick a reward, tick the waystone mods that add it, and search for waystones with enough of them' },
  { value: 'juice', label: GOTO_TARGETS['woke-map-mods'].juice, title: 'Tablet and waystone mods by what you want more of' },
  { value: 'trials', label: GOTO_TARGETS['woke-map-mods'].trials, title: 'Trial of Chaos modifiers and Sekhemas afflictions: rate their danger for your build' },
  { value: 'expedition', label: GOTO_TARGETS['woke-map-mods'].expedition, title: 'Remnant mods: mark the ones your build must skip. Logbooks and Sagas show them on the price check' }
]

// Folded, the presets row shows only the ones in use.
const presetsOpen = useFold('poe2-map-mods.presets')

// What's new's Show me: PoE 1's tab names land on Waystones; PoE 2's own tabs open.
const toWaystones = () => { state.value.tab = 'waystone' }
useGoto(props.config, 'woke-map-mods', {
  maps: toWaystones,
  heist: toWaystones,
  charts: toWaystones,
  planner: () => { state.value.tab = 'planner' },
  scan: toWaystones,
  juice: () => { state.value.tab = 'juice' },
  trials: () => { state.value.tab = 'trials' },
  expedition: () => { state.value.tab = 'expedition' },
  spots: { 'poe2-presets': () => { state.value.tab = 'waystone'; presetsOpen.value = true } }
})
const MIN_REWARD: Record<WaystoneMin, RewardKey | 'revives'> = { rarity: 'rarity', pack: 'pack', waystones: 'waystones', revives: 'revives' }

const search = shallowRef('')
const filter = shallowRef('all')
watch(tab, () => { search.value = ''; filter.value = 'all' })

const waystoneByKey = computed(() => new Map((data.value?.waystone ?? []).map(f => [familyKey(f), f])))
const tabletByKey = computed(() => new Map((data.value?.tablet ?? []).map(m => [familyKey(m), m])))

const tabletTypes = computed(() => {
  const types = new Set<string>()
  for (const m of data.value?.tablet ?? []) for (const t of m.tablets ?? []) types.add(t)
  return [{ value: '', label: 'All' }, ...[...types].sort().map(t => ({ value: t, label: t }))]
})

// The tab's mods, in data order: regular waystone mods, then desecrated ones.
const tabMods = computed<string[]>(() => {
  if (tab.value === 'waystone') return (data.value?.waystone ?? []).map(familyKey)
  const type = state.value.tablet.type
  return (data.value?.tablet ?? [])
    .filter(m => !type || m.tablets === null || m.tablets.includes(type))
    .map(familyKey)
})

const filterOptions = computed(() => [
  { value: 'all', label: 'All' },
  { value: 'picked', label: `Rated ${tabMods.value.filter(m => ratings.value[m]).length}` }
])

const shown = computed(() => {
  const q = search.value.trim().toLowerCase()
  return tabMods.value.filter(m =>
    (filter.value !== 'picked' || ratings.value[m]) &&
    (!q || fullText(m).toLowerCase().includes(q)))
})
const rows = computed(() => modListRows(shown.value, ratings.value))

function modOf (key: string): WaystoneFamily | TabletMod | undefined {
  return tab.value === 'waystone' ? waystoneByKey.value.get(key) : tabletByKey.value.get(key)
}
function fullText (key: string): string {
  return modOf(key)?.lines.join(' ') ?? key
}
// "Monsters deal #% of Damage as Extra Fire" -> "(5–24)%" style ranges are on hover.
function modText (key: string): string {
  return modOf(key)?.lines.join(', ') ?? key
}
function rewardsOf (key: string) {
  const m = waystoneByKey.value.get(key)
  return tab.value === 'waystone' && m && Object.keys(m.rewards).length ? m.rewards : null
}
function onlyOn (key: string): string {
  if (tab.value === 'waystone') return waystoneByKey.value.get(key)?.source === 'desecrated' ? 'Desecrated' : ''
  const m = tabletByKey.value.get(key)
  return m?.tablets?.length && !state.value.tablet.type ? m.tablets.join(', ') : ''
}
function tipOf (key: string): ModLine {
  const m = modOf(key)
  if (!m) return { text: key }
  return tab.value === 'waystone' ? waystoneTip(m as WaystoneFamily) : tabletTip(m as TabletMod)
}

const presets = computed(() => WAYSTONE_PRESETS.map(preset => ({ preset, rating: waystonePresetRating(state.value.waystone.ratings, preset) })))
const shownPresets = computed(() => presetsOpen.value ? presets.value : presets.value.filter(p => p.rating !== 'ok'))
function cyclePreset (preset: WaystonePreset, current: ModRating) {
  state.value.waystone.ratings = withPreset(state.value.waystone.ratings, preset, nextPresetRating(current))
}

function setRating (key: string, rating: ModRating) {
  tabState.value.ratings = withRating(tabState.value.ratings, key, rating)
}

function setMin (key: WaystoneMin, v: string | number) {
  const n = typeof v === 'number' ? v : parseFloat(v)
  const mins: Partial<Record<WaystoneMin, number>> = Object.fromEntries(Object.entries(state.value.waystone.mins).filter(([k]) => k !== key))
  if (Number.isFinite(n) && n > 0) mins[key] = Math.min(9999, Math.round(n))
  state.value.waystone.mins = mins
}

const highlightOptions = computed(() => tab.value === 'waystone'
  ? [{ value: 'good', label: 'Waystones to run' }, { value: 'bad', label: 'Waystones to skip' }]
  : [{ value: 'good', label: 'Tablets to use' }, { value: 'bad', label: 'Tablets to skip' }])

const universe = computed(() => tab.value === 'waystone'
  ? (data.value?.waystone ?? []).map(f => f.lines.join('\n'))
  : (data.value?.tablet ?? []).map(m => m.lines.join('\n')))

const regex = computed(() => {
  const s = tabState.value
  // Rated keys are first lines; the search wants a mod's every line.
  const full: Record<string, ModRating> = {}
  for (const [k, r] of Object.entries(s.ratings)) full[modOf(k)?.lines.join('\n') ?? k] = r
  const res = waystoneSearch({
    ratings: full,
    universe: universe.value,
    // A magic tablet's name carries its affix names ("... of Madness").
    names: tab.value === 'waystone' ? undefined : (data.value?.tablet ?? []).map(m => m.name),
    highlight: s.highlight,
    autoTrim: s.autoTrim,
    mins: tab.value === 'waystone' ? state.value.waystone.mins : undefined,
    minToken: tab.value === 'waystone' ? undefined : TABLET_MIN_TOKEN
  })
  // Back to first-line keys for the rows.
  const back = (m: string) => m.split('\n')[0]
  return {
    ...res,
    tokens: Object.fromEntries(Object.entries(res.tokens).map(([m, t]) => [back(m), t])),
    dropped: res.dropped.map(back),
    missing: res.missing.map(back)
  }
})
const emptyText = computed(() => tab.value === 'waystone' ? 'Rate mods or set a minimum' : 'Rate mods to build a search')
const meterWidth = computed(() => `${Math.min(100, regex.value.length / MAX_SEARCH_LENGTH * 100)}%`)

// The paste hotkey uses the open tab's search.
let pushTimer: ReturnType<typeof setTimeout> | undefined
watch(() => regex.value.text, (text) => {
  // Before the mod list is in, the search has no tokens to be unique against.
  if (!data.value) return
  // PoE 2's own text (mapModsPasteText): PoE 1's map regex is left alone.
  state.value.regexText[tab.value] = text
}, { immediate: true })
// The hotkey's text changes with the search and with a Waystones/Tablets switch.
// Immediate: a search rebuilt on open (data already loaded) reaches the key too.
watch(() => mapModsPasteText(props.config, true), () => {
  if (!props.config.regexHotkey) return
  clearTimeout(pushTimer)
  pushTimer = setTimeout(() => { pushHostConfig() }, 600)
}, { immediate: true })

const { copied, copy: copyText } = useCopy(1200)
async function copy () { await copyText(regex.value.text) }
function paste () {
  MainProcess.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'stash-search', text: regex.value.text } })
}
</script>

<style module>
.split { display: grid; grid-template-columns: minmax(0, 1fr) 21rem; flex: 1; min-height: 0; }
.left { display: flex; flex-direction: column; min-height: 0; min-width: 0; border-right: 1px solid var(--w-line); }
.tools { display: flex; flex-direction: column; gap: 6px; padding: 8px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.list { flex: 1; min-height: 0; }
.right { display: flex; flex-direction: column; min-height: 0; min-width: 0; background: var(--w-panel-2); }
.pane { display: flex; flex-direction: column; gap: 7px; padding: 10px var(--w-pad); }
.pane + .pane { border-top: 1px solid var(--w-line); }
.fold { display: inline-flex; align-items: center; gap: 5px; font-size: var(--w-fs-xs); color: var(--w-dim); margin-right: 2px; }
.fold:hover { color: var(--w-fg); }
.fold i { font-size: 0.8em; }
.preset { font-size: var(--w-fs-sm); padding: 1px 8px; border-radius: var(--w-r-pill); border: 1px solid var(--w-line); background: var(--w-panel-2); color: var(--w-dim); }
.preset:hover { color: var(--w-fg); }
.preset.warn { color: var(--w-warn); border-color: color-mix(in srgb, var(--w-warn) 45%, transparent); background: color-mix(in srgb, var(--w-warn) 12%, transparent); }
.preset.deadly { color: var(--w-down); border-color: color-mix(in srgb, var(--w-down) 50%, transparent); background: color-mix(in srgb, var(--w-down) 14%, transparent); }
.groupHead { padding: 6px var(--w-pad) 3px; font-size: var(--w-fs-xs); font-weight: 600; color: var(--w-dim); }
.groupHead.deadly { color: var(--w-down); }
.groupHead.warn { color: var(--w-warn); }
.groupHead.good { color: var(--w-up); }
.row {
  display: flex; align-items: center; gap: 8px; padding: 3px var(--w-pad); font-size: var(--w-fs-md);
  border-bottom: 1px solid var(--w-line-soft); content-visibility: auto; contain-intrinsic-size: auto 30px;
}
.tag { margin-left: 6px; font-size: var(--w-fs-xs); color: var(--w-faint); }
.cost { font-size: var(--w-fs-xs); color: var(--w-faint); white-space: nowrap; font-family: var(--w-mono); }
.regex {
  font-family: var(--w-mono); font-size: var(--w-fs-sm); padding: 6px 8px; border-radius: var(--w-r-sm);
  background: var(--w-panel); border: 1px solid var(--w-line); overflow-wrap: anywhere; max-height: 6.5em; overflow: auto; user-select: text;
}
.meter { display: flex; align-items: center; gap: 8px; font-size: var(--w-fs-xs); }
.bar { flex: 1; height: 4px; border-radius: 2px; background: var(--w-panel-3); overflow: hidden; }
.bar > span { display: block; height: 100%; background: var(--w-up); }
.bar > span.over { background: var(--w-down); }
.rw { width: 100%; border-collapse: collapse; font-size: var(--w-fs-sm); }
.rw td { padding: 3px 4px; border-top: 1px solid var(--w-line-soft); white-space: nowrap; }
.min { width: 5rem; }
.minsSet { border: 0; margin: 0; padding: 0; min-width: 0; }
.minsOff { opacity: .45; }
</style>
