<template>
  <WPanel ref="panel" size-key="detail" :title="strategy.name || 'Untitled'" icon="map" width="23rem" max-height="80vh"
    :busy="!!treeUrl && !atlasData && !atlasDataError">
    <template #actions>
      <button class="w-icon-btn" :class="{ 'w-icon-btn--on': editing }" title="Edit the name, currency, map device and notes" @click="editing = !editing"><i class="fas fa-pen" /></button>
      <button class="w-icon-btn" :class="{ 'w-icon-btn--on': treeOpen }" :title="treeOpen ? 'Hide the tree' : 'Show the tree'" @click="emit('toggle-tree')"><i class="fas fa-project-diagram" /></button>
      <button class="w-icon-btn" :title="copied === 'code' ? 'Copied' : 'Copy a strategy code to share or back up'" @click="copyCode"><i :class="copied === 'code' ? 'fas fa-check' : 'fas fa-share-square'" /></button>
    </template>
    <template v-if="decodeError || (atlasDataError && !atlasData)" #banner>
      <WBanner>{{ decodeError ? `This atlas tree link can't be read: ${decodeError}` : `Atlas tree data didn't load: ${atlasDataError}` }}
        <template v-if="!decodeError" #actions><WButton size="sm" @click="emit('retry')">Try again</WButton></template>
      </WBanner>
    </template>

    <div class="flex flex-col gap-1 pb-2" style="padding-left: var(--w-pad); padding-right: var(--w-pad);">
      <template v-if="editing">
        <label :class="$style.heading">Name</label>
        <input :value="strategy.name" class="w-field" spellcheck="false" placeholder="Strategy name" @change="rename(($event.target as HTMLInputElement).value)">
      </template>

      <!-- Threads -->
      <div :class="$style.heading" class="flex items-center">
        <span>Threads per map</span>
        <span v-if="oneType" class="ml-auto normal-case tracking-normal w-dim" title="Unwavering Vision: one type, up to 10">One type, up to {{ cap }}</span>
        <span v-else class="ml-auto normal-case tracking-normal w-dim w-num" title="Thread types in the map device">{{ strategy.threads.length }} of {{ slotCount }}</span>
      </div>
      <!-- Each slot (pick atlthreads A): the mechanic's art in its colour edge
           (click: pick another type), the name with the Thread's tooltip, a
           stepper and the cost with its orb. -->
      <div :class="$style.slots" @keydown.esc.stop="picking = null">
        <template v-for="(t, i) in strategy.threads" :key="i">
          <div :class="$style.slot" data-thread-slot>
            <button type="button" :class="$style.artBtn" class="w-focusable" :aria-expanded="picking === i" :aria-label="`Thread type ${i + 1}: ${t.type}. Pick another`"
              title="Pick another type" @click="picking = picking === i ? null : i"><ThreadArt :type="t.type" /></button>
            <span v-item-tip="threadTip(pricedThreads[i] ?? { ...t, item: null }, fmt)" class="w-trunc" :class="$style.threadName">{{ t.type }} Thread</span>
            <span :class="$style.step" @wheel.prevent="setCount(i, t.count + ($event.deltaY < 0 ? 1 : -1))">
              <button type="button" title="One fewer" :disabled="t.count <= 1" @click="setCount(i, t.count - 1)"><i class="fas fa-minus" /></button>
              <b class="w-num" :class="t.count > cap ? 'w-down' : ''">{{ t.count }}</b>
              <button type="button" title="One more" :disabled="t.count >= cap" @click="setCount(i, t.count + 1)"><i class="fas fa-plus" /></button>
            </span>
            <WPrice :class="$style.cost" :chaos="pricedThreads[i]?.item ? pricedThreads[i].item!.chaos * t.count : null" :divine="divine"
              none="No poe.ninja price yet: it lists Threads once the league has some" />
            <button class="w-icon-btn" :class="$style.drop" title="Take this slot out" @click="removeThread(i)"><i class="fas fa-times" /></button>
          </div>
          <!-- The type picker: a grid of mechanics, types other slots use faded. -->
          <div v-if="picking === i" :class="$style.picker" role="listbox" :aria-label="`Thread type ${i + 1}`">
            <button v-for="type in THREAD_TYPES" :key="type" type="button" role="option" :aria-selected="type === t.type" class="w-focusable"
              :class="[$style.pick, { [$style.pickOn]: type === t.type }]" :disabled="type !== t.type && strategy.threads.some(o => o.type === type)"
              :title="type !== t.type && strategy.threads.some(o => o.type === type) ? `${type}: already in another slot` : `${type} Thread`"
              @click="setType(i, type); picking = null"><ThreadArt :type="type" /><span class="w-trunc">{{ type }}</span></button>
          </div>
        </template>
        <button v-if="strategy.threads.length < slotCount" type="button" :class="[$style.slot, $style.empty]" class="w-focusable" @click="addThread">
          <i class="fas fa-plus" /> Add a Thread
        </button>
        <div v-else-if="oneType && strategy.threads.length >= 1" :class="[$style.slot, $style.empty]" title="Unwavering Vision allows one type">Locked by Unwavering Vision</div>
      </div>
      <div v-for="w in warnings" :key="w" class="text-xs w-down"><i class="fas fa-exclamation-triangle" /> {{ w }}</div>

      <!-- Currency per map -->
      <div :class="$style.heading" class="flex items-center">
        <span>Currency per map</span>
        <WPrice v-if="mapCost != null" class="ml-auto normal-case tracking-normal w-accent" :class="$style.headEnd" :chaos="mapCost" :divine="divine" title="What a map costs: its Threads and currency" />
      </div>
      <textarea class="w-input" v-if="editing" :value="strategy.scarabs" rows="4" :class="$style.textarea" placeholder="One per line: 1x Orb of Alchemy, 1x Vaal Orb…"
        @change="strategy.scarabs = ($event.target as HTMLTextAreaElement).value" />
      <template v-else-if="pricedLines.length">
        <div v-for="(p, i) in pricedLines" :key="i" v-item-tip="p.item ?? { name: p.name }" class="flex items-center gap-2">
          <WIcon :src="p.item ? ninjaIcon(p.item.type, p.item.name) ?? undefined : undefined" fallback="fas fa-coins" />
          <span class="w-num w-dim">{{ p.qty }}×</span>
          <span class="w-trunc" :title="p.item ? undefined : 'No poe.ninja match'">{{ p.item?.name ?? p.name }}</span>
          <WPrice v-if="p.item" class="ml-auto w-dim" :chaos="p.item.chaos * p.qty" :divine="divine" />
          <WPrice v-else :chaos="null" class="ml-auto" />
        </div>
      </template>
      <button v-else type="button" class="w-faint text-left hover:underline" @click="editing = true">None yet. Add what each map takes.</button>
      <!-- Your results (pick atlresults A): chips for per hour, per map and the
           count, and a button to those runs in Net worth. -->
      <div :class="$style.heading" class="flex flex-wrap items-center gap-1" data-goto-spot="results" data-results>
        <span class="whitespace-nowrap">Your results</span>
        <!-- Narrow loadout: the chips wrap under the heading instead of running out. -->
        <span class="ml-auto flex flex-wrap justify-end items-center gap-1 normal-case tracking-normal" :class="$style.headEnd">
          <template v-if="earn && (earn.perHour != null || earn.perMap != null)">
            <WChip v-if="earn.perHour != null" title="Per hour" data-result="hour"><WPrice :class="earn.perHour >= 0 ? 'w-up' : 'w-down'" :chaos="earn.perHour" :divine="divine" /><span class="w-faint">/h</span></WChip>
            <WChip v-if="earn.perMap != null" :title="`Per ${unitOf(earn.maps, earn.fights)}`" data-result="map"><WPrice :chaos="earn.perMap" :divine="divine" /><span class="w-faint">/{{ unitOf(earn.maps, earn.fights) }}</span></WChip>
            <WChip :title="`From ${earn.runs} Net worth ${earn.runs === 1 ? 'run' : 'runs'} named &quot;${strategy.name || 'Untitled'}&quot;`" data-result="count"><span class="w-num">{{ countLabel(earn.maps, earn.fights) }}</span></WChip>
            <button v-if="netWorth" type="button" class="w-icon-btn" title="Open Net worth's runs (By strategy groups them by name)" @click="openRuns">
              <ToolIcon :art="artFor('woke-net-worth')" :icon="iconFor('woke-net-worth')" :class="$style.toolIcon" />
            </button>
          </template>
          <template v-else>
            <WChip title="No runs yet" data-result="none"><span class="w-faint">– /h</span></WChip>
            <WInfo :text="`Net worth runs named **${strategy.name || 'Untitled'}** show here: per hour, per map and how many maps. Name a run as the strategy when you start it.`" />
          </template>
        </span>
      </div>

      <!-- Regexes, kept in the Regex library -->
      <div :class="$style.heading" class="flex items-center">
        <span>Regex</span>
        <span class="ml-auto flex items-center gap-1 normal-case tracking-normal" :class="$style.headEnd">
          <!-- The folder as a chip that opens it in the Regex library (pick atlresults A). -->
          <WChip v-if="libraryOn" clickable :class="$style.folderChip" :title="`Open ${folderLabel} in the Regex library`" data-regex-folder @click="openFolder">
            <i class="fas fa-folder-open" /><span class="w-trunc">{{ folderLabel }}</span>
          </WChip>
          <button v-if="libraryOn" class="w-icon-btn" title="Add a regex" @click="adding = !adding"><i class="fas fa-plus" /></button>
          <WButton v-else size="sm" title="Keeps this strategy's regexes in the Regex library, under its own folder" @click="turnLibraryOn">Turn on Regex library</WButton>
        </span>
      </div>
      <div v-for="r in regexes" :key="r.id" :class="$style.regex" @contextmenu="regexMenu($event, r)">
        <span class="w-trunc" :title="r.name">{{ r.name || 'Regex' }}</span>
        <code class="w-trunc" :class="$style.code" :title="r.text">{{ r.text }}</code>
        <button class="w-icon-btn" :title="copied === r.text ? 'Copied' : 'Copy'" @click="copy(r.text)"><i :class="copied === r.text ? 'fas fa-check' : 'far fa-copy'" /></button>
        <button class="w-icon-btn" title="Type it into the in-game search box" @click="emit('search', r.text)"><i class="fas fa-search" /></button>
      </div>
      <div v-if="strategy.regex" :class="$style.regex">
        <span class="w-trunc">Map mods</span>
        <code class="w-trunc" :class="$style.code" :title="strategy.regex">{{ strategy.regex }}</code>
        <button class="w-icon-btn" title="Copy" @click="copy(strategy.regex)"><i :class="copied === strategy.regex ? 'fas fa-check' : 'far fa-copy'" /></button>
        <button class="w-icon-btn" title="Type it into the in-game search box" @click="emit('search', strategy.regex)"><i class="fas fa-search" /></button>
      </div>
      <div v-if="adding" class="flex flex-col gap-1">
        <input v-model="newName" data-new-regex class="w-field" placeholder="Name, e.g. Map mods" spellcheck="false" @keydown.esc="adding = false">
        <div class="flex gap-1">
          <input v-model="newText" class="w-field grow" :class="$style.mono" placeholder='"!ref|mana|ele"' spellcheck="false" @keydown.enter="saveRegex" @keydown.esc="adding = false">
          <WButton size="sm" variant="primary" :disabled="!newText.trim()" @click="saveRegex">Add</WButton>
        </div>
      </div>
      <div v-if="libraryOn && !regexes.length && !strategy.regex && !adding" class="w-faint text-xs">None yet.</div>

      <!-- Map device and notes -->
      <template v-if="editing || strategy.device.trim()">
        <div :class="$style.heading">Map device and crafting</div>
        <textarea class="w-input" v-if="editing" :value="strategy.device" rows="3" :class="$style.textarea" placeholder="Scour, alch, reroll on the regex…"
          @change="strategy.device = ($event.target as HTMLTextAreaElement).value" />
        <div v-else class="whitespace-pre-wrap">{{ strategy.device }}</div>
      </template>
      <template v-if="editing || strategy.notes.trim()">
        <div :class="$style.heading">Notes</div>
        <textarea class="w-input" v-if="editing" :value="strategy.notes" rows="3" :class="$style.textarea" placeholder="Notes"
          @change="strategy.notes = ($event.target as HTMLTextAreaElement).value" />
        <div v-else class="whitespace-pre-wrap w-dim">{{ strategy.notes }}</div>
      </template>

      <!-- The tree, read -->
      <button type="button" :class="[$style.heading, $style.fold]" class="flex items-center w-focusable" :aria-expanded="!config.totalsFolded"
        title="What the taken passives add up to" @click="config.totalsFolded = !config.totalsFolded">
        <i class="fas text-xs" :class="config.totalsFolded ? 'fa-chevron-right' : 'fa-chevron-down'" />
        <span>Tree totals</span>
        <span v-if="view" class="ml-auto normal-case tracking-normal w-dim w-num">{{ view.total }} points · {{ notableCount }} notables</span>
      </button>
      <div v-if="!treeUrl" class="w-faint">
        Nothing taken yet. <button type="button" class="w-accent hover:underline" @click="emit('show-tree')">Open the tree</button> and click passives, or paste a link:
      </div>
      <input v-if="editing || !treeUrl" :value="strategy.treeUrl" class="w-field" spellcheck="false" placeholder="Atlas tree link (pathofexile.com, poeplanner, poeatlasplanner)"
        @change="pasteLink(($event.target as HTMLInputElement).value)">
      <WSkeleton v-else-if="!atlasData && !decodeError && !atlasDataError" :rows="3" :value="false" />
      <template v-else-if="config.totalsFolded" />
      <!-- What the taken passives add up to, by mechanic (Guy's pick). Hover lights them on the tree. -->
      <template v-else-if="totals">
        <WField v-if="totals.length > 1" v-model="totalsQuery" icon="fas fa-search" placeholder="Find a stat" />
        <div v-for="g in shownTotals" :key="g.mechanic" :class="$style.group">
          <div class="w-accent text-xs">{{ g.mechanic.replace(/^The /, '') }}</div>
          <div v-for="r in g.rows" :key="r.text" :class="$style.total" @mouseenter="totalsHover = r.ids" @mouseleave="totalsHover = null">{{ r.text }}</div>
        </div>
        <div v-if="!shownTotals.length" class="w-faint text-xs">{{ totalsQuery ? 'No taken passive says that.' : 'Nothing taken yet.' }}</div>
        <div v-if="view?.unknown" class="w-faint text-xs">{{ view.unknown }} not in the tree data (an old link, or old data)</div>
      </template>
      <template v-else-if="view">
        <div v-for="g in view.groups" :key="g.mechanic" :class="$style.group">
          <div class="w-accent text-xs flex items-center gap-1"><WIcon :mechanic="g.mechanic.toLowerCase()" fallback="fas fa-circle" />{{ g.mechanic }} <span class="w-faint w-num">{{ g.nodes.length }}</span></div>
          <!-- Passives as chips with their frame and the game-look tip (pick atlnodes A). -->
          <div :class="$style.chips">
            <AtlasPassiveChip v-for="n in g.nodes" :key="n.id" :node="n" :model="atlasTree" :pick="pickNumber(n.id)" :pick-text="pickOf(n.id)" :mechanic="g.mechanic" @show="emit('show-tree')" />
          </div>
        </div>
        <div v-if="view.unknown" class="w-faint text-xs">{{ view.unknown }} not in the tree data (an old link, or old data)</div>
      </template>

      <template v-if="otherStrategies.length && view">
        <div :class="$style.heading">Compare with</div>
        <select class="w-select" v-model="compareId" :class="$style.select">
          <option :value="null">Choose a strategy…</option>
          <option v-for="s in otherStrategies" :key="s.id" :value="s.id">{{ s.name || 'Untitled' }}</option>
        </select>
        <div v-if="compareError" class="w-down">{{ compareError }}</div>
        <!-- +N / −N rows of passive chips, green and red edges (pick atlnodes A). -->
        <template v-else-if="diff">
          <div v-if="diff.added.length" :class="$style.chips" data-compare="add">
            <span class="w-up w-num" :title="`Also take: ${diff.added.length} the other strategy has`">+{{ diff.added.length }}</span>
            <AtlasPassiveChip v-for="n in diff.added" :key="n.id" :node="n" :model="atlasTree" tone="add" @show="emit('show-tree')" />
          </div>
          <div v-if="diff.removed.length" :class="$style.chips" data-compare="rem">
            <span class="w-down w-num" :title="`Refund: ${diff.removed.length} the other strategy doesn't take`">−{{ diff.removed.length }}</span>
            <AtlasPassiveChip v-for="n in diff.removed" :key="n.id" :node="n" :model="atlasTree" tone="rem" @show="emit('show-tree')" />
          </div>
          <div v-if="!diff.added.length && !diff.removed.length" class="w-faint">Same notables.</div>
        </template>
      </template>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
// The strategy on the right of the Atlas window: what each map takes (Threads,
// currency), its regexes (kept in the Regex library), notes, and the tree read
// as notables by mechanic.
import { computed, inject, nextTick, onBeforeUnmount, shallowRef, watch } from 'vue'
import { WButton, WChip, WField, WPanel, WBanner, WIcon, WPrice, WSkeleton, openMenu, toast, useCopy, vItemTip } from '../ui'
import WInfo from '../ui/WInfo.vue'
import ToolIcon from '../tab-bar/ToolIcon.vue'
import { artFor, iconFor } from '../tab-bar/tools'
import ThreadArt from './ThreadArt.vue'
import AtlasPassiveChip from './AtlasPassiveChip.vue'
import { threadTip } from './thread-art'
import { netWorthOn, openNetWorthRuns, openRegexFolder, setRegexLibraryOn } from './open-elsewhere'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { ninjaIcon } from '../ui/game-icons'
import { usePriceText } from '../shared/price'
import { usePriceIndex } from '../market/price-index'
import { followRunBoard, strategyEarnings } from './run-earnings'
import { countLabel, unitOf } from '../net-worth/runs'
import { SAVE_MESSAGE } from '../regex-library/save'
import { addRegex, libraryOn as isLibraryOn, regexesIn, removeRegex } from '../regex-library/folders'
import { refileRegexes } from './strategy-ops'
import type { RegexEntry } from '../regex-library/widget'
import { decodeTree, diffTrees, overview } from './tree'
import type { AtlasNode, DecodedTree } from './tree'
import type { AtlasTreeModel } from './atlas-tree'
import { atlasTotals, filterTotals } from './totals'
import { totalsHover } from './totals-hover'
import { hasOneTypeKeystone, mapCostOf, parseCostLines, priceLines, priceThreads, threadCap, treeWarnings } from './loadout'
import { MAX_THREAD_SLOTS, THREAD_TYPES, dropDraft, regexFolderOf } from './widget'
import { strategyCode } from './strategy-code'
import type { AtlasStrategy, AtlasWidget } from './widget'

const props = defineProps<{
  config: AtlasWidget
  strategy: AtlasStrategy
  atlasData: Map<number, AtlasNode> | null
  atlasTree: AtlasTreeModel | null
  atlasDataError: string
  treeOpen: boolean
  // The tree being worked on, saved or not.
  treeUrl: string
}>()
const emit = defineEmits<{
  (e: 'toggle-tree' | 'show-tree' | 'retry'): void
  (e: 'search', text: string): void
}>()

const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
const editing = shallowRef(false)
const { copied, copy } = useCopy()
const prices = usePriceIndex()
const { fmt, divine } = usePriceText(prices.snapshot)
const wm = inject<WidgetManager>('wm')!

watch(() => props.strategy.id, () => { editing.value = false; adding.value = false; compareId.value = null; picking.value = null })

// ---- the tree link ----

function tryDecode (url: string): { tree: DecodedTree | null, error: string } {
  try {
    return { tree: decodeTree(url), error: '' }
  } catch (err) {
    return { tree: null, error: (err as Error).message }
  }
}
const decoded = computed(() => props.treeUrl ? tryDecode(props.treeUrl) : null)
const decodeError = computed(() => decoded.value?.error ?? '')
const taken = computed(() => new Set(decoded.value?.tree?.nodes ?? []))
const view = computed(() => {
  const t = decoded.value?.tree
  if (!t || !props.atlasData) return null
  // The start is free, not a point.
  const start = props.atlasTree?.start
  return overview(start != null ? { ...t, nodes: t.nodes.filter(id => id !== start) } : t, props.atlasData)
})
// ---- totals ----

const totalsQuery = shallowRef('')
const totals = computed(() => {
  const t = decoded.value?.tree
  if (!t || !props.atlasTree) return null
  return atlasTotals(props.atlasTree, t.nodes, Object.fromEntries(t.masteries.map(m => [m.node, m.effect])))
})
const shownTotals = computed(() => filterTotals(totals.value ?? [], totalsQuery.value))
watch(() => props.strategy.id, () => { totalsQuery.value = ''; totalsHover.value = null })
// A row can go while the mouse is on it (an edit, a search): its rings go too.
watch(shownTotals, () => { totalsHover.value = null })
onBeforeUnmount(() => { totalsHover.value = null })

const notableCount = computed(() => view.value?.groups.reduce((n, g) => n + g.nodes.length, 0) ?? 0)
const picks = computed(() => new Map((decoded.value?.tree?.masteries ?? []).map(m => [m.node, m.effect])))
function pickOf (id: number): string {
  const effect = picks.value.get(id)
  const choices = props.atlasTree?.variants.get(id)
  if (!choices) return ''
  return (choices.find(c => c.effect === effect) ?? choices[0]).text
}
// The picked type's number among the notable's types ("1"), for its chip.
function pickNumber (id: number): string {
  const choices = props.atlasTree?.variants.get(id)
  if (!choices) return ''
  const at = choices.findIndex(c => c.effect === picks.value.get(id))
  return String((at < 0 ? 0 : at) + 1)
}

// ---- Threads ----

const oneType = computed(() => hasOneTypeKeystone(props.atlasTree, taken.value))
const cap = computed(() => threadCap(oneType.value))
const slotCount = computed(() => oneType.value ? 1 : MAX_THREAD_SLOTS)
const warnings = computed(() => treeWarnings(props.atlasTree, taken.value, props.strategy.threads))
// The slot whose type picker is open.
const picking = shallowRef<number | null>(null)

function addThread () {
  const used = new Set(props.strategy.threads.map(t => t.type))
  const type = THREAD_TYPES.find(t => !used.has(t))
  if (!type) return
  props.strategy.threads = [...props.strategy.threads, { type, count: Math.min(cap.value, 8) }]
}
function setType (i: number, type: string) {
  props.strategy.threads = props.strategy.threads.map((t, j) => j === i ? { ...t, type } : t)
}
function setCount (i: number, count: number) {
  props.strategy.threads = props.strategy.threads.map((t, j) => j === i ? { ...t, count: Math.max(1, Math.min(cap.value, count)) } : t)
}
// No "are you sure": take it out now, offer Undo (P9).
function removeThread (i: number) {
  // The open picker belongs to a slot that moves or goes.
  picking.value = null
  const strategy = props.strategy
  const before = strategy.threads
  const gone = before[i]
  if (!gone) return
  strategy.threads = before.filter((_, j) => j !== i)
  toast(`${gone.type} Thread slot taken out`, { anchor: panel.value?.el, undo: () => { strategy.threads = before } })
}

// ---- prices ----

const items = computed(() => prices.snapshot.value?.items ?? null)
const pricedLines = computed(() => items.value ? priceLines(parseCostLines(props.strategy.scarabs), items.value) : parseCostLines(props.strategy.scarabs).map(l => ({ ...l, item: null })))
const pricedThreads = computed(() => items.value ? priceThreads(props.strategy.threads, items.value) : props.strategy.threads.map(t => ({ ...t, item: null })))
const mapCost = computed(() => mapCostOf(pricedLines.value, pricedThreads.value))

followRunBoard()
const earn = computed(() => strategyEarnings.value.get(props.strategy.name) ?? null)
const netWorth = computed(() => netWorthOn())
function openRuns () {
  if (!openNetWorthRuns(wm)) toast('Net worth is off: turn it on in Settings › Modules', { anchor: panel.value?.el })
}

// ---- regexes ----

const libraryOn = computed(() => isLibraryOn())
function openFolder () {
  if (!openRegexFolder(wm, folder.value)) toast('The Regex library window isn\'t there yet', { anchor: panel.value?.el })
}
function turnLibraryOn () {
  setRegexLibraryOn(true)
  toast('Regex library turned on', { anchor: panel.value?.el, undo: () => setRegexLibraryOn(false) })
}
const folder = computed(() => regexFolderOf(props.strategy))
const folderLabel = computed(() => folder.value.split('/').join(' › '))
// Read through the config, so an edit in the library shows here at once.
const regexes = computed<RegexEntry[]>(() => regexesIn(folder.value))
const adding = shallowRef(false)
const newName = shallowRef('')
const newText = shallowRef('')
watch(adding, (on) => { if (on) nextTick(() => panel.value?.el?.querySelector<HTMLInputElement>('[data-new-regex]')?.focus()) })

function saveRegex () {
  const text = newText.value.trim()
  if (!text) return
  const res = addRegex(folder.value, newName.value.trim() || 'Regex', text)
  if (res !== 'saved') toast(SAVE_MESSAGE[res], { anchor: panel.value?.el })
  newName.value = ''
  newText.value = ''
  adding.value = false
}

function regexMenu (e: MouseEvent, r: RegexEntry) {
  openMenu(e, [
    { label: 'Copy', icon: 'far fa-copy', action: () => { copy(r.text).catch(() => {}) } },
    { label: 'Search with it', icon: 'fas fa-search', action: () => emit('search', r.text) },
    { separator: true },
    {
      label: 'Remove',
      icon: 'fas fa-trash',
      danger: true,
      action: () => {
        const undo = removeRegex(r.id, folder.value)
        toast(`Removed "${r.name || r.text}" from the Regex library`, { anchor: panel.value?.el, undo })
      }
    }
  ])
}

// A rename takes the strategy's regex folder with it.
// A link pasted here replaces the tree, and any unsaved edit of it.
function pasteLink (text: string) {
  props.strategy.treeUrl = text.trim()
  dropDraft(props.config, props.strategy)
}

function rename (name: string) {
  const next = name.trim()
  if (next === props.strategy.name) return
  props.strategy.name = next
  refileRegexes(props.strategy, props.config.strategies)
}

function copyCode () {
  const regexesOut = regexes.value.map(r => ({ name: r.name, text: r.text }))
  // The tree on screen, saved or not.
  copy(strategyCode([{ ...props.strategy, treeUrl: props.treeUrl, regexes: regexesOut }]), 'code').catch(() => {})
}

// ---- compare ----

const compareId = shallowRef<number | null>(null)
const otherStrategies = computed(() => props.config.strategies.filter(s => s.id !== props.strategy.id && s.treeUrl))
const compare = computed(() => {
  const other = props.config.strategies.find(s => s.id === compareId.value)
  return other ? tryDecode(other.treeUrl) : null
})
const compareError = computed(() => compare.value?.error ?? '')
const diff = computed(() => {
  const a = decoded.value?.tree
  const b = compare.value?.tree
  const data = props.atlasData
  if (!a || !b || !data) return null
  const d = diffTrees(a, b)
  const named = (ids: number[]) => ids
    .map(id => data.get(id))
    .filter((n): n is AtlasNode => !!n && (n.kind === 'notable' || n.kind === 'keystone'))
    .sort((x, y) => x.name.localeCompare(y.name))
  return { added: named(d.added), removed: named(d.removed) }
})
</script>

<style module>
.heading {
  padding: 8px 0 2px;
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
.slots {
  display: grid;
  gap: 3px;
}
.slot {
  position: relative;
  display: flex;
  align-items: center;
  gap: 7px;
  min-height: 34px;
  padding: 3px 6px;
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  background: var(--w-panel-2);
}
.artBtn { flex: none; display: inline-flex; border-radius: var(--w-r-sm); }
.artBtn:hover > span, .artBtn[aria-expanded="true"] > span { outline: 1px solid var(--w-accent); }
.threadName { flex: 1; min-width: 0; }
.step {
  flex: none;
  display: inline-flex;
  align-items: center;
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
}
.step button { width: 20px; height: 20px; display: grid; place-items: center; color: var(--w-dim); font-size: calc(10px * var(--w-text-scale, 1)); }
.step button:hover:not(:disabled) { color: var(--w-fg); }
.step button:disabled { opacity: 0.35; }
.step b {
  min-width: 22px;
  text-align: center;
  font-weight: 600;
  color: var(--w-fg);
  border-left: 1px solid var(--w-line);
  border-right: 1px solid var(--w-line);
}
.cost { min-width: 3.5rem; justify-content: flex-end; }
.picker {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 4px;
  padding: 6px;
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  background: var(--w-panel-solid-base);
}
/* Long names (Ultimatum, Expedition) stay inside their cell. */
.pick > span { max-width: 100%; font-size: var(--w-fs-xs); }
.pick {
  display: grid;
  justify-items: center;
  gap: 2px;
  min-width: 0;
  padding: 3px 0;
  border-radius: var(--w-r-sm);
  font-size: var(--w-fs-caps);
  color: var(--w-dim);
}
.pick:hover:not(:disabled) { background: var(--w-line-soft); color: var(--w-fg); }
.pick:disabled { opacity: 0.4; cursor: default; }
.pickOn { color: var(--w-accent); background: var(--w-panel-2); }
.chips { display: flex; flex-wrap: wrap; align-items: center; gap: 3px; padding-top: 2px; }
.folderChip { max-width: 11rem; gap: 4px; }
.headEnd { font-family: var(--w-body); font-size: var(--w-fs-sm); letter-spacing: 0; }
.toolIcon { width: 16px; height: 16px; }
.empty {
  justify-content: center;
  border-style: dashed;
  color: var(--w-faint);
  font-size: var(--w-fs-sm);
}
button.empty:hover { color: var(--w-fg); }
.drop {
  flex: none;
  visibility: hidden;
}
.slot:hover .drop, .slot:focus-within .drop { visibility: visible; }
.select {
  width: 100%;
  height: 24px;
  padding: 0 4px;
  font-size: var(--w-fs-md);
  color: var(--w-fg);
  background: var(--w-panel-2);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
}
.regex {
  display: grid;
  grid-template-columns: minmax(0, 0.8fr) minmax(0, 1.2fr) auto auto;
  align-items: center;
  gap: 4px;
}
.code, .mono { font-family: var(--w-num); font-size: var(--w-fs-sm); }
.code { color: var(--w-dim); }
.fold { width: 100%; gap: 6px; text-align: left; }
.fold:hover { color: var(--w-fg); }
.total { padding: 1px 4px; line-height: 1.35; color: var(--w-dim); border-radius: var(--w-r-sm); }
.total:hover { background: var(--w-line-soft); color: var(--w-fg); }
.group {
  padding: 3px 0;
  border-bottom: 1px solid var(--w-line-soft);
}
.textarea {
  width: 100%;
  padding: 4px 8px;
  font-size: var(--w-fs-md);
  color: var(--w-fg);
  background: var(--w-panel-2);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  resize: vertical;
}
</style>
