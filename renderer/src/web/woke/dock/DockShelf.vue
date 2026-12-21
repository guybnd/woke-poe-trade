<template>
  <!-- The message shelf (Guy's pick A, 21 Dec 2026): every icon's messages in
       one strip beside the row, so the icons never move. -->
  <div v-if="steady.length || view.lines.length" ref="el" data-woke-frame data-dock-shelf :data-side="side" :class="[$style.shelf, $style[side]]">
    <div v-for="s in steady" :key="'s' + s.entry.key" :class="[$style.line, $style.steady]" data-shelf-steady :data-shelf-from="s.entry.props.id">
      <span :class="$style.ico"><img v-if="art(s.entry)" :src="art(s.entry)!" alt="" draggable="false"><i v-else :class="dockIcon(s.entry.props)" /></span>
      <button type="button" :class="$style.text" @click="openCard(s.entry)">
        <span :class="$style.main">{{ s.steady.text }}</span>
        <span v-if="s.steady.sub" :class="$style.sub">{{ s.steady.sub }}</span>
      </button>
      <template v-if="asking === s.entry.key">
        <span :class="$style.ask">Hide</span>
        <button v-for="a in s.steady.menu" :key="a.label" type="button" class="w-btn" :class="$style.askBtn" data-shelf-hide @click="a.action(); asking = null">{{ a.label }}</button>
        <button type="button" class="w-icon-btn" title="Keep it" aria-label="Keep it" @click="asking = null"><i class="fas fa-times text-xs" /></button>
      </template>
      <button v-else-if="s.steady.menu?.length" type="button" class="w-icon-btn" :class="$style.close" title="Hide this line" aria-label="Hide this line" data-shelf-close @click="asking = s.entry.key">
        <i class="fas fa-times text-xs" />
      </button>
    </div>
    <div v-for="l in view.lines" :key="l.owner.key + ':' + l.msg.key" :class="$style.line" data-shelf-line :data-shelf-from="l.owner.props.id">
      <span :class="$style.ico"><img v-if="art(l.owner)" :src="art(l.owner)!" alt="" draggable="false"><i v-else :class="dockIcon(l.owner.props)" /></span>
      <button type="button" :class="$style.text" @click="openCard(l.owner)"><span :class="$style.main">{{ l.msg.text }}</span></button>
      <span v-if="left(l.msg) != null" class="w-num" :class="$style.secs" title="Goes in">{{ left(l.msg) }}s</span>
      <button type="button" class="w-icon-btn" :class="$style.close" title="Close" aria-label="Close this message" data-shelf-close @click="close(l.owner, l.msg)"><i class="fas fa-times text-xs" /></button>
      <i v-if="Number.isFinite(l.msg.until)" :class="$style.bar" :style="barStyle(l.msg)" />
    </div>
    <button v-if="view.more" type="button" :class="$style.more" data-shelf-more @click="open = true">+{{ view.more }} more</button>
    <button v-else-if="open && view.lines.length > SHELF_SHOWN" type="button" :class="$style.more" @click="open = false">Show fewer</button>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted, shallowRef, watch } from 'vue'
import type { DockEntry } from './dock'
import { dockArt, dockConfig, dockIcon } from './dock'
import { SHELF_SHOWN, liveMessages, secondsLeft, shelfLines, shelfSide } from './shelf'
import type { DockMessage } from './shelf'
import { useHoverZone } from '../shared/hover'

const props = defineProps<{ entries: DockEntry[] }>()

const el = shallowRef<HTMLElement | null>(null)
// Takes the mouse once it rests on the shelf, so a click lands here.
useHoverZone(el, { enabled: () => el.value != null, activate: () => true })

const now = shallowRef(Date.now())
const open = shallowRef(false)
const asking = shallowRef<number | null>(null)

const side = computed(() => shelfSide(dockConfig()))
const steady = computed(() => props.entries.filter(e => e.props.steady).map(e => ({ entry: e, steady: e.props.steady! })))
const view = computed(() => shelfLines(props.entries.map(e => ({ owner: e, messages: e.messages })), now.value, open.value))
// Folded again once the lines are gone.
watch(() => view.value.lines.length, (n) => { if (n <= SHELF_SHOWN) open.value = false })

// Ticks for the countdowns while there is one.
let tick: ReturnType<typeof setInterval> | null = null
watch(() => props.entries.some(e => e.messages.length), (any) => {
  if (any && !tick) {
    now.value = Date.now()
    tick = setInterval(() => {
      now.value = Date.now()
      // Lines that ran out leave their icon's list too.
      for (const e of props.entries) {
        if (e.messages.length && liveMessages(e.messages, now.value).length !== e.messages.length) e.messages = liveMessages(e.messages, now.value)
      }
    }, 500)
  } else if (!any && tick) { clearInterval(tick); tick = null }
}, { immediate: true })
onUnmounted(() => { if (tick) clearInterval(tick) })

function art (e: DockEntry): string | null {
  return dockArt(e.props)
}
function left (m: DockMessage): number | null {
  return secondsLeft(m, now.value)
}
// The countdown bar: the share of its time left, eased between ticks.
function barStyle (m: DockMessage) {
  const rest = Math.max(0, m.until - now.value)
  return { width: `${Math.min(100, rest / m.ms * 100)}%` }
}
function close (owner: DockEntry, m: DockMessage) {
  owner.closed = [...owner.closed.slice(-19), { key: m.key, text: m.text }]
  owner.messages = owner.messages.filter(x => x !== m)
}
// A line opens its icon's card, the same as a hotkey would.
function openCard (e: DockEntry) {
  e.pinned = e.pinned ? null : 'key'
}
</script>

<style module>
.shelf {
  position: absolute;
  z-index: 5;
  width: max-content;
  min-width: 16rem;
  max-width: 32rem;
  display: grid;
  background: color-mix(in srgb, var(--w-panel) 92%, transparent);
  border: 1px solid var(--w-line);
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-fg);
}
/* Lined up with the first icon, past the grip. */
.below { top: calc(100% + 6px); left: 22px; }
.above { bottom: calc(100% + 6px); left: 22px; }
.right { left: calc(100% + 6px); top: 22px; }
.left { right: calc(100% + 6px); top: 22px; }
.line { position: relative; display: flex; align-items: center; gap: 6px; padding: 2px 4px 3px; min-height: 26px; min-width: 0; }
.line + .line, .more { border-top: 1px solid color-mix(in srgb, var(--w-line) 60%, transparent); }
.ico { width: 20px; height: 20px; flex: none; display: grid; place-items: center; color: var(--w-accent); font-size: 11px; }
.ico img { width: 16px; height: 16px; object-fit: contain; }
.text { flex: 1; min-width: 0; display: flex; flex-direction: column; text-align: left; cursor: pointer; }
.main { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.sub { font-size: calc(11px * var(--w-text-scale, 1)); color: var(--w-dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.steady { background: color-mix(in srgb, var(--w-accent) 7%, transparent); }
.steady .main { color: var(--w-accent); }
.secs { color: var(--w-faint); font-size: calc(11px * var(--w-text-scale, 1)); }
.close { flex: none; opacity: 0.6; }
.close:hover { opacity: 1; }
.ask { color: var(--w-dim); white-space: nowrap; }
.askBtn { padding: 0 6px; white-space: nowrap; }
/* The countdown, draining along the line's foot. */
.bar { position: absolute; left: 0; bottom: 0; height: 2px; background: color-mix(in srgb, var(--w-accent) 60%, transparent); transition: width 0.5s linear; }
.more { padding: 2px 8px 3px 30px; text-align: left; color: var(--w-accent); cursor: pointer; }
.more:hover { text-decoration: underline; }
/* Art set: the same smoked plate as the slots. */
:global([data-woke-art]) .shelf { background: rgba(18, 13, 8, 0.82); border: 0; box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px rgba(168, 136, 79, 0.6); }
</style>
