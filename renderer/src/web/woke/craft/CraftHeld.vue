<template>
  <Teleport to="body">
    <div ref="el" :class="[$style.cursor, native && $style.ghost]" data-craft-held>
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
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { WIcon } from '../ui'
import { hideTip } from '../ui/tooltip/tooltip'
import { gameIcon } from '../ui/game-icons'

const props = defineProps<{ name: string }>()
const el = ref<HTMLElement | null>(null)

// The icon as the real mouse cursor: the system draws it, so it never trails
// the pointer. Until its picture has loaded (or if it can't be used) the DOM
// copy below follows the mouse instead.
const native = ref(false)
let sheet: HTMLStyleElement | null = null
let alive = true
// The CDN's currency pictures are 64 px: the hotspot is their middle.
const SIZE = 64
function useCursor (url: string) {
  if (!alive) return
  sheet = document.createElement('style')
  sheet.textContent = `* { cursor: url("${url}") ${SIZE / 2} ${SIZE / 2}, grabbing !important; }`
  document.head.appendChild(sheet)
  native.value = true
}
let wanted = ''
function loadCursor (src: string) {
  wanted = src
  // The CDN sends no CORS header, so the picture can't be redrawn on a canvas
  // (a cross-origin request only logs an error): it is used as it is (64 px,
  // under the 128 px a cursor may be).
  const img = new Image()
  // Only the currency still held: another picked meanwhile loads its own.
  img.onload = () => { if (wanted === src && img.naturalWidth <= 128 && img.naturalHeight <= 128) useCursor(src) }
  img.src = src
}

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
  const src = gameIcon(props.name)
  if (src) loadCursor(src)
})
// Another currency picked while one is held: the cursor becomes that one.
watch(() => props.name, (name) => {
  sheet?.remove()
  sheet = null
  native.value = false
  wanted = ''
  const src = gameIcon(name)
  if (src) loadCursor(src)
})
onBeforeUnmount(() => {
  alive = false
  sheet?.remove()
  document.body.removeAttribute('data-tips-quiet')
  window.removeEventListener('mousemove', move)
})
</script>

<style module>
.cursor { position: fixed; left: -18px; top: -18px; z-index: 1002; pointer-events: none; zoom: var(--w-ui-scale, 1); will-change: transform; contain: strict; width: 44px; height: 44px; }
/* No filter: a shadow re-rendered on every move is what made it lag. */
.ghost { opacity: 0; }
.cursor img { width: 44px; height: 44px; object-fit: contain; }
</style>
