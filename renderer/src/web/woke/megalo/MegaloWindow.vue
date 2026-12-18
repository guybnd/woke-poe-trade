<template>
    <WPanel ref="panel" size-key="megalo" title="Jewel searcher" :icon="tabIcon" :width="tab === 'rare' ? '44rem' : tab === 'pale' ? '37rem' : '34rem'" max-height="80vh">
      <template #tabs>
        <WTabs :model-value="tab" :options="tabOptions" data-qa="jewel-tabs" @update:model-value="config.tab = $event as JewelTab" />
      </template>
      <ForbiddenWindow v-if="tab === 'forbidden' && forbidden" :config="forbidden" :shown="shown" :anchor="panelEl" />
      <PaleTab v-else-if="tab === 'pale'" :config="config" :shown="shown" :anchor="panelEl" />
      <RareTab v-else-if="tab === 'rare'" :config="config" :shown="shown" :anchor="panelEl" :build-tags="found.found" :build-key="source.key" :build-label="source.label" />
      <div v-else :class="$style.wrap" data-qa="megalo">
        <!-- Where the build comes from -->
        <div :class="$style.row">
          <WSegmented v-if="!poe2" v-model="config.source" :options="SOURCES" />
          <span :class="$style.dim" class="w-trunc" data-qa="megalo-source" :title="sourceLine">{{ sourceLine }}</span>
          <WButton v-if="otherPath" size="sm" variant="ghost" title="Score against the PoB build other windows use" @click="useActive">Use the build in use</WButton>
        </div>

        <!-- The build's tags -->
        <section :class="$style.sec">
          <div :class="$style.head">
            <span>Your build's tags</span>
            <WInfo v-if="poe2" text="Pick the tags your build uses: each notable is scored by the ones it fits.
- Click a tag to drop it, or add any tag below.
- With **Minions** picked, minion lines count in full and your own damage lines count less." />
            <WInfo v-else text="Tags found in your build by itself are marked **•**. Main skill tags count most.
- Click a tag to drop it, or add any tag below.
- Your changes stay with this build." />
            <WButton size="sm" variant="ghost" :class="$style.end" data-qa="megalo-add-tags" @click="browse = !browse">{{ browse ? 'Done' : '+ Add tags' }}</WButton>
          </div>
          <div :class="$style.chips">
            <WChip v-for="t in activeTags" :key="t.id" clickable active :title="t.found ? 'Found in your build. Click to drop it.' : 'Added by you. Click to remove it.'"
              data-qa="megalo-tag" @click="toggleTag(t.id)">{{ t.id }}<span v-if="t.found" :class="$style.dot">•</span><span v-if="t.main" :class="$style.main">main</span></WChip>
            <span v-if="!activeTags.length" :class="$style.dim">No tags yet. Add the ones your build uses.</span>
          </div>
          <div v-if="browse" :class="$style.browse" data-qa="megalo-browser">
            <WField v-model="tagQuery" placeholder="Find a tag" icon="fas fa-search" />
            <div v-for="g in tagGroups" :key="g.group" :class="$style.tgroup">
              <span :class="$style.glabel">{{ g.group }}</span>
              <div :class="$style.chips">
                <WChip v-for="t in g.tags" :key="t.id" clickable :active="weights.has(t.id)" @click="toggleTag(t.id)">
                  {{ t.id }}<span :class="$style.n">{{ t.count }}</span>
                </WChip>
              </div>
            </div>
            <WNoMatch v-if="!tagGroups.length && String(tagQuery).trim()" :query="String(tagQuery)" @clear="tagQuery = ''" />
            <span v-else-if="!tagGroups.length" :class="$style.dim">No tags light any notable yet.</span>
          </div>
        </section>

        <!-- Notables, grouped by the build tag they fit best -->
        <section :class="$style.sec">
          <div :class="$style.head">
            <span>Notables</span>
            <WInfo text="Which notables count, and how much.
- [[Click]] a notable to step it through **Want** (it counts), **Must** (up to 3: every result has it) and off.
- The **number** is its weight; the best fit is 100. Click it to change it, **↺** goes back to the suggestion.
- Hover a notable to see what it does." />
            <WSearchField v-model="filter" :class="$style.end" :style="{ width: '11rem' }" things="notables or tags" data-qa="megalo-filter" />
          </div>
          <div v-if="!pool.length" :class="$style.dim">The notable list loads when the window opens…</div>
          <div v-for="g in shownGroups" :key="g.tag" :class="$style.ngroup">
            <span :class="$style.glabel">{{ g.tag }}</span>
            <div :class="$style.chips">
              <!-- The WChip look (.w-chip); a click steps Want → Must → off. -->
              <span v-for="r in g.rows" :key="r.name" class="w-chip" :class="[$style.nchip, { on: isOn(r.name), [$style.must]: isMust(r.name) }]" data-qa="megalo-notable"
                role="checkbox" :aria-checked="isMust(r.name) ? 'true' : isOn(r.name) ? 'mixed' : 'false'" :data-state="isMust(r.name) ? 'must' : isOn(r.name) ? 'want' : 'off'" tabindex="0"
                v-mod-tip="notableTip(r)" @click="cycle(r.name)" @keydown.enter.space.prevent="cycle(r.name)">
                <i v-if="isMust(r.name)" class="fas fa-lock" :class="$style.lock" title="Must have: every result has it" />
                <span>{{ r.name }}</span>
                <input :class="[$style.wt, { [$style.edited]: edited(r.name) }]" type="number" min="0" max="100" step="5"
                  :value="weightOf(r)" :aria-label="`Weight for ${r.name}`" data-qa="megalo-weight"
                  @click.stop @keydown.stop @change="setWeight(r, ($event.target as HTMLInputElement).value)">
                <button v-if="edited(r.name)" :class="$style.reset" :title="`Back to the suggested ${r.weight}`" @click.stop="resetWeight(r.name)">↺</button>
              </span>
            </div>
          </div>
          <WButton v-if="otherRows.length" size="sm" variant="ghost" :class="$style.more" @click="showOther = !showOther">
            {{ showOther ? 'Hide' : 'Show' }} {{ otherRows.length }} notables that fit none of your tags
          </WButton>
          <WNoMatch v-if="pool.length && !shownGroups.length && filter.trim()" :query="filter" @clear="filter = ''" />
          <span v-if="unknown && poe2" :class="$style.dim" data-qa="megalo-unknown">{{ unknown }} tree {{ unknown === 1 ? 'notable isn\'t' : 'notables aren\'t' }} on the trade site's "Allocates" list, so {{ unknown === 1 ? 'it\'s' : 'they\'re' }} left out.</span>
          <span v-else-if="unknown" :class="$style.dim" data-qa="megalo-unknown">{{ unknown }} new {{ unknown === 1 ? 'notable isn\'t' : 'notables aren\'t' }} in the trade data yet, so {{ unknown === 1 ? 'it\'s' : 'they\'re' }} left out.</span>
        </section>

        <!-- The search -->
        <div :class="$style.foot">
          <WSegmented v-model="config.mode" :options="MODES" />
          <template v-if="config.mode === 'count'">
            <span :class="$style.dim">Need</span>
            <WSegmented :model-value="String(config.need)" :options="NEEDS" @update:model-value="config.need = Number($event)" />
            <span :class="$style.dim">of {{ ticked.length }}</span>
          </template>
          <template v-else>
            <span :class="$style.dim">Min total</span>
            <input :class="$style.num" type="number" min="0" step="10" :placeholder="String(minSuggested)" :value="config.minWeight ?? ''"
              aria-label="Minimum total weight" data-qa="megalo-min" @keydown.stop @change="setMin(($event.target as HTMLInputElement).value)">
          </template>
          <span :class="$style.dim">max</span>
          <input :class="$style.num" type="number" min="0" step="0.5" placeholder="any" :value="config.maxDiv ?? ''"
            aria-label="Highest price in divines" data-qa="megalo-max" @keydown.stop @change="setMax(($event.target as HTMLInputElement).value)">
          <span :class="$style.dim">div</span>
          <span v-if="!poe2" :class="$style.end" data-qa="megalo-save"><SaveSearchButton :get-link="searchLink" :suggest-name="saveName" /></span>
          <WButton size="sm" variant="primary" :class="{ [$style.end]: poe2 }" data-qa="megalo-search" :disabled="!ticked.length" @click="search">Search</WButton>
        </div>
        <div :class="$style.dim" data-qa="megalo-summary">{{ summary }}</div>
      </div>
    </WPanel>
</template>

<script setup lang="ts">
import { nextNotableState } from './cycle'
// The Jewel searcher: a tab per jewel (Forbidden Flame and Flesh is
// forbidden/ForbiddenWindow.vue, Pale Sovereign pale/PaleTab.vue). This file is
// the Megalomaniac tab: reads your build's tags, scores every notable
// Megalomaniac can roll, and searches trade for jewels with the ones you tick.
import { computed, defineAsyncComponent, onBeforeUnmount, shallowRef, watch } from 'vue'
import { STAT_BY_REF_V2, ITEM_BY_REF } from '@/assets/data'
import { AppConfig, poeWebApi } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { WButton, WChip, WField, WInfo, WPanel, WSegmented, WTabs, itemArt, toast } from '../ui'
import { vModTip } from '../ui/tooltip/mod-line-tip'
import WSearchField from '../ui/WSearchField.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import type { ModLine } from '../ui/tooltip/mod-line-tip'
import { tradeUrl } from '../search/search'
import { priceCheckTradeStatus } from '../shared/trade-status'
import SaveSearchButton from '../trade-searches/SaveSearchButton.vue'
import { useActiveBuild } from '../pob-builds/active'
import { character } from '../pob-builds/character'
import { mainGroupOf } from '../pob-builds/build-model'
import { loadPassiveTree, passiveTreeClusters } from '../pob-builds/passive-tree'
import { onSharedDataChange } from '../app/live-data'
import { POB_BUILDS_TYPE, pobApi } from '../pob-builds/widget'
import type { PobBuildsWidget, PobDetails } from '../pob-builds/widget'
import { TAG_GROUPS } from './tags'
import { MAX_TRADE_FILTERS, MEGALO_BASE, MEGALO_NAME, POE1_TAG_SET, buildTags, defaultOn, megaloQuery, notablePool, scoreNotables, suggestedMinWeight, tagWeights } from './score'
import type { BuildSource, FoundTags, Notable, Scored, TagEdits, TagSet } from './score'
import { activeGame } from '../game'
import { buildKey, jewelTabs } from './widget'
import type { JewelTab, MegaloWidget, NotablePick } from './widget'
import { forbiddenConfig } from '../forbidden/open'
import { useGoto } from '../tab-bar/goto'
import { GOTO_TARGETS } from '../tab-bar/goto-targets'
import { FLAME } from '../forbidden/notables'
import { PALE_NAME } from './pale/affinities'

// Each tab's own code loads when it's first shown.
const ForbiddenWindow = defineAsyncComponent(() => import('../forbidden/ForbiddenWindow.vue'))
const PaleTab = defineAsyncComponent(() => import('./pale/PaleTab.vue'))
const RareTab = defineAsyncComponent(() => import('./rare/RareTab.vue'))

const props = defineProps<{ config: MegaloWidget }>()
const config = props.config

const SOURCES = [{ value: 'pob', label: 'PoB build' }, { value: 'character', label: 'Character' }, { value: 'none', label: 'Tags only' }]
const MODES = [{ value: 'count', label: 'Count' }, { value: 'weight', label: 'Weighted sum' }]
const NEEDS = [{ value: '1', label: '1' }, { value: '2', label: '2' }, { value: '3', label: '3' }]

const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
const panelEl = () => panel.value?.el ?? undefined
const leagues = useLeagues()
const active = useActiveBuild()

// ---- PoE 2 ----
// PoE 2's own notables, tags and trade site (poe2/, loaded only in PoE 2).
// No build import there yet: Tags only, with its own saved tags and picks.
const poe2 = computed(() => activeGame.value === 'poe2')

// ---- tabs: one per jewel; a tab the game in use lacks shows Megalomaniac ----
const TAB_LABEL: Record<JewelTab, string> = GOTO_TARGETS['woke-megalo']
const tab = computed<JewelTab>(() => jewelTabs(poe2.value).includes(config.tab) ? config.tab : 'megalo')
// Each tab names its jewel, so it shows that jewel's item tooltip.
// Rare jewels names no one item: that tab has no item tooltip.
const TAB_ITEM: Record<JewelTab, string | null> = { megalo: 'Megalomaniac', forbidden: FLAME, pale: PALE_NAME, rare: null }
const tabOptions = computed(() => jewelTabs(poe2.value).map(t => ({ value: t, label: TAB_LABEL[t], ...(TAB_ITEM[t] ? { tip: { name: TAB_ITEM[t]! } } : {}) })))
const tabIcon = computed(() => (tab.value === 'forbidden'
  ? itemArt({ name: FLAME })
  : tab.value === 'pale' ? itemArt({ name: PALE_NAME }) : tab.value === 'rare' ? itemArt({ name: poe2.value ? 'Sapphire' : 'Cobalt Jewel' }) : null) ?? '/images/art/o-eternal.png')
// The Forbidden tab keeps its saved state (source, class) in the old Forbidden
// pair finder's config, which every config has.
const forbidden = computed(() => tab.value === 'forbidden' ? forbiddenConfig() : null)
// What's new's Show me opens a tab.
useGoto(config, 'woke-megalo', {
  megalo: () => { config.tab = 'megalo' },
  forbidden: () => { config.tab = 'forbidden' },
  pale: () => { config.tab = 'pale' },
  rare: () => { config.tab = 'rare' }
})
const tagSet = shallowRef<TagSet>(POE1_TAG_SET)
// PoE 2 notable name -> its node hash (the trade option).
let poe2Hash = new Map<string, number>()
let poe2Mod: typeof import('./poe2/pool') | null = null

// ---- the notable list ----
const pool = shallowRef<Notable[]>([])
const unknown = shallowRef(0)
let loaded = false
let loadedFor: 'poe1' | 'poe2' | null = null
async function loadPool () {
  if (loaded && loadedFor === activeGame.value) return
  loaded = true
  loadedFor = activeGame.value
  if (loadedFor === 'poe2') { await loadPoe2(); return }
  tagSet.value = POE1_TAG_SET
  try {
    await loadPassiveTree()
    // A notable the trade data doesn't know yet (a new league's) can't be searched.
    const all = notablePool(passiveTreeClusters()?.named)
    pool.value = all.filter(n => statId(n.name))
    unknown.value = all.length - pool.value.length
  } catch { /* No tree data yet: the list says it's loading. */ }
  if (!pool.value.length) {
    // Tried again the next time the window opens (the toast says how to fix it).
    loaded = false
    toast("Couldn't read the notable list. Open the PoB builds window once to download the tree data.", { anchor: panel.value?.el })
  }
}
async function loadPoe2 () {
  try {
    const [mod, tags] = await Promise.all([import('./poe2/pool'), import('./poe2/tags')])
    const got = await mod.loadPoe2Pool()
    if (loadedFor !== 'poe2') return
    poe2Mod = mod
    poe2Hash = got.hash
    tagSet.value = { list: tags.POE2_TAGS, byId: tags.POE2_TAG_BY_ID, minion: tags.POE2_MINION_LINE, defence: tags.POE2_DEFENCE_LINE, minionBuildAt: 2 }
    pool.value = got.pool
    unknown.value = got.unknown
  } catch (e) { console.warn('[megalo] PoE 2 notables did not load', e) }
  if (!pool.value.length && loadedFor === 'poe2') {
    loaded = false
    toast("Couldn't read PoE 2's passive tree. Close the window and open it again to retry.", { anchor: panel.value?.el })
  }
}
watch([() => config.wmWants, activeGame, tab], ([w, , t]) => { if (w === 'show' && t === 'megalo') loadPool().catch(() => {}) }, { immediate: true })
// Newer tree or trade data (a league's new notables): read the list again.
onBeforeUnmount(onSharedDataChange(() => {
  loaded = false
  if (config.wmWants === 'show' && tab.value === 'megalo') setTimeout(() => { loadPool().catch(() => {}) }, 0)
}))

// ---- the build ----
// No build to read yet: show the list, save no changes.
const WAITING = ''
// A build opened from its own page, when it isn't the one in use.
const otherPath = computed(() => !poe2.value && config.source === 'pob' && config.pobPath && config.pobPath !== active.relPath.value ? config.pobPath : null)
const other = shallowRef<PobDetails | null>(null)
const otherFailed = shallowRef(false)
// PoB may have saved it since: read it again each time the window opens.
const shown = computed(() => config.wmWants === 'show')
let otherRead = 0
watch([otherPath, shown], async ([path, open], old) => {
  const was = old?.[0]
  if (!path || (!open && path === was)) return
  const read = ++otherRead
  if (path !== was) { other.value = null; otherFailed.value = false }
  const pob = AppConfig().widgets.find(w => w.wmType === POB_BUILDS_TYPE) as PobBuildsWidget | undefined
  try {
    if (!pob) throw new Error('no PoB builds window')
    const d = await pobApi.read(pob, path)
    if (read === otherRead) { other.value = d; otherFailed.value = false }
  } catch {
    if (read === otherRead) { other.value = null; otherFailed.value = true }
  }
}, { immediate: true })
function useActive () { config.pobPath = null }

const source = computed<{ key: string, label: string, build: BuildSource | null }>(() => {
  if (poe2.value) return { key: 'poe2:none', label: 'Pick the tags your PoE 2 build uses.', build: null }
  if (config.source === 'pob') {
    const path = otherPath.value ?? active.relPath.value
    const d = otherPath.value ? other.value : active.details.value
    const name = path?.replace(/\.xml$/i, '')
    if (!path) return { key: WAITING, label: 'No PoB build in use. Pick one in PoB builds.', build: null }
    if (!d) return { key: WAITING, label: otherPath.value && otherFailed.value ? `Couldn't read ${name}. It may have moved.` : `Reading ${name}…`, build: null }
    const main = mainGroupOf(d.skills)
    const gems = d.skills.filter(g => g.enabled).flatMap(g => g.gems.filter(x => x.enabled).map(x => x.name))
    return {
      key: buildKey('pob', path),
      label: `${path.replace(/\.xml$/i, '')}${d.mainSkill ? ` · ${d.mainSkill}` : ''}`,
      build: { mainGems: main?.gems.filter(x => x.enabled).map(x => x.name) ?? [], gems, stats: d.stats }
    }
  }
  if (config.source === 'character') {
    const c = character.value
    if (!c) return { key: WAITING, label: 'No character read yet. Read it in PoB builds › Character.', build: null }
    const groups = c.gems.filter(g => g.gems.length)
    const main = [...groups].sort((a, b) => b.gems.length - a.gems.length)[0]
    return {
      key: buildKey('character', c.character.name),
      label: `${c.character.name} · level ${c.character.level ?? '?'} ${c.character.class}`,
      build: { mainGems: main?.gems.map(g => g.name) ?? [], gems: groups.flatMap(g => g.gems.map(x => x.name)) }
    }
  }
  return { key: buildKey('none', ''), label: 'Pick the tags yourself.', build: null }
})

const waiting = computed(() => source.value.key === WAITING)
const found = computed<FoundTags>(() => source.value.build ? buildTags(source.value.build) : { found: [], main: [] })
const edits = computed<TagEdits>(() => config.edits[source.value.key] ?? { add: [], drop: [] })
const weights = computed(() => tagWeights(found.value, edits.value, tagSet.value))

const activeTags = computed(() => [...weights.value.keys()]
  .sort((a, b) => (weights.value.get(b)! - weights.value.get(a)!) || tagSet.value.list.findIndex(t => t.id === a) - tagSet.value.list.findIndex(t => t.id === b))
  .map(id => ({ id, found: found.value.found.includes(id), main: found.value.main.includes(id) })))

function toggleTag (id: string) {
  if (waiting.value) return
  const e: TagEdits = { add: [...edits.value.add], drop: [...edits.value.drop] }
  if (weights.value.has(id)) {
    e.add = e.add.filter(x => x !== id)
    if (found.value.found.includes(id) && !e.drop.includes(id)) e.drop.push(id)
  } else {
    e.drop = e.drop.filter(x => x !== id)
    if (!found.value.found.includes(id) && !e.add.includes(id)) e.add.push(id)
  }
  config.edits = { ...config.edits, [source.value.key]: e }
}

// ---- tag browser ----
const browse = shallowRef(false)
const tagQuery = shallowRef<string | number>('')
// How many notables each tag lights; tags that light none aren't offered.
const tagCounts = computed(() => {
  const n = new Map<string, number>()
  for (const r of scoredAll.value) for (const t of r.tags) n.set(t, (n.get(t) ?? 0) + 1)
  return n
})
const tagGroups = computed(() => {
  const q = String(tagQuery.value).trim().toLowerCase()
  return TAG_GROUPS.map(group => ({
    group,
    tags: tagSet.value.list.filter(t => t.group === group && tagCounts.value.get(t.id) && (!q || t.id.toLowerCase().includes(q)))
      .map(t => ({ id: t.id, count: tagCounts.value.get(t.id) ?? 0 }))
  })).filter(g => g.tags.length)
})

// ---- scoring ----
const scoredAll = computed<Scored[]>(() => scoreNotables(pool.value, weights.value, tagSet.value))
const defaults = computed(() => defaultOn(scoredAll.value))
const picks = computed<Record<string, NotablePick>>(() => config.picks[source.value.key] ?? {})

function setPick (name: string, change: NotablePick) {
  if (waiting.value) return
  const mine = { ...picks.value, [name]: { ...picks.value[name], ...change } }
  config.picks = { ...config.picks, [source.value.key]: mine }
}
function isOn (name: string): boolean { return isMust(name) || (picks.value[name]?.on ?? defaults.value.has(name)) }
function isMust (name: string): boolean { return picks.value[name]?.must === true }
// One click for all three: off → Want → Must → off (cycle.ts). With 3 musts
// already, Want goes straight back to off (the toast says why).
function cycle (name: string) {
  const { next, full } = nextNotableState(isMust(name) ? 'must' : isOn(name) ? 'want' : 'off', mustCount.value)
  if (full) toast('Up to 3 must-haves: a Megalomaniac has 3 notables', { anchor: panel.value?.el })
  if (next === 'off') setPick(name, { on: false, must: undefined })
  else if (next === 'want') setPick(name, { on: true })
  else setPick(name, { must: true, on: true })
}
function edited (name: string): boolean { return picks.value[name]?.weight != null }
function weightOf (r: Scored): number { return picks.value[r.name]?.weight ?? r.weight }
function setWeight (r: Scored, raw: string) {
  if (raw.trim() === '') { resetWeight(r.name); return }
  const v = Math.max(0, Math.min(100, Math.round(Number(raw) || 0)))
  setPick(r.name, { weight: v === r.weight ? undefined : v })
}
function resetWeight (name: string) { setPick(name, { weight: undefined }) }

// ---- grouping and filter ----
const filter = shallowRef('')
const showOther = shallowRef(false)
function matches (r: Scored, q: string): boolean {
  return !q || r.name.toLowerCase().includes(q) || r.tags.some(t => t.toLowerCase().includes(q)) ||
    r.stats.some(s => s.toLowerCase().includes(q))
}
const otherRows = computed(() => scoredAll.value.filter(r => !r.matched.length))
const shownGroups = computed(() => {
  const q = String(filter.value).trim().toLowerCase()
  const order = activeTags.value.map(t => t.id)
  const groups = new Map<string, Scored[]>(order.map(id => [id, []]))
  const other: Scored[] = []
  for (const r of [...scoredAll.value].sort((a, b) => weightOf(b) - weightOf(a) || a.name.localeCompare(b.name))) {
    if (!matches(r, q)) continue
    // Under the tag it fits best, by tag weight then tag order.
    const home = order.find(id => r.matched.includes(id) && !r.weak.includes(id)) ?? order.find(id => r.matched.includes(id))
    if (home) groups.get(home)!.push(r)
    else if (showOther.value || q) other.push(r)
  }
  const out = [...groups].filter(([, rows]) => rows.length).map(([tag, rows]) => ({ tag, rows }))
  if (other.length) out.push({ tag: q ? 'Other matches (outside your tags)' : 'Fits none of your tags', rows: other })
  return out
})

// ---- tooltip: the game-style mod card, as every mod row (v-mod-tip) ----
function notableTip (r: Scored): ModLine {
  const hits = r.matched.map(id => r.weak.includes(id) ? `${id} (yours, not your minions')` : id)
  return {
    head: r.name,
    text: r.stats,
    notes: [
      `Tags: ${r.tags.length ? r.tags.join(', ') : 'none'}`,
      hits.length ? `Suggested ${r.weight}: fits ${hits.join(', ')}.` : 'Fits none of your tags.',
      edited(r.name) && `Your weight: ${weightOf(r)}.`,
      isMust(r.name) ? 'Must: every result has it. Click to leave it out.' : isOn(r.name) ? 'Want: it counts. Click to make it a must.' : 'Off. Click to want it.'
    ]
  }
}

// ---- search ----
const ticked = computed(() => scoredAll.value.filter(r => isOn(r.name)).sort((a, b) => Number(isMust(b.name)) - Number(isMust(a.name)) || weightOf(b) - weightOf(a)))
const mustCount = computed(() => ticked.value.filter(r => isMust(r.name)).length)
const minSuggested = computed(() => suggestedMinWeight(ticked.value.map(weightOf)))
const minWeight = computed(() => config.minWeight ?? minSuggested.value)

function setMin (raw: string) { config.minWeight = raw.trim() === '' ? null : Math.max(0, Math.round(Number(raw) || 0)) }
function setMax (raw: string) { const v = Number(raw); config.maxDiv = raw.trim() === '' || !(v > 0) ? null : v }

const summary = computed(() => {
  const n = ticked.value.length
  if (!n) return 'Tick at least one notable to search.'
  const over = n > MAX_TRADE_FILTERS ? ` Only the top ${MAX_TRADE_FILTERS} go in: the trade site takes no more.` : ''
  const must = ticked.value.filter(r => isMust(r.name)).map(r => r.name)
  const has = must.length ? `Jewels with ${must.join(' and ')}` : 'Jewels'
  if (config.mode === 'count') {
    const need = Math.min(config.need, n)
    const left = Math.min(Math.max(0, need - must.length), n - must.length)
    if (must.length) return left > 0 ? `${has}, and ${left} more of the other ${n - must.length}.${over}` : `${has}.${over}`
    return `Jewels with at least ${need} of these ${n} notables.${over}`
  }
  return `${has}${must.length ? ',' : ''} whose ticked notables add up to ${minWeight.value} or more, out of ${n}.${over}`
})

function statId (name: string): string | null {
  const s = STAT_BY_REF_V2(`1 Added Passive Skill is ${name}`)
  if (!s || !('trade' in s)) return null
  return s.trade.ids.explicit?.[0] ?? null
}

// The trade site link for what's ticked, or '' (and a note why) when there's none.
function searchLink (quiet = false): string {
  const say = (text: string) => { if (!quiet) toast(text, { anchor: panel.value?.el }) }
  const league = leagues.selectedId.value
  if (!league) { say('Pick a league in the settings first'); return '' }
  // PoE 2: each notable is "Allocates #" with its node hash as the option.
  const mod = poe2.value ? poe2Mod : null
  if (poe2.value && !mod) { say('The notable list is still loading'); return '' }
  const picksForTrade = ticked.value.flatMap(r => {
    if (mod) { const hash = poe2Hash.get(r.name); return hash != null ? [mod.allocatesPick(hash, weightOf(r), isMust(r.name))] : [] }
    const id = statId(r.name)
    return id ? [{ statId: id, weight: weightOf(r), must: isMust(r.name) }] : []
  })
  if (!picksForTrade.length) { say('Tick at least one notable first'); return '' }
  const opts = { mode: config.mode, need: Math.min(config.need, picksForTrade.length), minWeight: minWeight.value, maxDiv: config.maxDiv }
  if (mod) {
    const q2 = mod.poe2MegaloQuery(picksForTrade, opts)
    return mod.poe2TradeUrl(league, { ...q2, status: priceCheckTradeStatus() }, getTradeEndpoint())
  }
  const q = megaloQuery(picksForTrade, opts)
  // The international site takes English names, a regional one its own.
  if (poeWebApi() !== 'www.pathofexile.com') {
    q.name = ITEM_BY_REF('UNIQUE', MEGALO_NAME)?.[0]?.name ?? MEGALO_NAME
    q.type = ITEM_BY_REF('ITEM', MEGALO_BASE)?.[0]?.name ?? MEGALO_BASE
  }
  // The same listings as the price check.
  const full = { ...q, status: priceCheckTradeStatus() }
  return tradeUrl(league, full, getTradeEndpoint())
}

function search () {
  const link = searchLink()
  if (link) window.open(link)
}

// "Megalomaniac: Feasting Fiends, Renewal +3 (2 of 5)" for the save box.
function saveName (): string {
  const names = ticked.value.map(r => r.name)
  const head = names.slice(0, 2).join(', ') + (names.length > 2 ? ` +${names.length - 2}` : '')
  const rule = config.mode === 'count' ? `${Math.min(config.need, names.length)} of ${names.length}` : `weight ${minWeight.value}+`
  return `Megalomaniac: ${head} (${rule})`
}

const sourceLine = computed(() => source.value.label)
</script>

<style module>
.wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; font-size: var(--w-fs-sm); }
.row { display: flex; align-items: center; gap: 8px; min-width: 0; }
.sec { display: grid; gap: 5px; }
.head { display: flex; align-items: center; gap: 6px; color: var(--w-label); border-bottom: 1px solid var(--w-line); padding-bottom: 2px; }
.end { margin-left: auto; }
.dim { color: var(--w-dim); }
.chips { display: flex; flex-wrap: wrap; gap: 4px; }
.dot { color: var(--w-gold-hi); margin-left: 2px; }
.main { color: var(--w-gold-hi); font-size: 0.85em; margin-left: 4px; }
.n { color: var(--w-gold); margin-left: 4px; font-size: 0.9em; }
.browse { display: grid; gap: 6px; padding: 6px; background: var(--w-well); border: 1px solid var(--w-well-line); }
.tgroup, .ngroup { display: grid; grid-template-columns: 8.5rem minmax(0, 1fr); gap: 8px; align-items: start; }
.glabel { color: var(--w-dim); font-size: 0.9em; padding-top: 2px; }
.nchip { display: inline-flex; align-items: center; gap: 4px; padding-right: 4px; cursor: pointer; }
.nchip:hover, .nchip:focus-visible { color: var(--w-fg); outline: none; }
.must { box-shadow: inset 0 0 0 1px var(--w-gold-hi); }
.lock { color: var(--w-gold-hi); font-size: 0.8em; }
.wt {
  width: 3.1em; background: transparent; border: 1px solid transparent; color: var(--w-gold-hi);
  font: inherit; font-variant-numeric: tabular-nums; text-align: right; padding: 0 2px;
  -moz-appearance: textfield;
}
.wt::-webkit-inner-spin-button, .wt::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
.wt:hover, .wt:focus { border-color: var(--w-line-strong); background: var(--w-well); outline: none; }
.wt.edited { color: var(--w-r-magic); }
.reset { background: none; border: 0; padding: 0 2px; color: var(--w-r-magic); cursor: pointer; }
.more { justify-self: start; }
.foot { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; border-top: 1px solid var(--w-line); padding-top: 6px; }
.num {
  width: 4.5em; background: var(--w-well); border: 1px solid var(--w-well-line); color: var(--w-fg);
  font: inherit; font-variant-numeric: tabular-nums; padding: 1px 4px;
}
</style>
