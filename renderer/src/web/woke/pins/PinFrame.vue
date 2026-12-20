<template>
  <div :class="[$style.spot, { [$style.under]: wm?.active.value }]" :style="{ left: `min(${spot.x}%, calc(100% - ${size.w}px))`, top: `min(${spot.y}%, calc(100% - ${size.h}px))` }">
    <div ref="el" :class="[$style.pin, { [$style.dragging]: dragging }]" data-w-panel :data-pin="pin.id"
      :style="{ opacity: solid ? 1 : pin.opacity / 100, zoom: pinScale * uiSize / 10000 }">
      <!-- While you play the head is the icon and title only; with the mouse on
           the pin its controls fade in, in space the head always keeps for them,
           and the half-moon's slider takes the title's place (polish round 2,
           pick A): nothing in or under the pin moves. -->
      <div ref="head" :class="[$style.head, { [$style.showCtrls]: showControls, [$style.sliding]: sliderOpen }]"
        title="Drag to move. It keeps one spot in towns and hideouts and another everywhere else."
        @pointerdown="startDrag">
        <i :class="pin.icon" class="w-accent" />
        <div :class="$style.mid">
          <span class="w-head-font w-accent w-trunc" :class="$style.title" :aria-hidden="sliderOpen">{{ pin.title }}</span>
          <!-- The pin's hidden handling, in one place (hidden-features audit F8). -->
          <WInfo :class="[$style.help, $style.ctrl]" data-pin-help :keys="PIN_KEYS" @pointerdown.stop />
          <div v-if="sliderOpen" :class="$style.slider" data-pin-slider title="" @pointerdown.stop
            @mouseenter="overFade = true" @mouseleave="overFade = false" @keydown.esc.prevent="sliderOpen = false">
            <input type="range" :min="MIN_PIN_OPACITY" :max="MAX_PIN_OPACITY" step="5" :value="pin.opacity" data-pin-fade-range
              aria-label="How solid this pin is" @input="set(Number(($event.target as HTMLInputElement).value))">
            <span class="w-num">{{ pin.opacity }}%</span>
          </div>
        </div>
        <button type="button" :class="[$style.btn, $style.ctrl, { [$style.btnOn]: sliderOpen }]" class="w-focusable" data-pin-fade
          :title="`See-through: ${pin.opacity}%. Click for a slider, or scroll`" :aria-label="`See-through ${pin.opacity}%`"
          :aria-expanded="sliderOpen" @pointerdown.stop @click="sliderOpen = !sliderOpen"
          @mouseenter="overFade = true" @mouseleave="overFade = false"
          @wheel.prevent="fade" @keydown.up.prevent="nudge(5)" @keydown.down.prevent="nudge(-5)">
          <i class="fas fa-adjust" />
        </button>
        <button type="button" :class="[$style.btn, $style.ctrl]" class="w-focusable" data-pin-close title="Unpin" aria-label="Unpin"
          @pointerdown.stop @click="removePin(pin.id)"><i class="fas fa-thumbtack-slash" /></button>
      </div>
      <div :class="[$style.body, { [$style.through]: clickThrough && !wm?.active.value }]" class="w-scroll"><slot /></div>
    </div>
  </div>
</template>

<script setup lang="ts">
// One pinned thing: drag it by its head, scroll over the half-moon to make it
// more or less see-through, click the pin to let it go. Solid while the mouse
// is on it, so its details stay readable.
import { computed, inject, onMounted, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { hoverZonesMoved, useHoverZone } from '../shared/hover'
import { uiSize } from '../ui/ui-size'
import { MAX_PIN_OPACITY, MIN_PIN_OPACITY, movePin, pinScale, place, removePin, setPinOpacity, spotOf } from './pins'
import type { Pin } from './pins'
import WInfo from '../ui/WInfo.vue'
import type { HelpKey } from '../ui/help-tip'
import { followPointer } from '../ui/pointer-drag'

const PIN_KEYS: HelpKey[] = [
  { keys: 'Drag', label: 'The title: move it. Towns and hideouts keep one spot, maps another' },
  { keys: 'Wheel', label: 'Over the half-moon: more or less see-through' },
  { keys: 'Click', label: 'The crossed-out pin: unpin it' }
]

// `clickThrough`: only the head takes the mouse, so clicks on the body reach
// the game under it (a pinned atlas tree over the game's own atlas).
const props = defineProps<{ pin: Pin, index: number, clickThrough?: boolean }>()

// With the overlay open, the windows you're using go over the pins.
const wm = inject<WidgetManager | null>('wm', null)

const el = shallowRef<HTMLElement | null>(null)
const head = shallowRef<HTMLElement | null>(null)
// Takes the mouse while it's over the pin, even with the game in focus, so
// the head drags and the body scrolls instead of walking your character there.
// Only after the mouse rests on it, so sweeping past a see-through pin still
// walks your character there.
const rested = shallowRef(false)
const dragging = shallowRef(false)
const sliderOpen = shallowRef(false)
// A click-through pin takes the mouse only on its head, but on all of it
// while you drag it or use its slider, so neither drops halfway.
const hovered = useHoverZone(computed(() => props.clickThrough && !dragging.value && !sliderOpen.value ? head.value : el.value),
  { enabled: () => true, activate: () => rested.value || dragging.value })
const REST_MS = 250
let restTimer: ReturnType<typeof setTimeout> | null = null
watch(hovered, (on) => {
  if (restTimer) { clearTimeout(restTimer); restTimer = null }
  if (!on) { rested.value = false; return }
  restTimer = setTimeout(() => { rested.value = true }, REST_MS)
})
// Solid under the mouse, except while you're setting how see-through it is:
// then it shows the level you're picking.
const overFade = shallowRef(false)
const justSet = shallowRef(false)
let setTimer: ReturnType<typeof setTimeout> | null = null
const previewing = computed(() => sliderOpen.value || overFade.value || justSet.value)
const solid = computed(() => (hovered.value || dragging.value) && !previewing.value)
const showControls = computed(() => hovered.value || dragging.value || sliderOpen.value)
watch(hovered, (on) => { if (!on) { sliderOpen.value = false; overFade.value = false } })

const spot = computed(() => live.value ?? spotOf(props.pin, place.value, props.index))

function set (v: number) {
  setPinOpacity(props.pin.id, v)
  justSet.value = true
  if (setTimer) clearTimeout(setTimer)
  setTimer = setTimeout(() => { justSet.value = false }, 1500)
}
function nudge (by: number) {
  set(props.pin.opacity + by)
}
function fade (e: WheelEvent) {
  nudge(e.deltaY > 0 ? -5 : 5)
}

// While dragging, the spot lives here; it's saved once, on letting go.
const live = shallowRef<{ x: number, y: number } | null>(null)
let grab: { dx: number, dy: number } | null = null
let stopDrag: (() => void) | null = null
function startDrag (e: PointerEvent) {
  if (e.button !== 0) return
  // A press while an old drag never heard its end: finish that one first.
  stopDrag?.()
  const r = (e.currentTarget as HTMLElement).getBoundingClientRect()
  grab = { dx: e.clientX - r.left, dy: e.clientY - r.top }
  dragging.value = true
  // Ends on letting go, or when the game takes the mouse back (pointer-drag.ts).
  stopDrag = followPointer(onMove, endDrag)
  e.preventDefault()
}
function onMove (e: PointerEvent) {
  if (!grab) return
  live.value = {
    x: Math.min(98, Math.max(0, (e.clientX - grab.dx) / window.innerWidth * 100)),
    y: Math.min(98, Math.max(0, (e.clientY - grab.dy) / window.innerHeight * 100))
  }
  // The mouse zone moves along, or main gives the game back the mouse
  // as soon as the cursor leaves where the pin started.
  if (!zoneFrame) zoneFrame = requestAnimationFrame(() => { zoneFrame = 0; hoverZonesMoved() })
}
let zoneFrame = 0
function endDrag () {
  stopDrag = null
  if (live.value) movePin(props.pin.id, { x: Math.round(live.value.x * 10) / 10, y: Math.round(live.value.y * 10) / 10 })
  live.value = null
  grab = null
  dragging.value = false
  hoverZonesMoved()
}
// Kept whole on screen: a spot near the edge, or a smaller window, pulls it in.
const size = shallowRef({ w: 0, h: 0 })
let observer: ResizeObserver | null = null
onMounted(() => {
  observer = new ResizeObserver(() => {
    const r = el.value?.getBoundingClientRect()
    if (r) size.value = { w: Math.ceil(r.width), h: Math.min(Math.ceil(r.height), 40) }
  })
  if (el.value) observer.observe(el.value)
})
onUnmounted(() => {
  if (restTimer) clearTimeout(restTimer)
  if (setTimer) clearTimeout(setTimer)
  if (zoneFrame) cancelAnimationFrame(zoneFrame)
  if (stopDrag) stopDrag()
  else endDrag()
  observer?.disconnect()
})
</script>

<style module>
.spot { position: absolute; z-index: 880; }
.under { z-index: 0; }
.pin {
  display: flex;
  flex-direction: column;
  max-height: 70vh;
  min-width: 12rem;
  max-width: 40rem;
  background: var(--w-panel);
  border: 1px solid var(--w-line-strong, var(--w-line));
  border-radius: var(--w-radius);
  box-shadow: var(--w-shadow);
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  transition: opacity .12s;
}
.dragging { transition: none; }
.head {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 4px 4px var(--w-pad);
  border-bottom: 1px solid var(--w-line);
  cursor: grab;
  user-select: none;
}
.dragging .head { cursor: grabbing; }
/* The title's cell: the slider lies over it while open, so the head keeps its
   width and height. */
.mid { position: relative; display: flex; align-items: center; gap: 6px; flex: 1; min-width: 0; }
.title { flex: 1; min-width: 0; }
.help { flex: none; }
.sliding .title, .sliding .help { visibility: hidden; }
.slider {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: var(--w-fs-xs);
  cursor: default;
}
.slider input { flex: 1; min-width: 4rem; height: 12px; margin: 0; accent-color: var(--w-accent); }
/* Hidden while you play, faded in with the mouse on the pin (or a key on a
   control). Opacity only: the space stays, so nothing moves. */
.ctrl { opacity: 0; pointer-events: none; transition: opacity .12s; }
.showCtrls .ctrl, .head:focus-within .ctrl { opacity: 1; pointer-events: auto; }
.sliding .help { pointer-events: none; }
.btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 6px;
  border-radius: var(--w-radius-sm);
  color: var(--w-dim);
  font-size: var(--w-fs-xs);
  cursor: pointer;
}
.through { pointer-events: none; }
.btn:hover { color: var(--w-fg); background: var(--w-hover, rgba(255, 255, 255, .06)); }
.btnOn { color: var(--w-fg); background: var(--w-accent-soft); }
.body { min-height: 0; overflow: auto; }
@media (prefers-reduced-motion: reduce) { .pin, .ctrl { transition: none; } }
</style>
