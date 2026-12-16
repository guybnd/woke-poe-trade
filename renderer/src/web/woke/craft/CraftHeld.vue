<template>
  <Teleport to="body">
    <div ref="el" :class="$style.cursor" data-craft-held>
      <WIcon :item="name" size="lg" fallback="fas fa-coins" title="" />
    </div>
  </Teleport>
</template>

<script lang="ts">
// The last mouse position, in CSS px at the UI scale: where a slam lands.
export const lastMouse = { x: 0, y: 0 }
const scale = () => parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
let uiScale = 1
export function trackMouse (e: MouseEvent) {
  lastMouse.x = e.clientX / uiScale
  lastMouse.y = e.clientY / uiScale
}
</script>

<script setup lang="ts">
// The currency on the mouse in Craft. It moves itself straight in the DOM, so
// following the mouse never re-renders the Craft window.
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { WIcon } from '../ui'
import { hideTip } from '../ui/tooltip/tooltip'

defineProps<{ name: string }>()
const el = ref<HTMLElement | null>(null)

// Moved in the event itself, not a frame later: it keeps up with the pointer.
function move (e: MouseEvent) {
  trackMouse(e)
  if (el.value) el.value.style.transform = `translate3d(${lastMouse.x}px, ${lastMouse.y}px, 0)`
}
onMounted(() => {
  // While it's held, rows don't pop tooltips at the mouse (the rail's currencies still do).
  document.body.setAttribute('data-tips-quiet', '')
  hideTip()
  uiScale = scale()
  if (el.value) el.value.style.transform = `translate3d(${lastMouse.x}px, ${lastMouse.y}px, 0)`
  window.addEventListener('mousemove', move, { passive: true })
})
onBeforeUnmount(() => {
  document.body.removeAttribute('data-tips-quiet')
  window.removeEventListener('mousemove', move)
})
</script>

<style module>
.cursor { position: fixed; left: -18px; top: -18px; z-index: 1002; pointer-events: none; zoom: var(--w-ui-scale, 1); will-change: transform; contain: strict; width: 44px; height: 44px; }
/* No filter: a shadow re-rendered on every move is what made it lag. */
.cursor img { width: 44px; height: 44px; object-fit: contain; }
</style>
