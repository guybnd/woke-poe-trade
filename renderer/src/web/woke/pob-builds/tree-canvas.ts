// Pan, zoom, fit, resize and hover for a passive tree drawn on canvas. Both
// games' tree panels use it (BuildTree.vue for PoE 1, poe2/BuildTreePoe2.vue
// for PoE 2); each draws its own tree and tooltip.
import { inject, nextTick, onBeforeUnmount, shallowRef, watch } from 'vue'
import type { ShallowRef } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { hideTip } from '../ui/tooltip/tooltip'
import { fitBox, nodeAt } from './passive-tree'
import type { TreeNode, View } from './passive-tree'

export interface TreeCanvasOptions {
  box: ShallowRef<HTMLElement | null>
  // Every canvas layer, sized together. The last takes the mouse.
  layers: () => Array<HTMLCanvasElement | null>
  zoom: { start: number, min: number, max: number }
  // Whether the tree has loaded.
  ready: () => boolean
  // Nodes the mouse can land on.
  hoverNodes: () => Iterable<TreeNode> | null
  // The size each node is drawn at, in tree units (default: drawnRadius).
  hoverRadius?: (n: TreeNode) => number
  // Nodes Fit frames.
  fitNodes: () => TreeNode[]
  // Draws on the next frame.
  draw: () => void
  // The hovered node changed (null: none).
  hovered: (n: TreeNode | null) => void
}

export function useTreeCanvas (o: TreeCanvasOptions) {
  const view = shallowRef<View>({ zoom: o.zoom.start, ox: 0, oy: 0 })
  const hovered = shallowRef<TreeNode | null>(null)
  const panning = shallowRef(false)
  const clamp = (z: number) => Math.max(o.zoom.min, Math.min(o.zoom.max, z))
  const top = () => { const l = o.layers(); return l[l.length - 1] ?? null }

  // Canvas pixels per CSS pixel: the screen's, and the panel's own zoom.
  function pxRatio () {
    const el = o.box.value
    if (!el || !el.clientWidth) return window.devicePixelRatio || 1
    return el.getBoundingClientRect().width / el.clientWidth * (window.devicePixelRatio || 1)
  }

  let frame = 0
  function schedule () {
    if (frame) return
    frame = requestAnimationFrame(() => { frame = 0; o.draw() })
  }

  let fitted = false
  // Frames the given nodes.
  function fit () {
    const c = top()
    if (!c?.width || !o.ready()) return
    const nodes = o.fitNodes()
    fitted = true
    const b = fitBox(nodes) ?? { x: -12000, y: -12000, w: 24000, h: 24000 }
    const z = clamp(Math.min(c.width / b.w, c.height / b.h))
    view.value = { zoom: z, ox: c.width / 2 - (b.x + b.w / 2) * z, oy: c.height / 2 - (b.y + b.h / 2) * z }
    schedule()
  }

  function resize () {
    const el = o.box.value
    const layers = o.layers()
    if (!el || !el.clientWidth || layers.some(c => !c)) return
    const first = layers[0]!
    const px = pxRatio()
    const w = Math.max(1, Math.round(el.clientWidth * px))
    const h = Math.max(1, Math.round(el.clientHeight * px))
    if (first.width === w && first.height === h) return
    // Keeps the same point in the middle.
    const dx = (w - first.width) / 2
    const dy = (h - first.height) / 2
    for (const c of layers) { c!.width = w; c!.height = h }
    if (!fitted) fit()
    else view.value = { ...view.value, ox: view.value.ox + dx, oy: view.value.oy + dy }
    schedule()
  }

  let observer: ResizeObserver | null = null
  watch(o.box, (el) => {
    observer?.disconnect()
    if (!el) return
    observer = new ResizeObserver(resize)
    observer.observe(el)
    nextTick(resize)
  })

  // A mouse event as a point on the canvas.
  function canvasPoint (e: MouseEvent) {
    const c = top()!
    const rect = c.getBoundingClientRect()
    return { x: (e.clientX - rect.left) / rect.width * c.width, y: (e.clientY - rect.top) / rect.height * c.height }
  }

  function setHovered (n: TreeNode | null) {
    if (n === hovered.value) return
    hovered.value = n
    o.hovered(n)
  }

  function hover (e: MouseEvent) {
    const nodes = o.hoverNodes()
    if (!nodes || panFrom) return
    const p = canvasPoint(e)
    setHovered(nodeAt(nodes, p.x, p.y, view.value, 14 * pxRatio(), o.hoverRadius))
  }

  function zoom (e: WheelEvent) {
    const p = canvasPoint(e)
    const v = view.value
    const next = clamp(v.zoom * (e.deltaY > 0 ? 1 / 1.2 : 1.2))
    const k = next / v.zoom
    view.value = { zoom: next, ox: p.x - (p.x - v.ox) * k, oy: p.y - (p.y - v.oy) * k }
    schedule()
    hover(e)
  }

  let panFrom: { x: number, y: number, ox: number, oy: number } | null = null
  function startPan (e: MouseEvent) {
    // Or the drag selects the text beside it.
    e.preventDefault()
    const p = canvasPoint(e)
    panFrom = { x: p.x, y: p.y, ox: view.value.ox, oy: view.value.oy }
    panning.value = true
    setHovered(null)
    // On the window, so letting go outside the tree still ends it.
    window.addEventListener('mousemove', movePan)
    window.addEventListener('mouseup', endPan)
  }
  function movePan (e: MouseEvent) {
    if (!panFrom) return
    // Let go somewhere that never told us.
    if (!e.buttons) { endPan(); return }
    const p = canvasPoint(e)
    view.value = { ...view.value, ox: panFrom.ox + p.x - panFrom.x, oy: panFrom.oy + p.y - panFrom.y }
    schedule()
  }
  function endPan () {
    panFrom = null
    panning.value = false
    window.removeEventListener('mousemove', movePan)
    window.removeEventListener('mouseup', endPan)
  }

  // The overlay can close with no mouse event: leaving the game's focus ends a drag.
  const wm = inject<WidgetManager | undefined>('wm', undefined)
  watch(() => wm?.active.value, (active) => { if (!active) endPan() })

  onBeforeUnmount(() => {
    observer?.disconnect()
    if (frame) cancelAnimationFrame(frame)
    endPan()
    hideTip()
  })

  return { view, hovered, panning, pxRatio, schedule, fit, zoom, startPan, hover, setHovered }
}
