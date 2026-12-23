<script setup lang="ts">
// Adds an icon to the dock. Renders nothing where it's placed: the dock draws
// the icon, and the `card` slot when the mouse rests on it. The slot keeps
// using this widget's state, so a widget can stay hidden while its icon shows.
//
//   <DockItem id="stacked-decks" icon="fas fa-layer-group" title="Stacked decks" :show="inMap" :badge="count">
//     <template #card>…</template>
//   </DockItem>
import { computed, inject, onUnmounted, useSlots, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { dockConfig, isDismissed, messageMs, peeksOn, registerDockEntry, unregisterDockEntry, wakeIcon } from './dock'
import { MAIN_KEY, dropMessage, liveMessages, putMessage, staysClosed } from './shelf'
import type { DockHeadAction, DockLed, DockMenuAction, DockTone } from './dock'

const props = withDefaults(defineProps<{
  id: string
  // Left out: the module's own icon (modules.ts), the same as everywhere else.
  icon?: string
  art?: string | null
  title: string
  show: boolean
  badge?: string | number | null
  tone?: DockTone
  led?: DockLed | null
  into?: string
  wmId?: number
  gameClick?: () => void
  cardWidth?: string
  progress?: number | null
  glow?: boolean
  pinnable?: boolean
  readouts?: Array<{ id: string, text: string, tone: 'up' | 'down' | 'dim' | null, minCh?: number }>
  steady?: { text: string, sub?: string | null, menu?: DockMenuAction[] } | null
  stack?: { text: string, tone: 'up' | 'down' | null } | null
  menu?: DockMenuAction[]
  wheel?: (dir: 1 | -1) => void
  wake?: number
  headAction?: DockHeadAction | null
}>(), {
  icon: undefined,
  art: undefined,
  badge: null,
  tone: 'accent',
  led: null,
  into: undefined,
  wmId: undefined,
  gameClick: undefined,
  cardWidth: undefined,
  progress: null,
  glow: false,
  pinnable: false,
  readouts: undefined,
  steady: null,
  stack: null,
  menu: undefined,
  wheel: undefined,
  wake: undefined,
  headAction: null
})

const emit = defineEmits<{
  (e: 'open-change', open: boolean): void
  // The icon was clicked with the overlay open.
  (e: 'activate'): void
}>()

const wm = inject<WidgetManager>('wm', null as unknown as WidgetManager)

const entry = registerDockEntry(props, useSlots(),
  (open) => emit('open-change', open),
  () => {
    emit('activate')
    if (props.wmId == null || !wm) return
    wm.show(props.wmId)
  })
onUnmounted(() => { unregisterDockEntry(entry) })

// New since the dock started: reading the log at start-up counts offers again
// that you'd already dismissed the icon over.
const WAKE_AFTER_MS = 20_000
const mountedAt = Date.now()
watch(() => props.wake, (n, old) => {
  if (n != null && old != null && n > old && Date.now() - mountedAt > WAKE_AFTER_MS) wakeIcon(props.id)
})

// Put a line up in the message shelf (when messages are on for this module).
// Left out, `ms` is the shelf's message time (30 s unless set); Infinity
// stays until unpeek. A `key` gives the icon more than one line (one per offer).
function peek (text: string, ms?: number, key = MAIN_KEY) {
  if (!peeksOn(props.id) || !props.show) return
  if (staysClosed(entry.closed, key, text)) return
  const time = ms ?? messageMs()
  entry.messages = putMessage(liveMessages(entry.messages, Date.now()), key, text, Date.now(), time)
  if (Number.isFinite(time)) {
    setTimeout(() => {
      const left = liveMessages(entry.messages, Date.now())
      if (left.length !== entry.messages.length) entry.messages = left
    }, time + 50)
  }
}

// Take one line down, or all of them.
function unpeek (key?: string) {
  if (entry.messages.length) entry.messages = dropMessage(entry.messages, key)
}
// The icon left the row: its lines go with it.
watch(() => props.show, (show) => { if (!show) unpeek() })

// Keep the card open until asked again. It never outlives the icon, and a
// click's pin ends with the overlay.
function togglePin () {
  // No icon to hold a card open on: don't arm it for later.
  if (!props.show || dockConfig().hidden.includes(props.id) || isDismissed(props.id)) return
  entry.pinned = entry.pinned ? null : 'key'
}
watch(() => props.show && !isDismissed(props.id), (show) => { if (!show) entry.pinned = null })
watch(() => wm?.active.value, (active) => { if (!active && entry.pinned === 'click') entry.pinned = null })

const clickPinned = computed(() => entry.pinned === 'click')
const pinned = computed(() => entry.pinned != null)

// The keys of its lines up now (closed with their x, or run out, they go).
const messageKeys = computed(() => entry.messages.map(m => m.key))

defineExpose({ peek, unpeek, togglePin, clickPinned, pinned, messageKeys })
</script>

<template>
  <!-- Nothing here: the dock draws this icon. -->
</template>
