<template>
    <WPanel ref="panel" size-key="megalo" title="Jewel searcher" :icon="tabIcon" :width="WIDTH[tab] ?? '37rem'" max-height="80vh">
      <template #tabs>
        <WTabs :model-value="tab" :options="tabOptions" data-qa="jewel-tabs" @update:model-value="config.tab = $event as JewelTab" />
      </template>
      <!-- One build strip for every tab; the Forbidden tab teleports its own in (it has Pick a class). -->
      <template #toolbar>
        <div id="jewel-strip-host" :class="$style.host">
          <BuildStrip v-if="tab !== 'forbidden'" :options="sourceOptions" :model-value="poe2 ? 'none' : config.source" :name="source.name" :sub="source.sub" :problem="source.problem"
            :fix="source.problem ? 'Open PoB builds' : undefined" @update:model-value="setSource($event as BuildSourceId)" @fix="openPob">
            <WButton v-if="otherPath" size="sm" variant="ghost" title="Score against the PoB build other windows use" @click="useActive">Use the build in use</WButton>
          </BuildStrip>
        </div>
      </template>
      <ForbiddenWindow v-if="tab === 'forbidden' && forbidden" :config="forbidden" :shown="shown" :anchor="panelEl" :set-shared-source="setSharedSource" :use-active="useActive" />
      <PaleTab v-else-if="tab === 'pale'" :config="config" :shown="shown" :anchor="panelEl" />
      <RareTab v-else-if="tab === 'rare'" :config="config" :shown="shown" :anchor="panelEl" :build-tags="found.found" :build-key="source.key" :build-label="source.label" />
      <TimelessTab v-else-if="tab === 'timeless'" :config="config" :shown="shown" :anchor="panelEl" :build="treeBuild" />
      <div v-else :class="$style.wrap" data-qa="megalo">
        <span class="sr-only" data-qa="megalo-source">{{ source.label }}</span>

        <!-- The build's tags -->
        <section :class="$style.sec">
          <div :class="$style.head">
            <span>Your build's tags</span>
            <WInfo v-if="poe2" text="Pick the tags your build uses: each notable is scored by the ones it fits.
- Click a tag to drop it, or add any tag below.
- With **Minions** picked, minion lines count in full and your own damage lines count less." />
            <WInfo v-else text="Tags found in your build by itself have the gold **•**; the crown marks your main skill's tags, which count most.
- Click a tag to drop it, or add any tag below.
- Your changes stay with this build." />
            <WButton size="sm" variant="ghost" :icon="browse ? 'fas fa-check' : 'fas fa-plus'" :class="$style.end" data-qa="megalo-add-tags" @click="browse = !browse">{{ browse ? 'Done' : 'Tags' }}</WButton>
          </div>
          <div :class="$style.chips">
            <JewelTagChip v-for="t in activeTags" :id="t.id" :key="t.id" on :found="t.found" :main="t.main"
              :title="t.found ? 'Found in your build. Click to drop it.' : 'Added by you. Click to remove it.'" data-qa="megalo-tag" @click="toggleTag(t.id)" />
            <span v-if="!activeTags.length" :class="$style.dim">No tags yet. Add the ones your build uses.</span>
          </div>
          <div v-if="browse" :class="$style.browse" data-qa="megalo-browser">
            <WField v-model="tagQuery" placeholder="Find a tag" icon="fas fa-search" />
            <div v-for="g in tagGroups" :key="g.group" :class="$style.tgroup">
              <span :class="$style.glabel">{{ g.group }}</span>
              <div :class="$style.chips">
                <JewelTagChip v-for="t in g.tags" :id="t.id" :key="t.id" :on="weights.has(t.id)" :count="t.count" @click="toggleTag(t.id)" />
              </div>
            </div>
            <WNoMatch v-if="!tagGroups.length && String(tagQuery).trim()" :query="String(tagQuery)" @clear="tagQuery = ''" />
            <span v-else-if="!tagGroups.length" :class="$style.dim">No tags light any notable yet.</span>
          </div>
        </section>

        <!-- Notables, grouped by the build tag they fit best: two columns of rows -->
        <section :class="$style.sec">
          <div :class="$style.head" data-goto-spot="group-tick">
            <button v-if="fitRows.length" type="button" role="checkbox" :class="[$style.box, $style.gbox, { [$style.boxOn]: fitState !== 'none', [$style.boxSome]: fitState === 'some' }]"
              :aria-checked="ariaOf(fitState)" :title="fitState === 'all' ? 'Untick every notable that fits your tags' : 'Tick every notable that fits your tags'"
              data-qa="megalo-tick-fits" @click="setRows(fitRows, fitState !== 'all')"><i v-if="fitState === 'some'" class="fas fa-minus" :class="$style.lock" /></button>
            <span>Notables</span>
            <WInfo text="Which notables count, and how much.
- [[Click]] a notable to step it through **Want** (it counts), **Must** (up to 3: every result has it) and off.
- The **box** on a tag's head ticks all of it; the one by **Notables** ticks every fit. Unticking keeps must-haves.
- The **number** is its weight; the best fit is 100. Click it to change it, **↺** goes back to the suggestion.
- Hover a notable to see what it does." />
            <WSearchField v-model="filter" :class="$style.end" :style="{ width: '11rem' }" things="notables or tags" data-qa="megalo-filter" />
          </div>
          <JewelLoad v-if="!pool.length" qa="megalo-list" :failed="loadFailed" :rows="8" @retry="retryPool">
            <WButton v-if="!poe2" size="sm" variant="ghost" data-qa="megalo-open-pob" @click="openPob">Open PoB builds</WButton>
          </JewelLoad>
          <div v-for="g in shownGroups" :key="g.tag" :class="$style.ngroup" data-qa="megalo-group">
            <div :class="$style.ghead">
              <button v-if="g.fits" type="button" role="checkbox" :class="[$style.box, $style.gbox, { [$style.boxOn]: groupState(g.rows) !== 'none', [$style.boxSome]: groupState(g.rows) === 'some' }]"
                :aria-checked="ariaOf(groupState(g.rows))" :aria-label="`Tick every ${g.tag} notable`" :title="groupState(g.rows) === 'all' ? `Untick every ${g.tag} notable` : `Tick every ${g.tag} notable`"
                data-qa="megalo-group-tick" @click="setRows(g.rows, groupState(g.rows) !== 'all')"><i v-if="groupState(g.rows) === 'some'" class="fas fa-minus" :class="$style.lock" /></button>
              <TagIcon :tag="g.tag" />
              <span>{{ g.tag }}</span><span :class="$style.gn">{{ g.rows.length }}</span>
            </div>
            <div :class="$style.ncols">
              <div v-for="r in g.rows" :key="r.name" :class="[$style.nrow, { [$style.on]: isOn(r.name) }]" data-qa="megalo-notable"
                role="checkbox" :aria-checked="isMust(r.name) ? 'true' : isOn(r.name) ? 'mixed' : 'false'" :data-state="isMust(r.name) ? 'must' : isOn(r.name) ? 'want' : 'off'" tabindex="0"
                @click="cycle(r.name)" @keydown.enter.space.prevent="cycle(r.name)">
                <span :class="[$style.box, { [$style.boxOn]: isOn(r.name) }]" aria-hidden="true"><i v-if="isMust(r.name)" class="fas fa-lock" :class="$style.lock" /></span>
                <span v-mod-tip="notableTip(r)" :class="$style.nname" data-no-item-tip="a passive notable, not an item: its mod card shows on hover">{{ r.name }}</span>
                <span :class="$style.ntags" aria-hidden="true"><TagIcon v-for="t in r.matched.slice(0, 2)" :key="t" :tag="t" /></span>
                <input :class="[$style.wt, { [$style.edited]: edited(r.name) }]" type="number" min="0" max="100" step="5"
                  :value="weightOf(r)" :aria-label="`Weight for ${r.name}`" data-qa="megalo-weight"
                  @click.stop @keydown.stop @change="setWeight(r, ($event.target as HTMLInputElement).value)">
                <span :class="$style.rslot"><button v-if="edited(r.name)" type="button" :class="$style.reset" :title="`Back to the suggested ${r.weight}`" @click.stop="resetWeight(r.name)"><i class="fas fa-rotate-left" aria-hidden="true" /></button></span>
              </div>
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
        <JewelFoot qa="megalo" :rule="rule" :tip="summary" :warn="ticked.length > MAX_TRADE_FILTERS ? `Only the top ${MAX_TRADE_FILTERS} go in: the trade site takes no more.` : null" :max-div="config.maxDiv" :clearable="ticked.length > 0" :can-search="ticked.length > 0"
          :get-link="searchLink" :suggest-name="saveName" @update:max-div="config.maxDiv = $event" @clear="clearPicks" @search="search">
          <WSegmented v-model="config.mode" :options="MODES" data-qa="megalo-mode" />
          <WSegmented v-if="config.mode === 'count'" :model-value="String(config.need)" :options="NEEDS" title="How many of the ticked notables a jewel needs" data-qa="megalo-need" @update:model-value="config.need = Number($event)" />
          <label v-else :class="$style.minw" title="The lowest total weight of the ticked notables a jewel has">
            <i class="fas fa-weight-hanging" aria-hidden="true" />
            <input :class="$style.num" type="number" min="0" step="10" :placeholder="String(minSuggested)" :value="config.minWeight ?? ''"
              aria-label="Minimum total weight" data-qa="megalo-min" @keydown.stop @change="setMin(($event.target as HTMLInputElement).value)">
          </label>
        </JewelFoot>
      </div>
    </WPanel>
</template>

<script setup lang="ts">
import { nextNotableState } from './cycle'
// The Jewel searcher: a tab per jewel (Forbidden Flame and Flesh is
// forbidden/ForbiddenWindow.vue, Pale Sovereign pale/PaleTab.vue). This file is
// the Megalomaniac tab: reads your build's tags, scores every notable
// Megalomaniac can roll, and searches trade for jewels with the ones you tick.
import { computed, defineAsyncComponent, inject, onBeforeUnmount, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { STAT_BY_REF_V2, ITEM_BY_REF } from '@/assets/data'
import { AppConfig, poeWebApi } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { WButton, WField, WInfo, WPanel, WSegmented, WTabs, itemArt, toast } from '../ui'
import { showWithOverlay } from '../dock/dock'
import BuildStrip from './BuildStrip.vue'
import type { SourceOption } from './BuildStrip.vue'
import JewelFoot from './JewelFoot.vue'
import JewelLoad from './JewelLoad.vue'
import JewelTagChip from './JewelTagChip.vue'
import TagIcon from '../ui/TagIcon.vue'
import { vModTip } from '../ui/tooltip/mod-line-tip'
import WSearchField from '../ui/WSearchField.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import type { ModLine } from '../ui/tooltip/mod-line-tip'
import { tradeUrl } from '../search/search'
import { priceCheckTradeStatus } from '../shared/trade-status'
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
import type { JewelTab, MegaloSource, MegaloWidget, NotablePick } from './widget'
import type { ForbiddenSource } from '../forbidden/widget'
import { forbiddenConfig } from '../forbidden/open'
import { useGoto } from '../tab-bar/goto'
import { GOTO_TARGETS } from '../tab-bar/goto-targets'
import { FLAME } from '../forbidden/notables'
import { PALE_NAME } from './pale/affinities'

// Each tab's own code loads when it's first shown.
const ForbiddenWindow = defineAsyncComponent(() => import('../forbidden/ForbiddenWindow.vue'))
const PaleTab = defineAsyncComponent(() => import('./pale/PaleTab.vue'))
const TimelessTab = defineAsyncComponent(() => import('./timeless/TimelessTab.vue'))
const RareTab = defineAsyncComponent(() => import('./rare/RareTab.vue'))

const props = defineProps<{ config: MegaloWidget }>()
const config = props.config

type BuildSourceId = MegaloSource
const SOURCES: SourceOption[] = [{ value: 'pob', label: 'PoB build', icon: 'fa-file-lines' }, { value: 'character', label: 'Character', icon: 'fa-user' }, { value: 'none', label: 'Tags only', icon: 'fa-tags' }]
const MODES = [{ value: 'count', label: 'Count' }, { value: 'weight', label: 'Weight' }]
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
const WIDTH: Partial<Record<JewelTab, string>> = { rare: '44rem', timeless: '50rem' }
const TAB_LABEL: Record<JewelTab, string> = GOTO_TARGETS['woke-megalo']
const tab = computed<JewelTab>(() => jewelTabs(poe2.value).includes(config.tab) ? config.tab : 'megalo')
// Each tab names its jewel, so it shows that jewel's item tooltip.
// Rare jewels and Timeless name no one item: those tabs have no item tooltip.
const TAB_ITEM: Record<JewelTab, string | null> = { megalo: 'Megalomaniac', forbidden: FLAME, pale: PALE_NAME, rare: null, timeless: null }
const tabOptions = computed(() => jewelTabs(poe2.value).map(t => ({ value: t, label: TAB_LABEL[t], ...(TAB_ITEM[t] ? { tip: { name: TAB_ITEM[t]! } } : {}) })))
const tabIcon = computed(() => (tab.value === 'forbidden'
  ? itemArt({ name: FLAME })
  : tab.value === 'pale' ? itemArt({ name: PALE_NAME }) : tab.value === 'rare' ? itemArt({ name: poe2.value ? 'Sapphire' : 'Cobalt Jewel' }) : tab.value === 'timeless' ? itemArt({ name: 'Lethal Pride' }) : null) ?? '/images/art/o-eternal.png')
// The Forbidden tab keeps its saved state (source, class) in the old Forbidden
// pair finder's config, which every config has.
const forbidden = computed(() => tab.value === 'forbidden' ? forbiddenConfig() : null)
// What's new's Show me opens a tab.
useGoto(config, 'woke-megalo', {
  megalo: () => { config.tab = 'megalo' },
  forbidden: () => { config.tab = 'forbidden' },
  pale: () => { config.tab = 'pale' },
  rare: () => { config.tab = 'rare' },
  timeless: () => { config.tab = 'timeless' },
  spots: { 'group-tick': () => { config.tab = 'megalo' }, 'meta-tag': () => { config.tab = 'rare' } }
})
const tagSet = shallowRef<TagSet>(POE1_TAG_SET)
// PoE 2 notable name -> its node hash (the trade option).
let poe2Hash = new Map<string, number>()
let poe2Mod: typeof import('./poe2/pool') | null = null

// ---- the notable list ----
const pool = shallowRef<Notable[]>([])
const unknown = shallowRef(0)
// Why the list didn't read (the tab shows it with Try again), or null.
const loadFailed = shallowRef<string | null>(null)
function retryPool () { loaded = false; loadFailed.value = null; loadPool().catch(() => {}) }
let loaded = false
let loadedFor: 'poe1' | 'poe2' | null = null
async function loadPool () {
  if (loaded && loadedFor === activeGame.value) return
  loaded = true
  loadedFor = activeGame.value
  loadFailed.value = null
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
    // Tried again the next time the window opens, or from Try again.
    loaded = false
    loadFailed.value = "Couldn't read the notable list: the passive tree isn't downloaded yet. Open PoB builds once to get it."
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
    loadFailed.value = "Couldn't read PoE 2's passive tree."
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
function useActive () { config.pobPath = null; forbiddenConfig().pobPath = null }

// ---- the build strip ----
const sourceOptions = computed<SourceOption[]>(() => poe2.value ? [SOURCES[2]] : SOURCES)
// PoB build and Character are the window's (Guy's pick: one build for every
// tab): the Forbidden tab follows them, unless it's on Pick a class.
function setSource (v: BuildSourceId) {
  if (poe2.value) return
  config.source = v
  const f = forbiddenConfig()
  if (v !== 'none' && f.source !== 'class') f.source = v
}
// The Forbidden tab's own strip: Pick a class stays its own.
function setSharedSource (v: ForbiddenSource) {
  const f = forbiddenConfig()
  f.source = v
  if (v !== 'class') config.source = v
}
const wm = inject<WidgetManager | undefined>('wm', undefined)
function openPob () {
  const pob = AppConfig().widgets.find(w => w.wmType === POB_BUILDS_TYPE)
  if (!wm || !pob) return
  showWithOverlay(wm, pob.wmId)
  wm.bringToTop(pob.wmId)
}

interface Source { key: string, label: string, build: BuildSource | null, name?: string, sub?: string, problem?: string }
const source = computed<Source>(() => {
  if (poe2.value) return { key: 'poe2:none', label: 'Pick the tags your PoE 2 build uses.', build: null }
  if (config.source === 'pob') {
    const path = otherPath.value ?? active.relPath.value
    const d = otherPath.value ? other.value : active.details.value
    const name = path?.replace(/\.xml$/i, '')
    if (!path) return { key: WAITING, label: 'No PoB build in use. Pick one in PoB builds.', problem: 'No PoB build in use', build: null }
    if (!d) {
      return otherPath.value && otherFailed.value
        ? { key: WAITING, label: `Couldn't read ${name}. It may have moved.`, problem: `Couldn't read ${name}. It may have moved.`, build: null }
        : { key: WAITING, label: `Reading ${name}…`, name, sub: 'reading…', build: null }
    }
    const main = mainGroupOf(d.skills)
    const gems = d.skills.filter(g => g.enabled).flatMap(g => g.gems.filter(x => x.enabled).map(x => x.name))
    return {
      key: buildKey('pob', path),
      label: `${path.replace(/\.xml$/i, '')}${d.mainSkill ? ` · ${d.mainSkill}` : ''}`,
      name,
      sub: d.mainSkill || undefined,
      build: { mainGems: main?.gems.filter(x => x.enabled).map(x => x.name) ?? [], gems, stats: d.stats }
    }
  }
  if (config.source === 'character') {
    const c = character.value
    if (!c) return { key: WAITING, label: 'No character read yet. Read it in PoB builds › Character.', problem: 'No character read yet', build: null }
    const groups = c.gems.filter(g => g.gems.length)
    const main = [...groups].sort((a, b) => b.gems.length - a.gems.length)[0]
    return {
      key: buildKey('character', c.character.name),
      label: `${c.character.name} · level ${c.character.level ?? '?'} ${c.character.class}`,
      name: c.character.name,
      sub: `level ${c.character.level ?? '?'} ${c.character.class}`,
      build: { mainGems: main?.gems.map(g => g.name) ?? [], gems: groups.flatMap(g => g.gems.map(x => x.name)) }
    }
  }
  return { key: buildKey('none', ''), label: 'Pick the tags yourself.', build: null }
})

// The Timeless tab's tree: the build shown in the strip.
const treeBuild = computed(() => config.source !== 'pob' ? config.source : otherPath.value ? other.value && { details: other.value, inUse: false } : active.details.value && { details: active.details.value, inUse: true })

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
// A whole group (or every notable that fits a tag) in one click: ticks them
// all, or unticks them all but the must-haves. Weights stay as they are.
type GroupState = 'none' | 'some' | 'all'
function groupState (rows: readonly Scored[]): GroupState {
  const on = rows.filter(r => isOn(r.name)).length
  return on === 0 ? 'none' : on === rows.length ? 'all' : 'some'
}
function ariaOf (s: GroupState): 'true' | 'false' | 'mixed' { return s === 'all' ? 'true' : s === 'some' ? 'mixed' : 'false' }
function setRows (rows: readonly Scored[], on: boolean) {
  if (waiting.value || !rows.length) return
  const mine = { ...picks.value }
  for (const r of rows) {
    if (!on && isMust(r.name)) continue
    mine[r.name] = { ...mine[r.name], on }
  }
  config.picks = { ...config.picks, [source.value.key]: mine }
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
  const out = [...groups].filter(([, rows]) => rows.length).map(([tag, rows]) => ({ tag, rows, fits: true }))
  if (other.length) out.push({ tag: q ? 'Other matches (outside your tags)' : 'Fits none of your tags', rows: other, fits: false })
  return out
})

// Every row shown under one of your tags (not the "fits none" list), as filtered.
const fitRows = computed(() => shownGroups.value.filter(g => g.fits).flatMap(g => g.rows))
const fitState = computed(() => groupState(fitRows.value))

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

// The rule as one chip: must-haves, then "1 of 6" (Count) or "180+" (Weighted sum).
const rule = computed(() => {
  const n = ticked.value.length
  if (!n) return null
  const must = mustCount.value
  if (config.mode === 'count') {
    const need = Math.min(config.need, n)
    const left = Math.min(Math.max(0, need - must), n - must)
    if (must === n) return { must, text: 'all' }
    // Only the must-haves are needed: the lock alone.
    return { must, text: must && !left ? '' : `${must ? left : need} of ${n - must}` }
  }
  return { must, text: `${minWeight.value}+ weight` }
})
// Every ticked notable off, the suggested ones too; weights you set stay.
function clearPicks () {
  if (waiting.value) return
  const mine = { ...picks.value }
  for (const r of ticked.value) mine[r.name] = { ...mine[r.name], on: false, must: undefined }
  config.picks = { ...config.picks, [source.value.key]: mine }
}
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

</script>

<style module>
.host { display: grid; flex: 1 1 auto; min-width: 0; }
.wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; font-size: var(--w-fs-sm); }
.sec { display: grid; gap: 5px; }
.head { display: flex; align-items: center; gap: 6px; color: var(--w-label); border-bottom: 1px solid var(--w-line); padding-bottom: 2px; }
.end { margin-left: auto; }
.dim { color: var(--w-dim); }
.chips { display: flex; flex-wrap: wrap; gap: 4px; }
.browse { display: grid; gap: 6px; padding: 6px; background: var(--w-well); border: 1px solid var(--w-well-line); }
.tgroup { display: grid; grid-template-columns: 8.5rem minmax(0, 1fr); gap: 8px; align-items: start; }
.glabel { color: var(--w-dim); font-size: var(--w-fs-xs); padding-top: 2px; }
/* Notables: a head per tag, then two columns of rows with a fixed weight column (pick 3). */
.ngroup { display: grid; gap: 2px; }
.ghead { display: flex; align-items: center; gap: 6px; color: var(--w-label); font-family: var(--w-label); padding-top: 4px; }
.ghead i { width: 1.1em; text-align: center; font-size: 0.85em; }
.gn { color: var(--w-dim); font-size: var(--w-fs-xs); }
.ncols { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); column-gap: 10px; }
.nrow {
  display: grid; grid-template-columns: auto minmax(0, 1fr) auto 3.1em 1.1em; align-items: center; gap: 5px;
  min-height: calc(22px * var(--w-text-scale, 1)); padding: 0 4px; border-bottom: 1px solid var(--w-line-soft); cursor: pointer; color: var(--w-dim);
}
.nrow:hover, .nrow:focus-visible { background: var(--w-well); color: var(--w-fg); outline: none; }
.nrow.on { color: var(--w-fg); }
.box {
  width: calc(13px * var(--w-text-scale, 1)); height: calc(13px * var(--w-text-scale, 1)); display: grid; place-items: center;
  border: 1px solid var(--w-chip-line, var(--w-line)); background: var(--w-chip-ground, transparent); border-radius: 2px;
}
.boxOn { background: var(--w-gold-hi); border-color: var(--w-gold-hi); }
/* A group's tick box: the row boxes' column (nrow pads 4px), all / some / none. */
.gbox { padding: 0; margin: 0 1px 0 4px; cursor: pointer; flex: none; }
.gbox:focus-visible { outline: 1px solid var(--w-gold-hi); outline-offset: 1px; }
.boxSome { background: color-mix(in srgb, var(--w-gold-hi) 55%, transparent); }
.lock { font-size: 0.6em; color: var(--w-panel-solid-base, #0a0806); }
.nname { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ntags { display: inline-flex; gap: 4px; font-size: 0.8em; }
.wt {
  width: 100%; background: transparent; border: 1px solid transparent; color: var(--w-gold-hi);
  font: inherit; font-variant-numeric: tabular-nums; text-align: right; padding: 0 2px;
  -moz-appearance: textfield;
}
.nrow:not(.on) .wt { color: var(--w-dim); }
.wt::-webkit-inner-spin-button, .wt::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
.wt:hover, .wt:focus { border-color: var(--w-line-strong); background: var(--w-well); outline: none; }
.nrow .wt.edited { color: var(--w-r-magic); }
.rslot { display: inline-flex; justify-content: center; }
.reset { background: none; border: 0; padding: 0; color: var(--w-r-magic); cursor: pointer; font-size: 0.85em; }
.more { justify-self: start; }
.minw { display: inline-flex; align-items: center; gap: 4px; padding: 0 4px; height: var(--w-ctl-h); background: var(--w-well); border: 1px solid var(--w-well-line); color: var(--w-dim); }
.num {
  width: 3.6em; background: transparent; border: 0; color: var(--w-fg); outline: none;
  font: inherit; font-variant-numeric: tabular-nums; padding: 0;
}
</style>
