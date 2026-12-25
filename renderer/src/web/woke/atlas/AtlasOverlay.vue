<template>
  <canvas v-if="!native" v-show="shown" ref="canvas" :class="$style.layer" data-atlas-overlay aria-hidden="true" />
  <div v-if="!native && shown && left != null" :class="$style.count" data-atlas-overlay-count>
    {{ left ? `${left} to take` : 'Strategy done' }}<span v-if="refundLeft" :class="$style.refund"> · {{ refundLeft }} to refund</span> · {{ title }}
    <div v-if="legend.length" :class="$style.legend">
      <span v-for="m in legend" :key="m.name" :style="{ color: m.colour }">{{ m.name }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
// The selected atlas strategy drawn over the game's own atlas tree, from the
// tree hotkey (TreeOverlay.vue hands over when the atlas tree is open). The
// same reading and drawing as the passive tree's build: what's still to take,
// and points taken in game off the strategy marked to refund.
import { inject, onMounted, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { AppConfig } from '@/web/Config'
import { Host, MainProcess } from '@/web/background/IPC'
import type { TreeMarks } from '@ipc/types'
import { hostRequest } from '../shared/host'
import { drawnNatively } from '../shared/native'
import { useZone } from '../shared/zone'
import { panelsHidden } from '../shared/hide-all'
import { toast } from '../ui'
import type { TreeNode } from '../pob-builds/passive-tree'
import type { BuildLine, BuildPath } from '../pob-builds/tree-overlay'
import type { AtlasTreeModel } from './atlas-tree'
import { decodeTree } from './tree'
import { ATLAS_TYPE, retryAtlasData, atlasDataNow, workingTree } from './widget'
import type { AtlasStrategy, AtlasWidget } from './widget'
import { atlasOn, registerAtlasDrawer } from './atlas-overlay-toggle'
import { NO_MECHANIC, planColours } from './mechanic-colours'
import { isWidgetTypeOn } from '../modules'

interface Fit { zoom: number, ox: number, oy: number }
type FitReply =
  | { ok: true, fit: Fit, lit: boolean[], extraLit?: boolean[], width: number, height: number }
  | { ok: false, reason: string }

const canvas = shallowRef<HTMLCanvasElement>()
const on = atlasOn
const shown = shallowRef(false)
const left = shallowRef<number | null>(null)
const refundLeft = shallowRef(0)
const title = shallowRef('')
// The plan in its mechanics' colours, named under the count.
const legend = shallowRef<Array<{ name: string, colour: string }>>([])
let colourOf = new Map<string, string>()

let lib: typeof import('../pob-builds/tree-overlay') | null = null
let model: AtlasTreeModel | null = null
let sentPoints: AtlasTreeModel | null = null
let path: BuildPath | null = null
let probes: number[][] = []
let offLines: BuildLine[] = []
let offProbes: number[][] = []
let offSent = false
let keep = new Set<number>()
let taken = new Set<number>()
let refund = new Set<number>()
let refundLit: BuildLine[] = []
let view: Fit & { width: number, height: number } | null = null
let busy = false
let again = false

function atlasWidget (): AtlasWidget | undefined {
  return AppConfig().widgets.find(w => w.wmType === ATLAS_TYPE) as AtlasWidget | undefined
}

// The strategy picked in Atlas strategies, with its link (unsaved edits too).
function selected (): { w: AtlasWidget, s: AtlasStrategy, url: string } | null {
  const w = atlasWidget()
  // A widget the Atlas window hasn't opened yet has no list (normalize fills it).
  const s = w?.strategies?.find(s => s.id === w.selectedId)
  if (!w || !s) return null
  const url = (workingTree(w, s) ?? '').trim()
  return url ? { w, s, url } : null
}

// The atlas tree data, loaded the way the Atlas window loads it. A failed
// download is tried again on the next press.
async function loadModel (dataUrl: string): Promise<AtlasTreeModel> {
  let state = atlasDataNow(dataUrl)
  if (state.atlasDataError.value && !state.atlasTree.value) state = retryAtlasData(dataUrl, true)
  const { atlasTree, atlasTreeError, atlasDataError } = state
  if (atlasTree.value) return atlasTree.value
  return await new Promise((resolve, reject) => {
    const timer = setTimeout(() => { stopWatch(); reject(new Error('The atlas tree data is still loading. Press again in a moment.')) }, 8_000)
    const stopWatch = watch([atlasTree, atlasTreeError, atlasDataError], ([tree, treeErr, dataErr]) => {
      if (!tree && !treeErr && !dataErr) return
      clearTimeout(timer)
      queueMicrotask(() => stopWatch())
      if (tree) resolve(tree)
      else reject(new Error(treeErr || dataErr))
    }, { immediate: true })
  })
}

// quiet: no note when the atlas tree isn't on screen (the tree hotkey tries
// the passive tree too). Anything else wrong is always said. Whether it drew.
async function start (quiet = false): Promise<boolean> {
  const sel = selected()
  if (!sel) { if (!quiet) note('Pick a strategy with an atlas tree in Atlas strategies first.'); return false }
  let ids: number[]
  try {
    lib ??= await import('../pob-builds/tree-overlay')
    model = await loadModel(sel.w.dataUrl ?? '')
    ids = decodeTree(sel.url).nodes.filter(id => model!.nodes.has(id) && id !== model!.start)
  } catch (err) {
    note((err as Error).message)
    return false
  }
  if (!ids.length) { note('The selected strategy has no atlas passives.'); return false }
  if (sentPoints !== model) {
    await hostRequest('atlas-overlay-points', lib.fitPoints(model.nodes))
    sentPoints = model
  }
  // The start is always taken: the plan's first lines leave from it.
  const withStart = [model.start, ...ids]
  path = lib.buildPath(model.nodes, withStart, model.art)
  probes = lib.probesOf(path, model.nodes)
  offLines = lib.offBuildLines(model.nodes, withStart, model.art)
  offProbes = lib.lineProbes(offLines, model.nodes)
  offSent = false
  keep = new Set(withStart)
  title.value = sel.s.name || 'Untitled'
  colourOf = planColours(ids.map(id => model!.mechanicOf.get(id) ?? ''))
  legend.value = [...colourOf].map(([name, colour]) => ({ name, colour }))
  on.value = true
  const ok = await refit(true)
  if (!ok) {
    on.value = false
    if (!quiet) note('Open the atlas tree first (no tree found on screen).')
  }
  return ok
}

function stop () {
  if (!on.value) return
  on.value = false
  shown.value = false
  put(null)
  left.value = null
  refundLeft.value = 0
  refund = new Set()
  refundLit = []
  view = null
  hostRequest('atlas-overlay-stop', null).catch(() => {})
}

// Off the screen first, so the capture only sees the game. A first read
// hides the whole overlay for a moment: a pin over the tree would hide it.
async function refit (fresh = false): Promise<boolean> {
  if (!path || !model || !lib) return true
  if (busy) { again = true; return true }
  busy = true
  again = false
  try {
    if (fresh) document.body.style.visibility = 'hidden'
    await gone()
    const asked = path
    const extra = offSent ? undefined : offProbes
    const res = await (hostRequest('atlas-overlay-fit', { probes, extra, fresh }) as Promise<FitReply>)
    if (fresh) document.body.style.visibility = ''
    if (!on.value || path !== asked) return true
    if (!res.ok) {
      if (!fresh) stop()
      return false
    }
    view = { ...res.fit, width: res.width, height: res.height }
    taken = lib.takenNodes(path, res.lit)
    taken.add(model.start)
    offSent = true
    let extraLit = res.extraLit ?? []
    if (extraLit.length !== offLines.length) { offSent = false; extraLit = [] }
    // The start's own lines run under its blue art and never read lit. A node
    // next to the start with another lit line is taken all the same (every
    // atlas point joins the start), so a branch off the plan from the start
    // is still found to refund.
    const litAt = new Set<number>()
    path.lines.forEach((l, i) => { if (res.lit[i]) { litAt.add(l.a); litAt.add(l.b) } })
    offLines.forEach((l, i) => { if (extraLit[i]) { litAt.add(l.a); litAt.add(l.b) } })
    const offStart: number[] = []
    for (const id of model.links.get(model.start) ?? []) {
      if (!litAt.has(id)) continue
      if (keep.has(id)) taken.add(id)
      else offStart.push(id)
    }
    // A plan node reached by another lit line is taken all the same.
    offLines.forEach((l, i) => {
      if (!extraLit[i]) return
      if (keep.has(l.a)) taken.add(l.a)
      if (keep.has(l.b)) taken.add(l.b)
    })
    left.value = path.nodes.filter(n => !taken.has(n.id)).length
    refund = offLines.length ? lib.refundNodes(offLines, extraLit, new Set([...taken, ...offStart]), keep) : new Set()
    for (const id of offStart) refund.add(id)
    refundLit = offLines.filter((l, i) => extraLit[i] && (refund.has(l.a) || refund.has(l.b)))
    refundLeft.value = refund.size
    shown.value = true
    draw()
    return true
  } catch (err) {
    note((err as Error).message)
    stop()
    return false
  } finally {
    if (fresh) document.body.style.visibility = ''
    busy = false
    if (again && on.value) refit().catch(() => {})
  }
}

function draw () {
  if (!view || !path || !model || !lib) return
  const nodes = model.nodes
  const colour = (id: number) => colourOf.get(model!.mechanicOf.get(id) ?? '') ?? NO_MECHANIC
  // A line takes the mechanic of the node it leads into, else the other end's.
  const byColour = new Map<string, BuildLine[]>()
  for (const l of path.lines) {
    if (taken.has(l.a) && taken.has(l.b)) continue
    const c = model.mechanicOf.has(l.b) ? colour(l.b) : colour(l.a)
    const list = byColour.get(c)
    if (list) list.push(l)
    else byColour.set(c, [l])
  }
  // Notables and keystones a little bolder.
  const rings = new Map<string, { colour: string, bold: boolean, nodes: TreeNode[] }>()
  for (const n of path.nodes) {
    if (taken.has(n.id)) continue
    const c = colour(n.id)
    const bold = n.kind === 'notable' || n.kind === 'key'
    const same = rings.get(c + bold)
    if (same) same.nodes.push(n)
    else rings.set(c + bold, { colour: c, bold, nodes: [n] })
  }
  put({
    view,
    strokes: [
      ...[...byColour].map(([c, lines]) => ({ colour: c, lines: lib!.lineMarks(lines, nodes) })),
      ...[...rings.values()].map(r => ({ colour: r.colour, bold: r.bold, rings: lib!.ringMarks(r.nodes) })),
      ...lib.refundMarks(refundLit, refund, nodes)
    ],
    note: {
      top: 250 / 1440,
      line: [
        { text: left.value ? `${left.value} to take` : 'Strategy done' },
        ...(refundLeft.value ? [{ text: ` · ${refundLeft.value} to refund`, colour: 'rgb(235, 64, 52)' }] : []),
        { text: ` · ${title.value}` }
      ],
      under: legend.value.map(m => ({ text: m.name, colour: m.colour })),
      underBold: true
    }
  })
}

// In the native app the drawing goes to it: the page is hidden while you play,
// so it has no canvas on screen and gets no frames.
const native = drawnNatively('tree-marks')
function put (marks: TreeMarks | null) {
  if (native) Host.sendEvent({ name: 'OVERLAY->MAIN::woke-dock', payload: { kind: 'tree-marks', of: 'atlas', marks } })
  else if (marks && canvas.value) lib!.paintMarks(canvas.value, marks)
}
// Off the screen before the game is read. The native app sees to that itself.
async function gone () {
  shown.value = false
  if (native) { put(null); return }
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

const unregister = registerAtlasDrawer({
  isOn: () => on.value,
  // Atlas strategies off: the tree key leaves the atlas tree alone.
  ready: () => isWidgetTypeOn(AppConfig(), ATLAS_TYPE) && selected() != null,
  prepare: () => {
    const sel = selected()
    if (!sel) return
    // What goes wrong is said by the start itself.
    Promise.all([import('../pob-builds/tree-overlay'), loadModel(sel.w.dataUrl ?? '')]).catch(() => {})
  },
  start,
  stop
})

// The native app has the tree key, and draws the build itself: it hands the key
// on when the passive tree isn't open, with what to say if this one isn't either.
async function handedOn (why: string) {
  if (on.value) { stop(); return }
  if (!isWidgetTypeOn(AppConfig(), ATLAS_TYPE) || !selected()) { note(why); return }
  await start()
}
const events = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic === 'tree-key') { handedOn(data as string).catch(() => {}); return }
  if (topic !== 'atlas-overlay' || !on.value) return
  const e = data as { kind: 'move', dx: number, dy: number } | { kind: 'settle' } | { kind: 'hide' }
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
const wm = inject<WidgetManager>('wm')!
watch(() => wm.active.value, (a) => { if (a) stop() })
watch(panelsHidden, (h) => { if (h) stop() })
// Another strategy picked, or the drawn one edited: draw that instead.
watch(() => { const s = selected(); return s ? `${s.s.id} ${s.url}` : '' }, () => {
  if (!on.value) return
  stop()
  start(true).catch(() => {})
})

let onResize: (() => void) | undefined
onMounted(() => {
  onResize = () => { if (shown.value && !native) draw() }
  window.addEventListener('resize', onResize)
})
onUnmounted(() => {
  unregister()
  events.abort()
  if (onResize) window.removeEventListener('resize', onResize)
  stop()
})
</script>

<style module>
.layer { position: fixed; inset: 0; width: 100vw; height: 100vh; pointer-events: none; z-index: 40; }
.refund { color: rgb(235, 64, 52); }
.legend { display: flex; flex-wrap: wrap; justify-content: center; gap: 0 8px; max-width: 60vw; font-weight: 600; }
.count {
  position: fixed;
  left: 50%;
  /* Below the Atlas Skills header's Apply and Cancel buttons. */
  top: calc(100vh * 250 / 1440);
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
