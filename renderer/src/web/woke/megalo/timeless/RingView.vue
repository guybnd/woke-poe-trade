<template>
  <div ref="box" :class="$style.ring" data-qa="timeless-ring" @mousemove="onMove" @mouseleave="onLeave">
    <canvas ref="canvas" :class="$style.canvas" role="img" :aria-label="label" />
    <i v-for="c in circles" :key="c.key" :class="$style.circle" :style="c.style" data-qa="timeless-circle" />
  </div>
</template>

<script setup lang="ts">
// The passives around one socket, drawn as the game does, with the ones a
// seed changes circled in the colour of the stat each gets. Only the circles
// change as the mouse moves over the seeds; the tree is drawn once a socket.
import { computed, onBeforeUnmount, onMounted, shallowRef, watch } from 'vue'
import { NODE_RADIUS, nodeAt, passiveTreeArt } from '../../pob-builds/passive-tree'
import type { TreeNode } from '../../pob-builds/passive-tree'
import { drawTree, loadSheets } from '../../pob-builds/tree-draw'
import type { Sheets } from '../../pob-builds/tree-draw'
import { hideTip, showTip } from '../../ui/tooltip/tooltip'
import { modLineTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'

const props = defineProps<{
  nodes: Map<number, TreeNode>
  socket: number
  taken: ReadonlySet<number>
  // The middle of the picture and how far from it to show, in tree units.
  centre: { x: number, y: number }
  reach: number
  // The jewel's ring, when it has one.
  ring: number | null
  hits: ReadonlyArray<{ node: number, colour: string }>
  label: string
  tipOf: (n: TreeNode) => ModLine | null
}>()

const box = shallowRef<HTMLElement | null>(null)
const canvas = shallowRef<HTMLCanvasElement | null>(null)
const sheets = shallowRef<Sheets>(new Map())
// Room for the outer passives' own size.
const span = computed(() => (props.reach + 110) * 2)

const circles = computed(() => {
  const c = props.centre
  // Two stats on one passive: one circle inside the other.
  const on = new Map<number, number>()
  return props.hits.flatMap(({ node, colour }, i) => {
    const n = props.nodes.get(node)
    if (!n) return []
    const nth = on.get(node) ?? 0
    on.set(node, nth + 1)
    const size = ((NODE_RADIUS[n.kind] ?? 34) * 2 + 60 + nth * 50) / span.value * 100
    return [{
      key: `${node}:${i}`,
      style: { 'left': `${50 + (n.x - c.x) / span.value * 100}%`, 'top': `${50 + (n.y - c.y) / span.value * 100}%`, 'width': `${size}%`, '--c': colour }
    }]
  })
})

const NONE = new Set<number>()
function draw () {
  const el = canvas.value
  const c = props.centre
  const at = props.nodes.get(props.socket)
  const art = passiveTreeArt()
  const ctx = el?.getContext('2d')
  if (!el || !ctx || !at || !art || !box.value) return
  // The panel's own zoom counts as well as the screen's.
  const px = box.value.getBoundingClientRect().width / (box.value.clientWidth || 1) * (window.devicePixelRatio || 1)
  const size = Math.round(box.value.clientWidth * px)
  if (!size) return
  if (el.width !== size) { el.width = size; el.height = size }
  const zoom = size / span.value
  const css = getComputedStyle(el)
  const colour = (name: string) => css.getPropertyValue(name).trim()
  const view = { zoom, ox: size / 2 - c.x * zoom, oy: size / 2 - c.y * zoom }
  drawTree({
    ctx,
    width: size,
    height: size,
    view,
    px,
    nodes: props.nodes,
    art,
    sheets: sheets.value,
    from: props.taken.size ? props.taken as Set<number> : NONE,
    to: props.taken.size ? props.taken as Set<number> : NONE,
    colours: { keep: colour('--w-accent'), add: colour('--w-up'), remove: colour('--w-down'), off: colour('--w-line-strong'), bg: colour('--w-panel-solid-base') }
  })
  ctx.beginPath()
  ctx.arc(at.x * zoom + view.ox, at.y * zoom + view.oy, (props.ring ?? 80) * zoom, 0, 2 * Math.PI)
  ctx.strokeStyle = colour('--w-accent')
  ctx.globalAlpha = 0.7
  ctx.lineWidth = 1.5 * px
  if (props.ring) ctx.setLineDash([6 * px, 5 * px])
  ctx.stroke()
  ctx.setLineDash([])
  ctx.globalAlpha = 1
}

let frame = 0
function schedule () { frame ||= requestAnimationFrame(() => { frame = 0; draw() }) }
watch([() => props.nodes, () => props.socket, () => props.taken, () => props.centre, () => props.reach, () => props.ring, sheets], schedule)
const seen = new ResizeObserver(schedule)
let gone = false
onMounted(() => {
  if (box.value) seen.observe(box.value)
  schedule()
})
watch(() => props.nodes, () => {
  const art = passiveTreeArt()
  if (art) loadSheets(art).then(s => { if (!gone) sheets.value = s }).catch(() => {})
}, { immediate: true })

// ---- hover: the passive under the mouse ----
let over: TreeNode | null = null
function onMove (e: MouseEvent) {
  const c = props.centre
  const r = box.value?.getBoundingClientRect()
  if (!r?.width) return
  const zoom = r.width / span.value
  const n = nodeAt(props.nodes.values(), e.clientX - r.left, e.clientY - r.top, { zoom, ox: r.width / 2 - c.x * zoom, oy: r.height / 2 - c.y * zoom }, 4)
  if (n === over) return
  over = n
  const m = n && props.tipOf(n)
  if (m) showTip(e, modLineTip(m)); else hideTip()
}
function onLeave () { if (over) hideTip(); over = null }
onBeforeUnmount(() => { gone = true; seen.disconnect(); cancelAnimationFrame(frame); onLeave() })
</script>

<style module>
.ring { position: relative; aspect-ratio: 1; overflow: hidden; border: 1px solid var(--w-line); border-radius: 2px; }
.canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
.circle {
  position: absolute; aspect-ratio: 1; border-radius: 50%; transform: translate(-50%, -50%); pointer-events: none;
  border: 2.5px solid var(--c); box-shadow: 0 0 8px var(--c), inset 0 0 4px var(--c);
}
</style>
