<template>
  <!-- Pinned: only the tree. -->
  <div v-if="bare" :class="$style.bare">
    <WEmpty v-if="error" icon="fas fa-exclamation-triangle">{{ error }}</WEmpty>
    <WEmpty v-else-if="!tree" icon="fas fa-spinner fa-spin">Loading…</WEmpty>
    <div v-else ref="box" :class="$style.map">
      <canvas ref="canvas" :class="$style.layer" role="img" :aria-label="`Passive tree for ${shown?.title}`"
        :style="{ cursor: panning ? 'grabbing' : hovered ? 'pointer' : 'grab' }"
        @wheel.prevent="zoom" @mousedown="startPan" @mousemove="hover" @mouseleave="setHovered(null)" @dblclick="fit" />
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
        <canvas ref="canvas" :class="$style.layer" role="img" :aria-label="`Passive tree for ${shown?.title}`"
          :data-art="art ? 'ready' : 'none'"
          :style="{ cursor: panning ? 'grabbing' : hovered ? 'pointer' : 'grab' }"
          @wheel.prevent="zoom" @mousedown="startPan" @mousemove="hover" @mouseleave="setHovered(null)" @dblclick="fit" />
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
import { computed, nextTick, shallowRef, watch } from 'vue'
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
import { ascendancyIn, ascendancyScale, HOLE, nodeRadius, placedNodes, withAttributes } from './tree-view'
import { frameOf, iconSizeOf, loadPoe2TreeArt } from './tree-art'
import type { Poe2TreeArt } from './tree-art'
import { oldTreeNote } from './old-tree'
import { WEAPON_SET_COLOUR, WEAPON_SET_NAME, heldIds, weaponSetAdded as addedBySet, weaponSetText as setText, weaponSetsIn } from './weapon-sets'

const props = defineProps<{ specs: PobTreeSpec[], start: { title: string }, bare?: boolean, from?: string, pin?: () => Omit<Pin, 'opacity' | 'spots'> }>()
const emit = defineEmits<{ (e: 'close'): void }>()

const trees = computed(() => realSets(props.specs))
const at = shallowRef(0)
const shown = computed(() => trees.value[at.value] ?? trees.value[trees.value.length - 1] ?? null)
// The tree before this one, to show what it adds: `from` names it, else the one before.
const previous = computed(() => {
  if (props.from) return trees.value.find(t => t.title === props.from && t !== shown.value) ?? null
  return at.value > 0 ? trees.value[at.value - 1] : null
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
const tree = computed<Map<number, TreeNode> | null>(() => data.value ? placedNodes(data.value, ascendancy.value) : null)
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
const box = shallowRef<HTMLElement | null>(null)
const canvas = shallowRef<HTMLCanvasElement | null>(null)
const { view, hovered, panning, pxRatio, schedule, fit, zoom, startPan, hover, setHovered } = useTreeCanvas({
  box,
  layers: () => [canvas.value],
  zoom: { start: 0.02, min: 0.005, max: 0.5 },
  ready: () => tree.value != null,
  hoverNodes: () => tree.value ? [...tree.value.values()].filter(n => nodeRadius(n) > 0) : null,
  fitNodes: () => {
    const t = tree.value
    return t ? [...toIds.value, ...fromIds.value].map(id => t.get(id)).filter((n): n is TreeNode => n != null && nodeRadius(n) > 0) : []
  },
  draw: () => draw(),
  hovered: n => showNodeTip(n)
})

const COLOUR = {
  link: 'rgba(120, 110, 95, 0.35)',
  linkOn: '#c8a050',
  add: '#5ec26a',
  remove: '#e05a4a',
  node: 'rgba(90, 84, 74, 0.9)',
  nodeOn: '#d9b25f',
  lit: '#7fd4ff'
}
// The weapon set you don't hold, on the tree.
const FADED = 0.3

function stateColour (id: number): string | null {
  const s = nodeState(id, fromSet.value, toSet.value)
  if (!previous.value) return s ? COLOUR.nodeOn : null
  return s === 'add' ? COLOUR.add : s === 'remove' ? COLOUR.remove : s === 'keep' ? COLOUR.nodeOn : null
}

function draw () {
  const c = canvas.value
  const t = tree.value
  const d = data.value
  if (!c || !t || !d) return
  const g = c.getContext('2d')
  if (!g) return
  const v = view.value
  const px = pxRatio()
  const a = art.value
  g.setTransform(1, 0, 0, 1, 0, 0)
  g.clearRect(0, 0, c.width, c.height)
  if (a) {
    // The game's background, fixed to the panel as PoE 1's tree has it.
    const pattern = g.createPattern(a.background, 'repeat')
    if (pattern) { g.fillStyle = pattern; g.fillRect(0, 0, c.width, c.height) }
  }
  g.setTransform(v.zoom, 0, 0, v.zoom, v.ox, v.oy)
  if (a) {
    // The medallion the class starts sit on, and under the build's
    // ascendancy (drawn in its middle) a dark face so its passives read.
    const m = a.file.sheets.frames.coords.centre
    const [mw, mh] = a.file.frames.centre ?? [0, 0]
    if (m) g.drawImage(a.frames, m[0], m[1], m[2], m[3], -mw / 2, -mh / 2, mw, mh)
    if (ascendancy.value) {
      g.fillStyle = 'rgba(10, 9, 8, 0.82)'
      g.beginPath()
      g.arc(0, 0, HOLE + 60, 0, 2 * Math.PI)
      g.fill()
    }
  }
  // Links: grey, or lit when both ends are taken.
  g.lineCap = 'round'
  for (const link of d.file.links) {
    const a = t.get(link[0])
    const b = t.get(link[1])
    if (!a || !b || a.kind === 'mastery' || b.kind === 'mastery' || a.option || b.option) continue
    // Only links on one side of the tree: main tree, or this ascendancy
    // (the others aren't drawn, nor their links).
    if ((a.asc != null) !== (b.asc != null)) continue
    if ((a.asc != null && !a.placed) || (b.asc != null && !b.placed)) continue
    if (d.node(link[0])?.hideLinks || d.node(link[1])?.hideLinks) continue
    const ca = stateColour(a.id)
    const cb = stateColour(b.id)
    const on = ca && cb ? (ca === COLOUR.remove || cb === COLOUR.remove ? COLOUR.remove : ca === COLOUR.add || cb === COLOUR.add ? COLOUR.add : COLOUR.linkOn) : null
    g.strokeStyle = on ?? COLOUR.link
    g.globalAlpha = on && (idle(a.id) || idle(b.id)) ? FADED : 1
    // In screen pixels, so the build reads at any zoom.
    g.lineWidth = Math.max(on ? 14 : 6, (on ? 3 : 1.2) * px / v.zoom)
    g.beginPath()
    if (link.length === 4 && a.asc == null) {
      // An arc around its group's centre, the short way.
      const [, , cx, cy] = link
      const r = Math.hypot(a.x - cx, a.y - cy)
      const s = Math.atan2(a.y - cy, a.x - cx)
      let e = Math.atan2(b.y - cy, b.x - cx)
      let sweep = e - s
      while (sweep > Math.PI) sweep -= 2 * Math.PI
      while (sweep < -Math.PI) sweep += 2 * Math.PI
      e = s + sweep
      g.arc(cx, cy, r, s, e, sweep < 0)
    } else {
      g.moveTo(a.x, a.y)
      g.lineTo(b.x, b.y)
    }
    g.stroke()
  }
  g.globalAlpha = 1
  // Nodes: the game's art, as PoE 1's tree draws. Zoomed out, where the art
  // is a speck, a taken node also gets a dot that never gets smaller than a
  // few pixels, so the build stands out.
  // Screen pixels: the biggest frame, or the dots and rings zoomed out.
  const margin = Math.max(300 * v.zoom, 12 * px)
  for (const n of t.values()) {
    const col = stateColour(n.id)
    const base = nodeRadius(n)
    if (!base) continue
    const sx = n.x * v.zoom + v.ox
    const sy = n.y * v.zoom + v.oy
    if (sx < -margin || sy < -margin || sx > c.width + margin || sy > c.height + margin) continue
    const set = setOf(n.id)
    g.globalAlpha = set && idle(n.id) ? FADED : 1
    const drawn = a ? drawArt(g, a, n, col === COLOUR.nodeOn || col === COLOUR.add) : 0
    const speck = drawn * v.zoom < SPECK * px
    const r = drawn && !(speck && col) ? drawn : Math.max(base, (col ? 3.5 : 1.5) * px / v.zoom)
    g.beginPath()
    if (drawn && !(speck && col)) {
      g.arc(n.x, n.y, r, 0, 2 * Math.PI)
      // New and lost points stand out from what you have.
      if (previous.value && (col === COLOUR.add || col === COLOUR.remove)) {
        g.strokeStyle = col
        g.lineWidth = Math.max(r * 0.12, 2 * px / v.zoom)
        g.stroke()
      }
    } else {
      g.fillStyle = col ?? COLOUR.node
      if (n.kind === 'key') {
        g.moveTo(n.x, n.y - r); g.lineTo(n.x + r, n.y); g.lineTo(n.x, n.y + r); g.lineTo(n.x - r, n.y); g.closePath()
      } else {
        g.arc(n.x, n.y, r, 0, 2 * Math.PI)
      }
      g.fill()
    }
    // A weapon set passive: a ring in its set's colour (PoB 2's colours).
    if (set) {
      g.strokeStyle = WEAPON_SET_COLOUR[set] ?? COLOUR.lit
      g.lineWidth = Math.max(r * 0.35, 2 * px / v.zoom)
      g.stroke()
    }
    g.globalAlpha = 1
    if (lit.value.has(n.id) || n === hovered.value) {
      g.strokeStyle = n === hovered.value ? '#fff' : COLOUR.lit
      g.lineWidth = Math.max(r * 0.3, 2 / v.zoom)
      g.stroke()
    }
  }
}

watch([() => shown.value?.title, tree], () => { nextTick(fit) })
watch([fromSet, toSet, lit, hovered, held, art], schedule)

// Art smaller than this many screen pixels across a radius is a speck.
const SPECK = 3

// Draws a node's icon and frame from the game's art, on or off; returns the
// radius it covers in tree units (0: nothing to draw it with).
function drawArt (g: CanvasRenderingContext2D, a: Poe2TreeArt, n: TreeNode, on: boolean): number {
  const raw = data.value?.node(n.id)
  if (!raw) return 0
  const frame = frameOf(raw, on)
  const fc = frame ? a.file.sheets.frames.coords[frame] : undefined
  const fu = frame ? a.file.frames[frame] : undefined
  const size = iconSizeOf({ kind: raw.kind, icon: n.icon || raw.icon })
  const coords = a.file.sheets.icons.coords
  const ic = size ? coords[`${size}:${n.icon}`] ?? coords[`${size}:${raw.icon}`] : undefined
  if (!fc && !ic) return 0
  const k = n.placed ? ascScale.value : 1
  if (ic && size) {
    const u = a.file.icons[size] * k
    g.drawImage(on ? a.icons : a.iconsOff, ic[0], ic[1], ic[2], ic[3], n.x - u / 2, n.y - u / 2, u, u)
  }
  if (fc && fu) g.drawImage(a.frames, fc[0], fc[1], fc[2], fc[3], n.x - fu[0] * k / 2, n.y - fu[1] * k / 2, fu[0] * k, fu[1] * k)
  return (fu ? fu[0] / 2 : (size ? a.file.icons[size] / 2 : 0)) * k
}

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
