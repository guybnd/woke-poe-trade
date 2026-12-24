<template>
  <canvas v-if="!native" v-show="shown" ref="canvas" :class="$style.layer" data-tree-overlay aria-hidden="true" />
  <div v-if="!native && shown && left != null" :class="$style.count">
    {{ countText }}<span v-if="refundLeft" :class="$style.refund"> · {{ refundLeft }} to refund</span><template v-if="treeTitle"> · {{ treeTitle }}</template>
    <div v-if="ascNames" :class="$style.asc">Ascendancy: {{ ascNames }}</div>
  </div>
</template>

<script setup lang="ts">
// The active PoB build drawn over the game's own passive tree, from a hotkey.
// Drawn over the game, so it never takes a click. Only what's still to take
// shows; lit (allocated) lines in game are left alone. The build's
// ascendancy is drawn too, in its bubble beside the class start (asc-layout.ts).
import { computed, inject, nextTick, onMounted, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { Host, MainProcess } from '@/web/background/IPC'
import type { TreeMarks } from '@ipc/types'
import { hostRequest } from '../shared/host'
import { drawnNatively } from '../shared/native'
import { useZone } from '../shared/zone'
import { panelsHidden } from '../shared/hide-all'
import { toast } from '../ui'
import { useActiveBuild } from './active'
import { loadoutOf, realSets, treeAfter } from './build-model'
import { loadPassiveTree, passiveTreeArt } from './passive-tree'
import type { TreeArt, TreeNode } from './passive-tree'
import { markTreeOverlaySeen, registerTreeDrawer, treeOn, treeOverlaySeen } from './tree-toggle'
import type { BuildLine, BuildPath } from './tree-overlay'
import { POB_BUILDS_TYPE, isTreeHotkeyTarget, treeHotkeyOf } from './widget'
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../modules'
import { atlasDrawer } from '../atlas/atlas-overlay-toggle'
import type { PobTreeSpec } from './widget'

interface Fit { zoom: number, ox: number, oy: number }
type FitReply =
  | { ok: true, fit: Fit, lit: boolean[], extraLit?: boolean[], width: number, height: number }
  | { ok: false, reason: string }

const canvas = shallowRef<HTMLCanvasElement>()
// Shared, so the dock card and menu show whether it's drawn.
const on = treeOn
const shown = shallowRef(false)
const left = shallowRef<number | null>(null)
// Ascendancy points still to take, apart from the passives.
const ascLeft = shallowRef(0)
// Points taken in game off the build, when marking them is on.
const refundLeft = shallowRef(0)
const countText = computed(() => (left.value ? `${left.value} to take` : 'Tree done') +
  (ascLeft.value ? ` · ${ascLeft.value} ascendancy` : ''))
// The drawn tree's title, when the build has more than one.
const treeTitle = shallowRef('')

let all: Map<number, TreeNode> | null = null
let sentPoints: Map<number, TreeNode> | null = null
let path: BuildPath | null = null
let probes: number[][] = []
// The same for the build's ascendancy, moved into its bubble; null when it
// has none. Its nodes and lines are in `placed`, the tree with the moved
// copies, which drawing reads from.
let ascPath: BuildPath | null = null
let placed: Map<number, TreeNode> | null = null
// The tree's ascendancy notables in the build's order, shown under the count.
const ascNames = shallowRef('')
let taken = new Set<number>()
// Lines outside the build, their probes, and the nodes they show taken that
// the build doesn't have (refund). Empty when marking them is off.
let offLines: BuildLine[] = []
let offProbes: number[][] = []
// Whether main has these probes (they're sent only when they change).
let offSent = false
let refund = new Set<number>()
let refundLit: BuildLine[] = []
// Nodes never to refund: the build's own, and those a later tree of the
// build takes (taking them early isn't a refund).
let keep = new Set<number>()
// The build's class start: its first lines are off the build, as PoB leaves
// the start out of a tree's nodes.
let starts = new Set<number>()
// Following your level (no set picked by hand), a tree you've taken all of
// hands over to the next one: a guide's "Level 24" tree is done well before
// level 33, and drawing nothing then is no help.
let follow = false
let trees: PobTreeSpec[] = []
let drawn: PobTreeSpec | null = null
let passed = new Set<PobTreeSpec>()
let treeArt: TreeArt | null = null
// Loaded on the first draw, to keep it out of the startup JS.
let lib: typeof import('./tree-overlay') | null = null
// Screen pixels of the game window, as the fit gives them.
let view: Fit & { width: number, height: number } | null = null
let busy = false
// Something changed while a fit was running: fit once more after it.
let again = false
// The rerun after a handover reads the screen as a first read would.
let againFresh = false

const active = useActiveBuild()

// quiet: no note when the tree isn't open (the dock icon then opens the
// window instead). hide: hide the overlay while the screen is read (a quiet
// start from the dock icon doesn't). Whether it drew.
async function start (quiet = false, hide = !quiet): Promise<boolean> {
  const d = active.details.value
  if (!d) { if (!quiet) note('Pick an active build in PoB builds first.'); return false }
  const tree = loadoutOf(d, active.level.value, active.act.value, active.loadout.value).tree
  if (!tree?.nodes?.length) { if (!quiet) note('The active build has no passive tree.'); return false }
  try {
    lib ??= await import('./tree-overlay')
    all = await loadPassiveTree()
  } catch (err) {
    if (!quiet) note((err as Error).message)
    return false
  }
  const art = passiveTreeArt()
  if (!art) return false
  if (sentPoints !== all) {
    await hostRequest('tree-overlay-points', lib.fitPoints(all))
    sentPoints = all
  }
  treeArt = art
  trees = realSets(d.trees)
  follow = !active.loadout.value?.skillSet
  passed = new Set()
  usePath(tree)
  on.value = true
  // A quiet start (the dock icon while playing) mostly finds no tree: it
  // reads the screen as it is rather than blinking the whole overlay.
  const ok = await refit(true, hide)
  if (ok) markTreeOverlaySeen()
  if (!ok) {
    on.value = false
    if (!quiet) note('Open the passive tree first (no tree found on screen).')
  }
  return ok
}

function usePath (tree: PobTreeSpec) {
  drawn = tree
  path = lib!.buildPath(all!, tree.nodes ?? [], treeArt!)
  const ids = tree.nodes ?? []
  // Only the class's own ascendancy has a place in the game's tree.
  const lay = lib!.placeAscendancies(all!, new Set(ids), treeArt!, treeArt!.groups.length, true)
  const asc = lay.nodes[0]?.asc
  if (asc) {
    placed = new Map(all!)
    for (const n of lay.nodes) placed.set(n.id, n)
    ascPath = lib!.ascPath(placed, ids, { ...treeArt!, groups: [...treeArt!.groups, ...lay.groups] }, asc)
  } else {
    placed = all
    ascPath = null
  }
  // One read of the screen checks both: the passives' lines, then the
  // ascendancy's.
  probes = [...lib!.probesOf(path, placed!), ...(ascPath ? lib!.probesOf(ascPath, placed!) : [])]
  if (markRefunds()) {
    offLines = lib!.offBuildLines(all!, ids, treeArt!)
    offProbes = lib!.lineProbes(offLines, all!)
    offSent = false
    const inBuild = new Set(ids)
    keep = new Set(ids)
    starts = new Set()
    for (const l of offLines) {
      if (all!.get(l.a)?.kind === 'start' && inBuild.has(l.b)) starts.add(l.a)
      if (all!.get(l.b)?.kind === 'start' && inBuild.has(l.a)) starts.add(l.b)
    }
    if (follow) {
      const seen = new Set<PobTreeSpec>([...passed])
      for (let t = treeAfter(trees, tree, seen); t; t = treeAfter(trees, t, seen)) {
        seen.add(t)
        for (const id of t.nodes ?? []) keep.add(id)
      }
    }
  } else {
    if (offLines.length) offSent = false
    offLines = []
    offProbes = []
  }
  // Named for the class's own ascendancy, drawn or not (bloodlines aside).
  const main = asc ?? lib!.buildAscendancy(all!, ids)
  ascNames.value = ids.map(id => all!.get(id)).filter(n => n?.kind === 'asc' && n.name && n.asc === main).map(n => n!.name).join(' · ')
  treeTitle.value = trees.length > 1 ? tree.title : ''
}

// Everything drawn: the passives' path and the ascendancy's.
// Off by the build tool's setting only; on by default.
function markRefunds (): boolean {
  return active.pobWidget.value?.treeRefunds !== false
}

function shownPath (): BuildPath | null {
  if (!path || !ascPath) return path
  return { nodes: [...path.nodes, ...ascPath.nodes], lines: [...path.lines, ...ascPath.lines] }
}

function stop () {
  if (!on.value) return
  on.value = false
  shown.value = false
  put(null)
  left.value = null
  ascLeft.value = 0
  refundLeft.value = 0
  refund = new Set()
  refundLit = []
  view = null
  hostRequest('tree-overlay-stop', null).catch(() => {})
}

// Off the screen first, so the capture only sees the game.
async function refit (fresh = false, hideOverlay = fresh): Promise<boolean> {
  if (!path) return true
  if (busy) { again = true; return true }
  busy = true
  again = false
  // A first read hides the whole overlay for a moment: a pinned card, a pin
  // or a toast over the tree would hide it from the capture.
  const hideAll = fresh && hideOverlay
  try {
    if (hideAll) document.body.style.visibility = 'hidden'
    await gone()
    const asked = path
    const extra = offSent ? undefined : offProbes
    const reply = hostRequest('tree-overlay-fit', { probes, extra, fresh }) as Promise<FitReply>
    // Not the passive tree after all: the atlas is loading by then.
    const atlas = fresh ? atlasDrawer() : null
    if (atlas?.ready()) atlas.prepare()
    const res = await reply
    if (hideAll) document.body.style.visibility = ''
    // A new start chose another tree meanwhile: this read was of the old one.
    if (!on.value || path !== asked) return true
    if (!res.ok) {
      // The tree closed (or something covers it): nothing to draw any more.
      if (!fresh) stop()
      return false
    }
    view = { ...res.fit, width: res.width, height: res.height }
    taken = lib!.takenNodes(shownPath()!, res.lit)
    offSent = true
    let extraLit = res.extraLit ?? []
    // Read against other lines (main restarted, or a lost send): send again.
    if (extraLit.length !== offLines.length) { offSent = false; extraLit = [] }
    // A build node reached off the build's own lines (another way there, or
    // just its first node from the class start) is taken all the same.
    const inPath = new Set(path.nodes.map(n => n.id))
    offLines.forEach((l, i) => {
      if (!extraLit[i]) return
      if (inPath.has(l.a)) taken.add(l.a)
      if (inPath.has(l.b)) taken.add(l.b)
    })
    left.value = path.nodes.filter(n => !taken.has(n.id)).length
    ascLeft.value = ascPath ? ascPath.nodes.filter(n => !taken.has(n.id)).length : 0
    refund = offLines.length ? lib!.refundNodes(offLines, extraLit, new Set([...taken, ...starts]), keep) : new Set()
    refundLit = offLines.filter((l, i) => extraLit[i] && (refund.has(l.a) || refund.has(l.b)))
    refundLeft.value = refund.size
    // Only the passives hand over: ascendancy points come from the labyrinth,
    // not from levels.
    const next = !left.value && follow && drawn ? treeAfter(trees, drawn, passed) : null
    if (next) {
      // Read the screen again for the next tree's lines (the finally does).
      passed.add(drawn!)
      usePath(next)
      again = true
      againFresh = hideAll
      return true
    }
    shown.value = true
    draw()
    return true
  } catch (err) {
    note((err as Error).message)
    stop()
    return false
  } finally {
    if (hideAll) document.body.style.visibility = ''
    busy = false
    const redo = againFresh
    againFresh = false
    if (again && on.value) refit(redo).catch(() => {})
  }
}

function draw () {
  const cur = shownPath()
  const nodes = placed ?? all
  if (!view || !cur || !nodes) return
  const todo = cur.nodes.filter(n => !taken.has(n.id))
  const big = (n: TreeNode) => n.kind === 'notable' || n.kind === 'key' || n.kind === 'jewel' || (n.kind === 'asc' && n.name !== '')
  put({
    view,
    strokes: [
      { colour: 'rgba(70, 215, 255, 0.9)', lines: lib!.lineMarks(cur.lines.filter(l => !taken.has(l.a) || !taken.has(l.b)), nodes) },
      { colour: 'rgba(70, 215, 255, 0.95)', rings: lib!.ringMarks(todo.filter(n => !big(n))) },
      { colour: 'rgba(255, 220, 90, 0.95)', rings: lib!.ringMarks(todo.filter(big)) },
      ...lib!.refundMarks(refundLit, refund, nodes)
    ],
    note: {
      top: 305 / 1440,
      line: [
        { text: countText.value },
        ...(refundLeft.value ? [{ text: ` · ${refundLeft.value} to refund`, colour: 'rgb(235, 64, 52)' }] : []),
        ...(treeTitle.value ? [{ text: ` · ${treeTitle.value}` }] : [])
      ],
      under: ascNames.value ? [{ text: `Ascendancy: ${ascNames.value}`, colour: 'rgb(255, 220, 90)' }] : [],
      underBold: false
    }
  })
}

// In the native app the drawing goes to it: the page is hidden while you play,
// so it has no canvas on screen and gets no frames.
const native = drawnNatively('tree-marks')
function put (marks: TreeMarks | null) {
  if (native) Host.sendEvent({ name: 'OVERLAY->MAIN::woke-dock', payload: { kind: 'tree-marks', of: 'build', marks } })
  else if (marks && canvas.value) lib!.paintMarks(canvas.value, marks)
}
// Off the screen before the game is read. The native app sees to that itself.
async function gone () {
  shown.value = false
  if (native) { put(null); return }
  await nextTick()
  await frames(2)
}

function frames (n: number) {
  return new Promise<void>(resolve => {
    const step = () => { if (--n <= 0) resolve(); else requestAnimationFrame(step) }
    requestAnimationFrame(step)
  })
}

function note (text: string) {
  toast(text, { ms: 3000 })
}

const hotkey = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  if (!isTreeHotkeyTarget(e.target)) return
  onHotkey().catch(() => {})
})

// The one key draws on whichever tree is open: the active build on the
// passive tree, or the selected atlas strategy on the atlas tree. The tree
// last drawn on is tried first, as that's most likely the one open again.
let atlasFirst = false
// A press while the last one is still reading the screen is dropped: two
// reads at once would capture each other's hidden overlay coming back.
let pressing = false
async function onHotkey () {
  if (pressing) return
  pressing = true
  try { await press() } finally { pressing = false }
}
async function press () {
  if (on.value) { stop(); return }
  const atlas = atlasDrawer()
  if (atlas?.isOn()) { atlas.stop(); return }
  if (!atlas?.ready()) {
    // PoB builds off: the key is only here for the atlas drawing.
    if (!isWidgetTypeOn(AppConfig(), POB_BUILDS_TYPE)) { note('Select an atlas strategy with a tree first.'); return }
    await start(); return
  }
  const build = Boolean(active.details.value)
  if (!build) { await atlas.start(); return }
  const tryAtlas = () => atlas.start(true)
  const tryPassive = async () => { const ok = await start(true, true); if (ok) markTreeOverlaySeen(); return ok }
  for (const isAtlas of atlasFirst ? [true, false] : [false, true]) {
    if (await (isAtlas ? tryAtlas() : tryPassive())) { atlasFirst = isAtlas; return }
  }
  note('Open the passive tree or the atlas tree first (neither found on screen).')
}

const unregister = registerTreeDrawer({
  isOn: () => on.value,
  start,
  stop
})
// A one-time tip the first time you open the game's tree (P) with a build in
// use: how to draw it. Gone for good once shown, or once you've drawn it
// (treeOverlaySeen, which also clears the card's New and the panel tip).
// Only the default P: the game lets you rebind it, and then the card and
// panel are where you find it.
const TIP_KEY = 'woke-tree-overlay-tip'
const tipShown = shallowRef(readTip())
function readTip () { try { return localStorage.getItem(TIP_KEY) === '1' } catch { return true } }
const tipWanted = computed(() => !tipShown.value && !treeOverlaySeen.value && Boolean(active.details.value))
watch(tipWanted, (want) => { hostRequest('tree-overlay-tip', want).catch(() => {}) }, { immediate: true })
function showTip () {
  if (!tipWanted.value || on.value) return
  tipShown.value = true
  try { localStorage.setItem(TIP_KEY, '1') } catch {}
  const w = active.pobWidget.value
  const key = w ? treeHotkeyOf(w) : null
  toast(key
    ? `Tip: press ${key} to draw your build on the passive tree. Clicking the build's dock icon does it too.`
    : 'Tip: click the build\'s dock icon to draw your build on the passive tree.', { ms: 8000 })
}

const events = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'tree-overlay') return
  const e = data as { kind: 'move', dx: number, dy: number } | { kind: 'settle' } | { kind: 'hide' } | { kind: 'tree-key' }
  if (e.kind === 'tree-key') { showTip(); return }
  if (!on.value) return
  if (e.kind === 'move') {
    if (view && !busy) { view.ox += e.dx; view.oy += e.dy; if (!native) draw() }
  } else if (e.kind === 'hide') {
    shown.value = false
  } else {
    refit().catch(() => {})
  }
})

const zone = useZone()
watch(() => zone.name, stop)
// Opening the overlay brings panels up over the tree.
const wm = inject<WidgetManager>('wm')!
watch(() => wm.active.value, (a) => { if (a) stop() })
watch(panelsHidden, (h) => { if (h) stop() })
// The refund setting, changed with the tree drawn: redraw with it now.
watch(() => active.pobWidget.value?.treeRefunds, () => {
  if (!on.value || !drawn || !lib) return
  usePath(drawn)
  refit().catch(() => {})
})

let onResize: (() => void) | undefined
onMounted(() => {
  onResize = () => { if (shown.value && !native) draw() }
  window.addEventListener('resize', onResize)
})
onUnmounted(() => {
  hotkey.abort()
  unregister()
  events.abort()
  if (onResize) window.removeEventListener('resize', onResize)
  stop()
})
</script>

<style module>
.layer { position: fixed; inset: 0; width: 100vw; height: 100vh; pointer-events: none; z-index: 40; }
.refund { color: rgb(235, 64, 52); }
.asc { font-weight: 400; text-align: center; color: rgb(255, 220, 90); }
.count {
  position: fixed;
  left: 50%;
  /* Below the Skills header's buttons. */
  top: calc(100vh * 305 / 1440);
  transform: translateX(-50%);
  pointer-events: none;
  z-index: 40;
  padding: 1px 8px;
  border-radius: 3px;
  background: rgba(10, 10, 8, 0.85);
  color: rgb(70, 215, 255);
  font: 700 calc(13px * var(--w-text-scale, 1)) / 1.4 var(--w-num, sans-serif);
}
</style>
