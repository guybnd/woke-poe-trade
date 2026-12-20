<template>
  <div :class="$style.wrap" data-qa="pale">
    <!-- The tags your build uses -->
    <section :class="$style.sec">
      <div :class="$style.head">
        <span>Your build's tags</span>
        <WInfo :text="`Each **${PALE_NAME}** rolls 1 Lesser, 1 Moderate and sometimes 1 Greater Affinity.
- Pick the tags your build uses: the list shows the Affinities with those tags.
- Each Affinity's lines unlock as more of your equipped items carry its tag (Lesser 3 lines, Moderate 5, Greater 7).
- Tick **L**, **M** or **G** on a row for that tier. Hover a box for its lines.
- Click a name to open it: each tier's lines with how many items with the tag unlock each one.`" />
        <WButton v-if="config.pale.tags.length" size="sm" variant="ghost" :class="$style.end" data-qa="pale-clear-tags" @click="config.pale.tags = []">Clear tags</WButton>
      </div>
      <div :class="$style.chips" data-qa="pale-tags">
        <JewelTagChip v-for="t in tagList" :id="t.tag" :key="t.tag" :on="config.pale.tags.includes(t.tag)" :count="t.count" :data-qa="`pale-tag-${t.tag}`"
          @click="toggleTag(t.tag)" />
      </div>
    </section>

    <WSearchField v-if="list.length" v-model="query" things="Affinities" placeholder="Search Affinities: name or line, e.g. ambush, crit" data-qa="pale-search-box" @keydown.stop />
    <JewelLoad v-if="!list.length" qa="pale-list" :failed="loadFailed" :rows="8" @retry="load" />
    <div v-else-if="query.trim() && !groups.length" :class="$style.dim">No Affinity has those words.</div>
    <div v-else-if="!groups.length" :class="$style.dim">Pick a tag or search to see Affinities.</div>

    <!-- One row per name, with its tiers -->
    <section v-for="g in groups" :key="g.tag" :class="$style.sec" data-qa="pale-group">
      <div :class="$style.head"><i class="fas" :class="[tagLook(g.tag).icon, $style.gico]" :style="{ color: tagLook(g.tag).colour }" aria-hidden="true" /><span>{{ g.tag }}</span><span :class="$style.n">{{ g.rows.length }}</span></div>
      <template v-for="r in g.rows" :key="r.name">
      <div :class="[$style.row, { [$style.on]: rowOn(r) }]" data-qa="pale-row">
        <button type="button" :class="$style.name" :aria-expanded="isOpen(r.name)" :aria-controls="`pale-drill-${r.name}`" :title="isOpen(r.name) ? 'Close' : 'Show every line and the items it needs'"
          data-qa="pale-open" @click="toggleOpen(r.name)"><i aria-hidden="true" :class="['fas', isOpen(r.name) ? 'fa-chevron-down' : 'fa-chevron-right', $style.chev]" />{{ r.name }}</button>
        <span :class="$style.tiers">
          <template v-for="t in TIERS" :key="t">
            <button v-if="r.tiers[t]" type="button" :class="[$style.box, { [$style.boxOn]: isPicked(t, r.name) }]" role="checkbox" :aria-checked="isPicked(t, r.name)"
              :aria-label="`${t} ${r.name}`" :data-qa="`pale-box-${TIER_LETTER[t]}`" v-mod-tip="tipFor(r.tiers[t]!)" @click="toggle(t, r.name)">{{ TIER_LETTER[t] }}</button>
            <span v-else :class="$style.gap" />
          </template>
        </span>
        <span v-mod-tip="tipFor(bestOf(r))" :class="$style.line">{{ bestOf(r).lines[0] }}</span>
      </div>
      <!-- Drilldown: each tier's lines, with the items with the tag each one needs -->
      <div v-if="isOpen(r.name)" :id="`pale-drill-${r.name}`" :class="$style.drill" data-qa="pale-drill">
        <div v-for="a in tiersOf(r)" :key="a.tier" v-mod-tip="tipFor(a)" :class="[$style.tierBlock, { [$style.tierOn]: isPicked(a.tier, r.name) }]" :data-qa="`pale-drill-${TIER_LETTER[a.tier]}`">
          <div :class="$style.tierHead"><span>{{ a.tier }}</span><span :class="$style.dim"><i class="fas fa-gem" aria-hidden="true" /> {{ a.tag }} items</span></div>
          <div v-for="s in unlockSteps(a)" :key="s.items" :class="$style.step" data-qa="pale-step">
            <span :class="$style.count" data-qa="pale-step-count">{{ s.items }}</span>
            <span :class="$style.stepLine">{{ s.line }}</span>
          </div>
        </div>
      </div>
      </template>
    </section>

    <!-- The search: the jewel tools' one bar, pinned to the window's bottom -->
    <JewelFoot qa="pale" :rule="rule" :tip="summary" :max-div="config.pale.maxDiv" :clearable="picked.length > 0" :can-search="picked.length > 0"
      :get-link="searchLink" :suggest-name="saveName" @update:max-div="config.pale.maxDiv = $event" @clear="config.pale.picks = []" @search="search">
      <WSegmented v-model="config.pale.mode" :options="MODES" data-qa="pale-mode" />
      <WSegmented v-if="config.pale.mode === 'any'" :model-value="String(config.pale.need)" :options="NEEDS" title="How many of the ticked Affinities a jewel needs" data-qa="pale-need" @update:model-value="config.pale.need = Number($event)" />
    </JewelFoot>
  </div>
</template>

<script setup lang="ts">
// Pale Sovereign's Demand: pick your build's tags, tick the Affinities you
// want by tier, and search trade2 for the jewel (affinities.ts has the rules).
import { computed, onBeforeUnmount, shallowRef, watch } from 'vue'
import { STAT_BY_REF_V2 } from '@/assets/data'
import { useLeagues } from '@/web/background/Leagues'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { WButton, WInfo, WSegmented, toast } from '../../ui'
import JewelFoot from '../JewelFoot.vue'
import JewelLoad from '../JewelLoad.vue'
import JewelTagChip from '../JewelTagChip.vue'
import { tagLook } from '../rare/tags'
import WSearchField from '../../ui/WSearchField.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { priceCheckTradeStatus } from '../../shared/trade-status'
import { dataFileUrl, onSharedDataChange } from '../../app/live-data'
import { PALE_NAME, TAG_ORDER, TIERS, TIER_LETTER, affinityRef, groupByTag, paleQuery, paleSummary, parseKey, pickKey, searchAffinities, tagCounts, unlockSteps } from './affinities'
import type { Affinity, AffinityFile, NameRow, PalePick, Tier } from './affinities'
import type { MegaloWidget } from '../widget'

const props = defineProps<{ config: MegaloWidget, shown: boolean, anchor: () => Element | undefined }>()
const config = props.config

const MODES = [{ value: 'tier', label: 'One per tier' }, { value: 'any', label: 'Any' }]
const NEEDS = [{ value: '1', label: '1' }, { value: '2', label: '2' }, { value: '3', label: '3' }]

const leagues = useLeagues()

// ---- the list ----
const list = shallowRef<Affinity[]>([])
// Why the list didn't read (shown with Try again), or null.
const loadFailed = shallowRef<string | null>(null)
let loading: Promise<void> | null = null
function load () {
  if (list.value.length || loading) return
  loadFailed.value = null
  loading = fetch(dataFileUrl('poe2/affinities.json'))
    .then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json() as Promise<AffinityFile> })
    .then(file => { list.value = file.list })
    .catch(() => { loadFailed.value = "Couldn't read the Affinity list." })
    .finally(() => { loading = null })
}
watch(() => props.shown, (open) => { if (open) load() }, { immediate: true })
onBeforeUnmount(onSharedDataChange(() => { list.value = []; if (props.shown) load() }))

// ---- tags ----
const counts = computed(() => tagCounts(list.value))
const tagList = computed(() => TAG_ORDER.filter(t => counts.value.get(t)).map(tag => ({ tag, count: counts.value.get(tag)! })))
function toggleTag (tag: string) {
  const tags = config.pale.tags
  config.pale.tags = tags.includes(tag) ? tags.filter(t => t !== tag) : [...tags, tag]
}
// The search looks through every Affinity, whatever tags are picked.
const query = shallowRef('')
const groups = computed(() => {
  if (!query.value.trim()) return groupByTag(list.value, config.pale.tags)
  const hit = searchAffinities(list.value, query.value)
  return groupByTag(hit.list, hit.tags)
})

// ---- ticks ----
const pickSet = computed(() => new Set(config.pale.picks))
function isPicked (tier: Tier, name: string): boolean { return pickSet.value.has(pickKey(tier, name)) }
function toggle (tier: Tier, name: string) {
  const k = pickKey(tier, name)
  config.pale.picks = pickSet.value.has(k) ? config.pale.picks.filter(p => p !== k) : [...config.pale.picks, k]
}
function rowOn (r: NameRow): boolean { return TIERS.some(t => isPicked(t, r.name)) }
// Open rows (not saved: a drilldown is for reading).
const open = shallowRef(new Set<string>())
function isOpen (name: string): boolean { return open.value.has(name) }
function toggleOpen (name: string) {
  const next = new Set(open.value)
  if (!next.delete(name)) next.add(name)
  open.value = next
}
function tiersOf (r: NameRow): Affinity[] { return TIERS.flatMap(t => r.tiers[t] ? [r.tiers[t]!] : []) }
// The row's line: from its highest tier, as that has the most to say.
function bestOf (r: NameRow): Affinity { return r.tiers.Greater ?? r.tiers.Moderate ?? r.tiers.Lesser! }

// Ticks stay when their tag is dropped: they still search.
const picked = computed(() => config.pale.picks.map(parseKey).filter((p): p is { tier: Tier, name: string } => p != null)
  .filter(p => !list.value.length || list.value.some(a => a.tier === p.tier && a.name === p.name)))

// ---- tooltip: the game-style mod card ----
function tipFor (a: Affinity): ModLine {
  return {
    head: `${a.tier} ${a.name} Affinity`,
    text: a.lines,
    notes: [`${a.tag} Affinity: each line unlocks with one more equipped item carrying ${a.tag} modifiers.`]
  }
}

// ---- search ----
const rule = computed(() => config.pale.mode === 'any' && picked.value.length ? { text: `${Math.min(config.pale.need, picked.value.length)} of ${picked.value.length}` } : null)
const summary = computed(() => paleSummary(picked.value, config.pale.mode, config.pale.need))

function statId (tier: Tier, name: string): string | null {
  const s = STAT_BY_REF_V2(affinityRef(tier, name))
  if (!s || !('trade' in s)) return null
  return s.trade.ids.explicit?.[0] ?? null
}

// PoE 2 code loads on demand (lint rule); ready before Search or Save is clicked.
let poe2Pool: typeof import('../poe2/pool') | null = null
import('../poe2/pool').then(m => { poe2Pool = m }).catch(() => {})
// The trade link for what's ticked, or '' (and a note why).
function searchLink (quiet = false): string {
  const say = (text: string) => { if (!quiet) toast(text, { anchor: props.anchor() }) }
  const league = leagues.selectedId.value
  if (!league) { say('Pick a league in the settings first'); return '' }
  const picks: PalePick[] = picked.value.flatMap(p => { const id = statId(p.tier, p.name); return id ? [{ tier: p.tier, statId: id }] : [] })
  if (!picks.length) { say('Tick at least one Affinity first'); return '' }
  if (!poe2Pool) {
    import('../poe2/pool').then(m => { poe2Pool = m }).catch(() => {})
    say('Still loading, try again in a moment'); return ''
  }
  const q = paleQuery(picks, { mode: config.pale.mode, need: config.pale.need, maxDiv: config.pale.maxDiv })
  return poe2Pool.poe2TradeUrl(league, { ...q, status: priceCheckTradeStatus() }, getTradeEndpoint())
}
function search () {
  const link = searchLink()
  if (link) window.open(link)
}
// "Pale Sovereign: Lesser Molten, Moderate Vitae +1" for the save box.
function saveName (): string {
  const names = picked.value.map(p => `${p.tier} ${p.name}`)
  return `${PALE_NAME}: ${names.slice(0, 2).join(', ')}${names.length > 2 ? ` +${names.length - 2}` : ''}`
}
</script>

<style module>
.wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; font-size: var(--w-fs-sm); }
/* minmax(0, 1fr): an auto column grows to a row's full line and scrolls the window sideways; this lets the line's ellipsis cut it. */
.sec { display: grid; grid-template-columns: minmax(0, 1fr); gap: 2px; }
.head { display: flex; align-items: center; gap: 6px; color: var(--w-label); border-bottom: 1px solid var(--w-line); padding-bottom: 2px; }
.end { margin-left: auto; }
.dim { color: var(--w-dim); }
.n { color: var(--w-dim); margin-left: 4px; font-size: 0.9em; }
.chips { display: flex; flex-wrap: wrap; gap: 4px; padding-top: 4px; }
.row { display: flex; align-items: center; gap: 8px; min-height: 24px; padding: 1px 4px; border-bottom: 1px solid var(--w-line-soft); }
.row:hover { background: var(--w-well); }
.row.on { background: var(--w-well); box-shadow: inset 2px 0 0 var(--w-gold-hi); }
.name {
  flex: none; width: 7rem; color: var(--w-gold-hi); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  background: none; border: 0; padding: 0; font: inherit; text-align: left; cursor: pointer;
}
.name:hover, .name:focus-visible { color: var(--w-fg); outline: none; }
.chev { color: var(--w-dim); margin-right: 4px; width: 0.8em; }
.drill { display: grid; grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr)); gap: 6px; padding: 4px 4px 6px 18px; border-bottom: 1px solid var(--w-line-soft); background: var(--w-well); }
.tierBlock { display: grid; gap: 1px; align-content: start; padding: 3px 6px; border: 1px solid var(--w-line-soft); border-radius: 2px; }
.tierBlock.tierOn { border-color: var(--w-gold-hi); }
.tierHead { display: flex; justify-content: space-between; gap: 6px; color: var(--w-label); }
.step { display: flex; align-items: baseline; gap: 6px; }
.count {
  flex: none; min-width: 1.6em; text-align: center; font-variant-numeric: tabular-nums;
  border: 1px solid var(--w-chip-line, var(--w-line)); border-radius: 2px; color: var(--w-gold-hi);
}
.stepLine { color: var(--w-r-magic, #8888ff); }
.tiers { display: inline-flex; gap: 3px; flex: none; }
.box, .gap { width: calc(20px * var(--w-text-scale, 1)); height: calc(20px * var(--w-text-scale, 1)); }
.box {
  display: grid; place-items: center; padding: 0; cursor: pointer;
  border: 1px solid var(--w-chip-line, var(--w-line)); background: var(--w-chip-ground, transparent); color: var(--w-dim);
  font: inherit; font-size: var(--w-fs-xs); border-radius: 2px;
}
.box:hover, .box:focus-visible { color: var(--w-fg); border-color: var(--w-frame-hi, var(--w-accent)); outline: none; }
.box.boxOn { background: var(--w-gold-hi); border-color: var(--w-gold-hi); color: var(--w-panel-solid-base, #0a0806); }
.line { flex: 1 1 auto; min-width: 0; color: var(--w-r-magic, #8888ff); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.gico { width: 1.1em; text-align: center; font-size: 0.85em; }
</style>
