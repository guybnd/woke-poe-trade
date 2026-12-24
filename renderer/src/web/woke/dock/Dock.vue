<template>
  <div v-if="groups.length || (wm.active.value && !blocked)" ref="root" :class="[$style.dock, { [$style.vertical]: cfg.vertical, [$style.under]: wm.active.value && !busy.size }]"
    :style="dockSpot(cfg.x, cfg.y, size, cfg.centred ? middle : null)" data-w-panel data-dock-row>
    <!-- Always takes its space, so the icons don't move when the overlay opens. -->
    <span :class="$style.grip" data-woke-frame :style="{ visibility: wm.active.value ? 'visible' : 'hidden' }" title="Icon row" data-tip-acts="drag:Move|dbl:Stand on its side|right:Dismissed icons"
      @pointerdown="startDrag" @dblclick="flip" @contextmenu="gripMenu"><i class="fas fa-grip-vertical" /></span>
    <DockIcon v-for="g in groups" :key="g.host.key" :host="g.host" :extras="g.extras" :vertical="cfg.vertical" @busy="on => { setBusy(g.host.key, on) }" />
    <DockShelf :entries="shelfEntries" />
  </div>
</template>

<script setup lang="ts">
import { computed, inject, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import DockIcon from './DockIcon.vue'
import DockShelf from './DockShelf.vue'
import { dockSpot } from './place'
import { dismissedIcons, dockConfig, dockGroups, ensureDockConfig, openSettingsPage, restoreIcon, runDismissals, saveDock } from './dock'
import { useZone } from '../shared/zone'
import { hoverZonesMoved } from '../shared/hover'
import { openMenu } from '../ui'
import type { MenuEntry } from '../ui/layer'
import { followPointer } from '../ui/pointer-drag'

const wm = inject<WidgetManager>('wm')!

ensureDockConfig()
useZone()
onUnmounted(runDismissals())

function gripMenu (e: MouseEvent) {
  const items: MenuEntry[] = dismissedIcons().map(b => ({
    label: `${b.name} · ${b.left}`,
    icon: 'fas fa-eye',
    action: () => { restoreIcon(b.id) }
  }))
  if (items.length) items.push({ separator: true })
  items.push({ label: 'Icon row settings', icon: 'fas fa-cog', action: () => { openSettingsPage(wm, 'Icon row') } })
  openMenu(e, items)
}

const cfg = computed(() => dockConfig())

// Its size, so a spot near the edge keeps the whole row on screen.
const root = shallowRef<HTMLElement | null>(null)
const size = shallowRef({ w: 0, h: 0 })
const observer = new ResizeObserver(() => {
  const r = root.value?.getBoundingClientRect()
  if (r) size.value = { w: Math.ceil(r.width), h: Math.ceil(r.height) }
})
watch(root, (el, old) => {
  if (old) observer.unobserve(old)
  if (el) observer.observe(el)
})
onUnmounted(() => { observer.disconnect() })

// Nothing over the settings window or another exclusive window.
const blocked = computed(() => wm.widgets.value.some(w => w.wmZorder === 'exclusive' && w.wmWants === 'show'))
const groups = computed(() => blocked.value ? [] : dockGroups.value)
// Every icon in the row, with those shown inside another's card.
const shelfEntries = computed(() => groups.value.flatMap(g => [g.host, ...g.extras]))

// The width the row is centred for. It waits while an icon is under the mouse or
// has its card open, or the row would slide out from under the mouse as another
// icon comes or goes, and close the card.
const busy = shallowRef<ReadonlySet<unknown>>(new Set())
function setBusy (key: unknown, on: boolean) {
  const next = new Set(busy.value)
  if (on) next.add(key)
  else next.delete(key)
  busy.value = next
}
const middle = shallowRef(0)
watch([size, busy], () => {
  if (!busy.value.size || !middle.value) middle.value = size.value.w
})
watch([groups, size, middle], hoverZonesMoved)

// A double-click that wobbles isn't a drag (it would take the row off centre).
const DRAG_START_PX = 4
let drag: { dx: number, dy: number, x: number, y: number, moved: boolean } | null = null
let stopDrag: (() => void) | null = null
function startDrag (e: PointerEvent) {
  const el = (e.currentTarget as HTMLElement).parentElement
  if (!el) return
  // A press while an old drag never heard its end: finish that one first.
  stopDrag?.()
  const r = el.getBoundingClientRect()
  drag = { dx: e.clientX - r.left, dy: e.clientY - r.top, x: e.clientX, y: e.clientY, moved: false }
  // Ends on letting go, or when the game takes the mouse back (pointer-drag.ts).
  stopDrag = followPointer(onMove, endDrag)
  e.preventDefault()
}
function onMove (e: PointerEvent) {
  if (!drag) return
  if (!drag.moved && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < DRAG_START_PX) return
  drag.moved = true
  const d = ensureDockConfig()
  delete d.centred
  d.x = clamp((e.clientX - drag.dx) / window.innerWidth * 100, 0, 97)
  d.y = clamp((e.clientY - drag.dy) / window.innerHeight * 100, 0, 96)
}
function endDrag () {
  drag = null
  stopDrag = null
  saveDock()
}
function flip () {
  const d = ensureDockConfig()
  d.vertical = !d.vertical
  saveDock()
}
function clamp (v: number, lo: number, hi: number) {
  return Math.round(Math.min(hi, Math.max(lo, v)) * 10) / 10
}
onUnmounted(() => { stopDrag?.() })
</script>

<style module>
.dock {
  position: absolute;
  z-index: 900;
  display: flex;
  align-items: center;
  gap: 6px;
  font-family: var(--w-body);
}
/* With the overlay open, windows cover the row like they cover pins: a tall one's
   bottom buttons reach the row's default spot. Its own cards still open on top. */
.under { z-index: 0; }
.vertical { flex-direction: column; }
/* A two-line pill grows down; the other icons stay on the top line. */
.dock:not(.vertical) { align-items: flex-start; }
.grip {
  width: 16px;
  height: 30px;
  display: grid;
  place-items: center;
  color: var(--w-faint);
  cursor: grab;
  border-radius: var(--w-radius-sm);
}
.grip:hover { color: var(--w-fg); background: var(--w-panel); }
.vertical .grip { width: 30px; height: 16px; }
.vertical .grip i { transform: rotate(90deg); }
</style>
