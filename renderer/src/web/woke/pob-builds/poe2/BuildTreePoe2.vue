<template>
  <!-- Pinned: only the tree. -->
  <div v-if="bare" :class="$style.bare">
    <WEmpty v-if="error" icon="fas fa-exclamation-triangle">{{ error }}</WEmpty>
    <WEmpty v-else-if="!tree" icon="fas fa-spinner fa-spin">Loading…</WEmpty>
    <div v-else ref="box" :class="$style.map">
      <canvas ref="base" :class="$style.layer" aria-hidden="true" />
      <canvas ref="canvas" :class="$style.layer" role="img" :aria-label="`Passive tree for ${shown?.title}`"
        :style="{ cursor: panning ? 'grabbing' : hovered ? 'var(--w-cur-hand, pointer)' : 'grab' }"
        @wheel.prevent="wheel" @mousedown="startPan" @mousemove="hover" @mouseleave="setHovered(null)" @dblclick="fit" />
    </div>
  </div>
  <WPanel v-else title="Passive tree" size-key="tree" width="60rem" max-height="85vh">
    <template #actions>
      <PinButton v-if="pin" :make="pin" title="Pin the tree: keep it on screen while you allocate points" />
      <button class="w-icon-btn" title="Fit the build (or double-click the tree)" @click="fit"><i class="fas fa-compress-arrows-alt" /></button>
      <button v-if="webUrl" class="w-icon-btn" title="Open on the website" @click="openWeb"><i class="fas fa-external-link-alt" /></button>
      <button class="w-icon-btn" title="Close" @click="emit('close')"><i class="fas fa-times" /></button>
    </template>
    <template #toolbar>
      <div class="flex flex-wrap gap-1">
        <WChip v-for="(t, i) in trees" :key="i" clickable :active="i === at" @click="pick(i)">{{ t.title }}</WChip>
      </div>
      <div v-if="sets.length" class="flex flex-wrap gap-1 items-center" data-weapon-sets data-goto-spot="weapon-sets" title="Weapon set passives only work while you hold that set: the other set's fade, and Totals counts this one">
        <WChip v-for="n in sets" :key="n" clickable :active="n === held" :aria-pressed="n === held" @click="held = n">
          <span :class="$style.setDot" :style="{ background: WEAPON_SET_COLOUR[n] }" />Weapon set {{ WEAPON_SET_NAME[n] }}
        </WChip>
      </div>
      <div :class="$style.tools">
        <span class="w-num text-xs w-dim whitespace-nowrap">
          <template v-if="previous">
            <span class="w-up">+{{ passivePoints }}</span><template v-if="diff.removed"> · <span class="w-down">-{{ diff.removed }} respec</span></template>
          </template>
          <template v-else>{{ passivePoints }} {{ passivePoints === 1 ? 'point' : 'points' }}</template>
          <template v-if="weaponSetText"> · <span title="Weapon set points: each set's passives only count while you hold that set">{{ weaponSetText }}</span></template>
          <template v-if="diff.addedAscendancy"> · {{ diff.addedAscendancy }} ascendancy</template>
        </span>
        <WButton size="sm" :variant="sideOpen ? 'primary' : 'default'" icon="fas fa-list" :aria-pressed="sideOpen" @click="sideOpen = !sideOpen">Totals</WButton>
      </div>
    </template>
    <template v-if="oldTree" #meta>
      <span style="color: var(--w-warn);">{{ oldTree }}</span>
    </template>
    <WEmpty v-if="error" icon="fas fa-exclamation-triangle">{{ error }}</WEmpty>
    <WEmpty v-else-if="!tree" icon="fas fa-spinner fa-spin">Loading…</WEmpty>
    <div v-else :class="$style.wrap">
      <div ref="box" :class="$style.map">
        <canvas ref="base" :class="$style.layer" aria-hidden="true" />
        <canvas ref="canvas" :class="$style.layer" role="img" :aria-label="`Passive tree for ${shown?.title}`"
          :data-art="art ? 'ready' : 'none'" :data-middle="middleState"
          :style="{ cursor: panning ? 'grabbing' : hovered ? 'var(--w-cur-hand, pointer)' : 'grab' }"
          @wheel.prevent="wheel" @mousedown="startPan" @mousemove="hover" @mouseleave="setHovered(null)" @dblclick="fit" />
      </div>
      <div v-if="sideOpen" :class="$style.side">
        <WField v-model="query" icon="fas fa-search" placeholder="Find a stat or passive" />
        <div v-if="searching" class="w-dim text-xs pt-1">{{ lit.size }} {{ lit.size === 1 ? 'node' : 'nodes' }} lit on the tree</div>
        <div :class="$style.totals" class="w-scroll">
          <template v-for="g in groups" :key="g.name">
            <div :class="$style.heading">{{ g.name }}</div>
            <div v-for="(r, i) in g.rows" :key="i" :class="$style.total" @mouseenter="rowIds = r.ids" @mouseleave="rowIds = null">
              <span :class="$style.amount" class="w-num">{{ r.amount }}</span>
              <span class="w-dim">{{ r.text }}</span>
            </div>
          </template>
          <div v-if="!groups.length" class="w-dim pt-2">Nothing in this tree says that.</div>
          <div class="w-faint text-xs pt-2">From this tree and its attribute picks: no gear, jewels or ascendancy.<template v-if="held != null"> Weapon set passives: set {{ WEAPON_SET_NAME[held] }} only.</template></div>
        </div>
      </div>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
// PoE 2's passive tree for a build, drawn from PoE 2's own tree data
// (WOKEPOET-801) the way PoE 1's build tree reads: the build's points lit,
// what it adds over the tree before it, Totals, pan and zoom, a tooltip per
// passive. The build's ascendancy sits in the middle, as in game.
import { computed, nextTick, onBeforeUnmount, shallowRef, watch } from 'vue'
import { WButton, WChip, WEmpty, WField, WPanel } from '../../ui'
import { hideTip, showTipAt, tip } from '../../ui/tooltip/tooltip'
import { realSets } from '../build-model'
import { nodeNote, nodeState, treeDiff } from '../passive-tree'
import type { TreeNode } from '../passive-tree'
import { useTreeCanvas } from '../tree-canvas'
import { filterTotals, groupTotals, matchingNodes, treeTotals } from '../tree-totals'
import type { PobTreeSpec } from '../widget'
import PinButton from '../../pins/PinButton.vue'
import type { Pin } from '../../pins/pins'
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { ascendancyIn, ascendancyScale, nodeRadius, placedNodes, withAttributes } from './tree-view'
import { loadMiddleArt, loadPoe2TreeArt, middleKey } from './tree-art'
import type { Poe2TreeArt } from './tree-art'
import { blitCache, cacheBoxFor, COLOUR, drawPlan, hoverRadius, paintTree } from './tree-paint'
import type { CacheBox } from './tree-paint'
import { oldTreeNote } from './old-tree'
import { WEAPON_SET_COLOUR, WEAPON_SET_NAME, heldIds, weaponSetAdded as addedBySet, weaponSetText as setText, weaponSetsIn } from './weapon-sets'

// `className`: the build's class (PoB's), for its own passives and its picture
// in the middle.
const props = defineProps<{ specs: PobTreeSpec[], start: { title: string }, bare?: boolean, from?: string, className?: string, pin?: () => Omit<Pin, 'opacity' | 'spots'> }>()
const emit = defineEmits<{ (e: 'close'): void }>()

const trees = computed(() => realSets(props.specs))
const at = shallowRef(0)
const shown = computed(() => trees.value[at.value] ?? trees.value[trees.value.length - 1] ?? null)
// The tree before this one, to show what it adds: `from` names it, else the one before.
const previous = computed(() => {
  if (props.from) return trees.value.find(t => t.title === props.from && t !== shown.value) ?? null
  // `shown` falls back to the last tree when saving in PoB dropped sets.
  const cur = Math.min(at.value, trees.value.length - 1)
  return cur > 0 ? trees.value[cur - 1] : null
})
watch(() => props.start, (s) => {
  const i = trees.value.findIndex(t => t.title === s.title)
  at.value = i >= 0 ? i : 0
}, { immediate: true })
function pick (i: number) { at.value = i }

const data = shallowRef<Poe2PassiveTree | null>(null)
const error = shallowRef('')
loadPoe2PassiveTree().then(d => { data.value = d }, (e: Error) => { error.value = `The passive tree didn't load: ${e.message}` })
// The game's node art (scripts/build-poe2-tree-art.mjs). Without it the tree
// draws plain dots.
const art = shallowRef<Poe2TreeArt | null>(null)
loadPoe2TreeArt().then(a => { art.value = a }, () => {})

// This tree's nodes as the tool reads them, the build's ascendancy moved to
// the middle of the tree (where the game shows it) and the rest left out.
const ascendancy = computed(() => data.value && shown.value ? ascendancyIn(data.value, shown.value) : null)
const tree = computed<Map<number, TreeNode> | null>(() => data.value ? placedNodes(data.value, ascendancy.value, props.className) : null)
// The ascendancy's art shrinks as its layout does.
const ascScale = computed(() => data.value ? ascendancyScale(data.value, ascendancy.value) : 1)
const nodeOf = computed(() => {
  const t = tree.value
  return withAttributes(id => t?.get(id), shown.value?.attributes)
})

const toIds = computed(() => shown.value?.nodes ?? [])
const fromIds = computed(() => previous.value?.nodes ?? [])
const toSet = computed(() => new Set(toIds.value))
const fromSet = computed(() => new Set(previous.value ? fromIds.value : toIds.value))
const diff = computed(() => treeDiff(tree.value, previous.value ? fromIds.value : [], toIds.value))
// Weapon set passives (PoB 2's <WeaponSet1/2/3>) are paid with weapon set
// points, not passive points: counted apart, by set.
const weaponSetAdded = computed(() => addedBySet(toIds.value, previous.value ? fromIds.value : [], shown.value?.weaponSets))
// The weapon set you hold: its passives count, the other set's fade.
const sets = computed(() => weaponSetsIn(toIds.value, shown.value?.weaponSets))
const held = shallowRef<number | null>(null)
watch(sets, (list) => { if (held.value == null || !list.includes(held.value)) held.value = list[0] ?? null }, { immediate: true })
const setOf = (id: number) => toSet.value.has(id) ? shown.value?.weaponSets?.[id] : undefined
const idle = (id: number) => { const set = setOf(id); return set != null && held.value != null && set !== held.value }
const passivePoints = computed(() => Math.max(0, diff.value.added - weaponSetAdded.value.reduce((a, b) => a + (b ?? 0), 0)))
const weaponSetText = computed(() => setText(weaponSetAdded.value, previous.value ? '+' : ''))

// A build saved on an older tree than this one (0.5 before 1.0).
const oldTree = computed(() => data.value ? oldTreeNote(shown.value, data.value.file) : null)

// ---- Totals ----
const sideOpen = shallowRef(false)
const query = shallowRef('')
const rowIds = shallowRef<number[] | null>(null)
const totals = computed(() => tree.value ? treeTotals(tree.value, heldIds(toIds.value, shown.value?.weaponSets, held.value), nodeOf.value) : [])
const groups = computed(() => groupTotals(filterTotals(totals.value, query.value)))
const searching = computed(() => query.value.trim().length >= 2)
const lit = computed(() => new Set(rowIds.value ?? (searching.value && tree.value ? matchingNodes(tree.value.values(), query.value) : [])))

// ---- drawing ----
// Two layers: the tree, drawn from a cache (tree-paint.ts), and the hover
// and search rings on top, so hovering never draws the tree again.
const box = shallowRef<HTMLElement | null>(null)
const base = shallowRef<HTMLCanvasElement | null>(null)
const canvas = shallowRef<HTMLCanvasElement | null>(null)
const radiusOf = (n: TreeNode) => hoverRadius(art.value, data.value?.node(n.id), n, ascScale.value)
const { view, hovered, panning, pxRatio, schedule, fit, zoom, startPan, hover, setHovered } = useTreeCanvas({
  box,
  layers: () => [base.value, canvas.value],
  zoom: { start: 0.02, min: 0.005, max: 0.5 },
  ready: () => tree.value != null,
  hoverNodes: () => tree.value ? [...tree.value.values()].filter(n => nodeRadius(n) > 0) : null,
  hoverRadius: radiusOf,
  fitNodes: () => {
    const t = tree.value
    return t ? [...toIds.value, ...fromIds.value].map(id => t.get(id)).filter((n): n is TreeNode => n != null && nodeRadius(n) > 0) : []
  },
  draw: () => { draw(); drawRings() },
  hovered: n => { drawRings(); showNodeTip(n) }
})

// The picture in the middle: the build's ascendancy, else its class.
const middle = shallowRef<HTMLImageElement | null>(null)
// For the fake-game check: whether it's still on its way.
const middleState = shallowRef<'loading' | 'ready' | 'none'>('none')
watch([art, ascendancy, () => props.className], ([a, asc, cls]) => {
  middle.value = null
  const url = a?.file.middle?.[middleKey(asc, cls)]
  if (!a || !url) { middleState.value = a ? 'none' : 'loading'; return }
  middleState.value = 'loading'
  const still = () => art.value?.file.middle?.[middleKey(ascendancy.value, props.className)] === url
  loadMiddleArt(url).then(img => {
    if (!still()) return
    middle.value = img
    middleState.value = 'ready'
  }, () => { if (still()) middleState.value = 'none' })
}, { immediate: true })

function stateColour (id: number): string | null {
  const s = nodeState(id, fromSet.value, toSet.value)
  if (!previous.value) return s ? COLOUR.nodeOn : null
  return s === 'add' ? COLOUR.add : s === 'remove' ? COLOUR.remove : s === 'keep' ? COLOUR.nodeOn : null
}

// The tree drawn a little past the panel's edges; panning moves it.
let cache: HTMLCanvasElement | null = null
let cacheBox: CacheBox | null = null
let cacheFresh = false
let redraw = 0
// The view changed by the mouse wheel: the old picture scaled may stand in.
let wheeling = false
// The view the last wheel notch left: a pan (drag, keys) moves it and ends the wheel.
let wheelView: { ox: number, oy: number, zoom: number } | null = null
// Something the tree shows changed: draw it again.
function invalidate () { cacheFresh = false; clearTimeout(redraw); schedule() }
// A notch at max or min zoom changes nothing and doesn't count.
function wheel (e: WheelEvent) {
  const was = view.value.zoom
  zoom(e)
  if (view.value.zoom !== was) { wheeling = true; wheelView = { ox: view.value.ox, oy: view.value.oy, zoom: view.value.zoom } }
}

function draw () {
  const c = base.value
  const t = tree.value
  const d = data.value
  if (!c || !t || !d) return
  const g = c.getContext('2d')
  if (!g) return
  const v = view.value
  const a = art.value
  g.setTransform(1, 0, 0, 1, 0, 0)
  g.clearRect(0, 0, c.width, c.height)
  if (a) {
    // The game's background, fixed to the panel as PoE 1's tree has it.
    const pattern = g.createPattern(a.background, 'repeat')
    if (pattern) { g.fillStyle = pattern; g.fillRect(0, 0, c.width, c.height) }
  }
  const px = pxRatio()
  // Panning after a notch would drag the stretched picture's gaps along: paint.
  if (wheeling && (!wheelView || v.ox !== wheelView.ox || v.oy !== wheelView.oy || v.zoom !== wheelView.zoom)) wheeling = false
  // Zooming with the wheel: the old picture scaled until the wheel rests,
  // then drawn sharp, even when zooming out leaves it short of the edges:
  // the panel was cleared to the background above, so they show plain
  // ground, never stale pixels.
  const { plan, wheeling: still } = drawPlan({ box: cache ? cacheBox : null, fresh: cacheFresh, wheeling, view: v, width: c.width, height: c.height, px })
  wheeling = still
  if (plan === 'blit') {
    blitCache(g, cache!, cacheBox!, v)
    return
  }
  if (plan === 'scaled') {
    blitCache(g, cache!, cacheBox!, v)
    clearTimeout(redraw)
    redraw = window.setTimeout(() => { wheeling = false; cacheFresh = false; schedule() }, 150)
    return
  }
  clearTimeout(redraw)
  const boxNow = cacheBoxFor(v, c.width, c.height, px)
  if (!cache) cache = document.createElement('canvas')
  if (cache.width !== boxNow.w || cache.height !== boxNow.h) { cache.width = boxNow.w; cache.height = boxNow.h }
  const cg = cache.getContext('2d')
  if (!cg) return
  const started = performance.now()
  cg.setTransform(1, 0, 0, 1, 0, 0)
  cg.clearRect(0, 0, cache.width, cache.height)
  paintTree({
    g: cg,
    view: { zoom: v.zoom, ox: boxNow.ox, oy: boxNow.oy },
    width: boxNow.w,
    height: boxNow.h,
    px,
    tree: t,
    data: d,
    art: a,
    middle: middle.value,
    ascendancy: ascendancy.value != null,
    ascScale: ascScale.value,
    colour: stateColour,
    comparing: previous.value != null,
    setOf,
    idle,
    setColour: set => WEAPON_SET_COLOUR[set] ?? COLOUR.lit
  })
  // How long it took and how many there were, for the fake-game check that
  // hovering and panning don't draw the tree again (no re-render for it).
  if (canvas.value) {
    canvas.value.dataset.drawMs = String(Math.round(performance.now() - started))
    canvas.value.dataset.draws = String(Number(canvas.value.dataset.draws ?? 0) + 1)
  }
  cacheBox = boxNow
  cacheFresh = true
  g.setTransform(1, 0, 0, 1, 0, 0)
  blitCache(g, cache, cacheBox, v)
}

// The hovered node and what a search lights, on the top layer.
function drawRings () {
  const c = canvas.value
  const g = c?.getContext('2d')
  if (!c || !g) return
  g.setTransform(1, 0, 0, 1, 0, 0)
  g.clearRect(0, 0, c.width, c.height)
  const v = view.value
  const px = pxRatio()
  const circle = (n: TreeNode, colour: string, grow: number, width: number) => {
    const r = radiusOf(n)
    if (!r) return
    g.beginPath()
    g.arc(n.x * v.zoom + v.ox, n.y * v.zoom + v.oy, Math.max(r * v.zoom, 3 * px) + grow * px, 0, 2 * Math.PI)
    g.strokeStyle = colour
    g.lineWidth = width * px
    g.stroke()
  }
  for (const id of lit.value) {
    const n = tree.value?.get(id)
    if (n) circle(n, COLOUR.lit, 2, 2.5)
  }
  if (hovered.value) circle(hovered.value, '#fff', 2, 2)
}

watch([() => shown.value?.title, tree], () => { nextTick(fit) })
watch([fromSet, toSet, held, art, middle, tree, ascScale], invalidate)
watch(lit, drawRings)
onBeforeUnmount(() => { clearTimeout(redraw); cache = null })

watch(tip, (t) => { if (!t && hovered.value) hovered.value = null })

// ---- tooltip ----

function showNodeTip (n: TreeNode | null) {
  if (!n || !canvas.value) { hideTip(); return }
  const shownNode = nodeOf.value(n.id) ?? n
  const raw = data.value?.node(n.id)
  showTipAt(canvas.value, {
    kind: 'passive',
    name: shownNode.name || (n.kind === 'start' ? 'Class start' : n.kind === 'ascstart' ? 'Ascendancy start' : n.kind === 'asc' ? (raw?.name ?? 'Ascendancy passive') : 'Passive'),
    stats: shownNode.stats.length ? shownNode.stats : raw?.stats ?? [],
    frame: n.kind === 'key' ? 'unique' : n.kind === 'notable' || n.kind === 'jewel' || (n.kind === 'asc' && n.name) ? 'rare' : 'normal',
    note: [nodeNote(nodeState(n.id, fromSet.value, toSet.value)), weaponSetNote(n.id)].filter(Boolean).join('\n') || undefined
  })
}

function weaponSetNote (id: number): string | undefined {
  const set = setOf(id)
  return set ? `Weapon set ${WEAPON_SET_NAME[set]} only: bought with weapon set points, and works only while you hold that set` : undefined
}

const webUrl = computed(() => {
  const url = shown.value?.url ?? ''
  return /^https?:\/\//i.test(url) ? url : undefined
})
function openWeb () {
  if (webUrl.value) window.open(webUrl.value)
}
</script>

<style module>
.setDot { display: inline-block; width: 0.55em; height: 0.55em; border-radius: 50%; margin-right: 0.35em; vertical-align: 0.05em; }
.wrap {
  display: flex;
  min-height: 0;
  height: min(620px, 72vh);
}
.map {
  position: relative;
  flex: 1;
  min-width: 0;
  overflow: hidden;
  border-right: 1px solid var(--w-line);
}
.bare { display: flex; width: 26rem; height: 20rem; }
.bare .map { border-right: 0; }
.layer {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
}
.tools {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-left: auto;
  flex: none;
}
.side {
  display: flex;
  flex-direction: column;
  flex: 0 0 19rem;
  min-width: 0;
  padding: 8px var(--w-pad);
}
.totals {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  overflow-wrap: anywhere;
  margin-top: 4px;
}
.total {
  display: flex;
  gap: 8px;
  padding: 2px 0;
  line-height: 1.35;
}
.total:hover { background: var(--w-line-soft); }
.amount {
  flex: 0 0 3.2rem;
  text-align: right;
  font-weight: 600;
  color: var(--w-fg);
}
.heading {
  padding: 10px 0 2px;
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
</style>
