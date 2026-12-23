<template>
  <component :is="tagName" ref="target" v-bind="$attrs"
    :aria-expanded="trigger === 'click' ? open : undefined"
    @click="onClick" @mouseenter="onEnter" @mouseleave="onLeave" @focusin="onFocus" @focusout="onBlur">
    <slot name="target" />
  </component>
  <Teleport v-if="shown" :to="appendTo" :disabled="inPlace">
    <Transition name="w-popover" appear @after-leave="shown = open">
      <div v-if="open" ref="pop" data-w-popover class="w-popover" :data-side="side">
        <div class="w-popover-box">
          <slot name="content" />
        </div>
        <div ref="point" class="w-popover-arrow" />
      </div>
    </Transition>
  </Teleport>
</template>

<script lang="ts">
import { defineComponent, nextTick, onBeforeUnmount, ref } from 'vue'
import type { PropType } from 'vue'
import { cut, inset, placePopover, pointerStays } from './popover-place'
import type { Box, Placement, Side } from './popover-place'

// Between the target and the popover, and how near its window's edge it gets.
const GAP = 10
const EDGE = 5
// The arrow's middle stays this far from the popover's corners.
const ARROW_EDGE = 13

const zoomOf = (el: Element) => (el as Element & { currentCSSZoom?: number }).currentCSSZoom || 1

/** What cuts off a popover: the screen, and every box around it that hides
 *  what sticks out. */
function clipOf (pop: HTMLElement): Box {
  let box: Box = { left: 0, top: 0, right: window.innerWidth, bottom: window.innerHeight }
  for (let el = pop.offsetParent; el && el !== document.body && el !== document.documentElement; el = el.parentElement) {
    if (/auto|scroll|hidden|clip/.test(getComputedStyle(el).overflow)) box = cut(box, el.getBoundingClientRect())
  }
  return box
}

export default defineComponent({
  name: 'UiPopover',
  inheritAttrs: false,
  props: {
    // Opens on a click, not on hover.
    trigger: {
      type: String as PropType<'click'>,
      default: undefined
    },
    // A selector for the box it stays inside of.
    boundary: {
      type: String,
      default: undefined
    },
    // A selector for the popup's parent: lets it escape a faded or clipped row.
    appendTo: {
      type: String,
      default: undefined
    },
    placement: {
      type: String as PropType<Placement>,
      default: 'top'
    },
    // How long the pointer rests on the target before it opens, in ms.
    delay: {
      type: Number,
      default: 0
    },
    tagName: {
      type: String,
      default: 'span'
    }
  },
  setup (props) {
    const target = ref<HTMLElement>()
    const pop = ref<HTMLElement>()
    const point = ref<HTMLElement>()
    const open = ref(false)
    // Still on the page while it fades out.
    const shown = ref(false)
    const inPlace = ref(true)
    const side = ref<Side>('top')
    let wait: ReturnType<typeof setTimeout> | undefined
    let stopListening = () => {}

    // Read on screen and set in the popover's own px: those differ inside a
    // CSS zoom (UI size, Panel size). Its spot is measured rather than worked
    // out, so it doesn't matter which of its parents are zoomed.
    function place () {
      const el = pop.value
      if (!el || !target.value) return
      el.style.transform = 'none'
      const from = el.getBoundingClientRect()
      const zoom = zoomOf(el)
      const clip = clipOf(el)
      const around = props.boundary && document.querySelector(props.boundary)?.getBoundingClientRect()
      const screen: Box = { left: 0, top: 0, right: window.innerWidth, bottom: window.innerHeight }
      const at = placePopover({
        target: target.value.getBoundingClientRect(),
        width: from.width,
        height: from.height,
        placement: props.placement,
        gap: GAP * zoom,
        clip: inset(clip, EDGE * zoom),
        bounds: inset(around ? cut(around, screen) : clip, EDGE * zoom)
      })
      side.value = at.side
      // On whole screen pixels, so its text stays sharp.
      const dot = window.devicePixelRatio || 1
      const onDot = (px: number) => Math.round(px * dot) / dot
      el.style.transform = `translate(${(onDot(at.left) - from.left) / zoom}px, ${(onDot(at.top) - from.top) / zoom}px)`
      if (point.value) {
        const along = at.side === 'top' || at.side === 'bottom'
        const length = (along ? from.width : from.height) / zoom
        const middle = Math.max(ARROW_EDGE, Math.min(at.arrow / zoom, length - ARROW_EDGE))
        point.value.style.left = along ? `${middle}px` : ''
        point.value.style.top = along ? '' : `${middle}px`
      }
    }

    const inside = (el: HTMLElement | undefined, e: Event) => !!el && e.composedPath().includes(el)
    function onPress (e: MouseEvent) {
      if (inside(pop.value, e)) return
      // A press on its own button: the click closes it.
      if (props.trigger === 'click' && inside(target.value, e)) return
      hide()
    }
    function onMove (e: MouseEvent) {
      if (!pop.value || !target.value) return
      // The element under the pointer says so first: its box can be smaller
      // than what's in it, and the pointer's spot is a rounded number.
      if (inside(target.value, e) || inside(pop.value, e)) return
      const stays = pointerStays(e.clientX, e.clientY, target.value.getBoundingClientRect(),
        pop.value.getBoundingClientRect(), side.value, GAP * zoomOf(pop.value))
      if (!stays) hide()
    }

    function listen () {
      const sized = new ResizeObserver(place)
      if (pop.value) sized.observe(pop.value)
      document.addEventListener('mousedown', onPress, true)
      window.addEventListener('resize', place)
      window.addEventListener('scroll', place, true)
      if (props.trigger !== 'click') {
        document.addEventListener('mousemove', onMove)
        document.documentElement.addEventListener('mouseleave', hide)
      }
      stopListening = () => {
        stopListening = () => {}
        sized.disconnect()
        document.removeEventListener('mousedown', onPress, true)
        window.removeEventListener('resize', place)
        window.removeEventListener('scroll', place, true)
        document.removeEventListener('mousemove', onMove)
        document.documentElement.removeEventListener('mouseleave', hide)
      }
    }

    async function show () {
      clearTimeout(wait)
      if (open.value) return
      inPlace.value = !props.appendTo || !document.querySelector(props.appendTo)
      shown.value = open.value = true
      await nextTick()
      if (!open.value) return
      // Closed and opened again before this: one set of listeners.
      stopListening()
      listen()
      place()
    }
    function hide () {
      clearTimeout(wait)
      open.value = false
      stopListening()
    }

    onBeforeUnmount(hide)

    return {
      target,
      pop,
      point,
      open,
      shown,
      inPlace,
      side,
      show,
      // woke: a menu inside closes itself after a pick.
      hide,
      onClick () {
        if (props.trigger !== 'click') return
        if (open.value) hide()
        else show()
      },
      onEnter () {
        if (props.trigger === 'click') return
        clearTimeout(wait)
        if (props.delay) wait = setTimeout(show, props.delay)
        else show()
      },
      // Once open, the pointer's moves close it (onMove).
      onLeave () { clearTimeout(wait) },
      // Reached with the keyboard, it opens as on hover.
      onFocus (e: FocusEvent) {
        if (props.trigger !== 'click' && (e.target as Element).matches(':focus-visible')) show()
      },
      onBlur (e: FocusEvent) {
        if (props.trigger !== 'click' && e.relatedTarget && !pop.value?.contains(e.relatedTarget as Node) && !target.value?.contains(e.relatedTarget as Node)) hide()
      }
    }
  }
})
</script>

<style lang="postcss">
.w-popover {
  position: absolute;
  left: 0;
  top: 0;
  z-index: 9999;
  width: max-content;
  max-width: calc(100vw - 10px);
  --w-popover-bg: #fff;
  --w-popover-edge: var(--w-popover-bg);
}

.w-popover-box {
  @apply rounded p-1;
  background: var(--w-popover-bg);
  color: #26323d;
  font-size: calc(14px * var(--w-text-scale, 1));
  line-height: 1.4;
  white-space: normal;
  box-shadow: 0 4px 24px rgba(36, 40, 47, 0.3);
}

/* A square on its corner, half behind the box's edge. */
.w-popover-arrow {
  position: absolute;
  width: 11px;
  height: 11px;
  margin: -5.5px;
  rotate: 45deg;
  z-index: -1;
  background: var(--w-popover-edge);
}
.w-popover[data-side='top'] > .w-popover-arrow { bottom: 0; }
.w-popover[data-side='bottom'] > .w-popover-arrow { top: 0; }
.w-popover[data-side='left'] > .w-popover-arrow { right: 0; }
.w-popover[data-side='right'] > .w-popover-arrow { left: 0; }

.w-popover-enter-active { transition: opacity var(--w-dur-in, 120ms) linear; }
.w-popover-leave-active { transition: opacity var(--w-dur-out, 120ms) linear; pointer-events: none; }
.w-popover-enter-from, .w-popover-leave-to { opacity: 0; }
</style>
