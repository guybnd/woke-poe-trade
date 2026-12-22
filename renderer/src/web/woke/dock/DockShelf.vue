<template>
  <!-- The message shelf (Guy's pick A, 21 Dec 2026): every icon's messages in
       one strip beside the row, so the icons never move. Only its buttons take
       the mouse (ShelfHit). -->
  <div v-if="steady.length || view.lines.length" ref="shelfEl" :style="shift ? { transform: `translateX(${shift}px)` } : undefined" data-woke-frame data-dock-shelf :data-side="side" :class="[$style.shelf, $style[side], alignEnd && $style.end]">
    <div v-for="s in steady" :key="'s' + s.entry.key" :class="[$style.line, $style.steady]" data-shelf-steady :data-shelf-from="s.entry.props.id">
      <ShelfHit><button type="button" :class="$style.ico" :title="`Open ${s.entry.props.title}`" @click="openCard(s.entry)"><img v-if="art(s.entry)" :src="art(s.entry)!" alt="" draggable="false"><i v-else :class="dockIcon(s.entry.props)" /></button></ShelfHit>
      <span :class="$style.text">
        <span :class="$style.main">{{ s.steady.text }}</span>
        <span v-if="s.steady.sub" :class="$style.sub">{{ s.steady.sub }}</span>
      </span>
      <ShelfHit v-if="asking === s.entry.key">
        <span :class="$style.ask">Hide</span>
        <button v-for="a in s.steady.menu" :key="a.label" type="button" class="w-btn" :class="$style.askBtn" data-shelf-hide @click="a.action(); asking = null">{{ a.label }}</button>
        <button type="button" class="w-icon-btn" title="Keep it" aria-label="Keep it" @click="asking = null"><i class="fas fa-times text-xs" /></button>
      </ShelfHit>
      <ShelfHit v-else-if="s.steady.menu?.length">
        <button type="button" class="w-icon-btn" :class="$style.close" title="Hide this line" aria-label="Hide this line" data-shelf-close @click="asking = s.entry.key"><i class="fas fa-times text-xs" /></button>
      </ShelfHit>
    </div>
    <div v-for="l in view.lines" :key="l.owner.key + ':' + l.msg.key" :class="$style.line" data-shelf-line :data-shelf-from="l.owner.props.id">
      <ShelfHit><button type="button" :class="$style.ico" :title="`Open ${l.owner.props.title}`" @click="openCard(l.owner)"><img v-if="art(l.owner)" :src="art(l.owner)!" alt="" draggable="false"><i v-else :class="dockIcon(l.owner.props)" /></button></ShelfHit>
      <span :class="$style.text"><span :class="$style.main">{{ l.msg.text }}</span></span>
      <span v-if="left(l.msg)" class="w-num" :class="$style.secs" title="Goes in" data-shelf-secs>{{ left(l.msg) }}</span>
      <ShelfHit><button type="button" class="w-icon-btn" :class="$style.close" title="Close" aria-label="Close this message" data-shelf-close @click="close(l.owner, l.msg)"><i class="fas fa-times text-xs" /></button></ShelfHit>
      <i v-if="Number.isFinite(l.msg.until)" v-drain="l.msg" :class="$style.bar" />
    </div>
    <ShelfHit v-if="view.more"><button type="button" :class="$style.more" data-shelf-more @click="open = true">+{{ view.more }} more</button></ShelfHit>
    <ShelfHit v-else-if="open && view.lines.length > SHELF_SHOWN"><button type="button" :class="$style.more" @click="open = false">Show fewer</button></ShelfHit>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import type { Directive } from 'vue'
import type { DockEntry } from './dock'
import { dockArt, dockConfig, dockIcon } from './dock'
import { SHELF_SHOWN, countdownText, liveMessages, shelfAlignEnd, shelfLines, shelfSide } from './shelf'
import type { DockMessage } from './shelf'
import ShelfHit from './ShelfHit.vue'

const props = defineProps<{ entries: DockEntry[] }>()

const now = shallowRef(Date.now())
const open = shallowRef(false)
const asking = shallowRef<number | null>(null)
const shelfEl = shallowRef<HTMLElement | null>(null)
const shift = shallowRef(0)

const side = computed(() => shelfSide(dockConfig()))
const alignEnd = computed(() => shelfAlignEnd(dockConfig()))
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

// Kept inside the window: a long line near a screen edge slides the strip back
// in rather than running off it.
const EDGE = 4
function fit () {
  const el = shelfEl.value
  if (!el) { shift.value = 0; return }
  const r = el.getBoundingClientRect()
  const left = r.left - shift.value
  const right = r.right - shift.value
  const room = document.documentElement.clientWidth - EDGE
  let s = 0
  if (right > room) s = room - right
  if (left + s < EDGE) s = EDGE - left
  if (Math.abs(s - shift.value) > 0.5) shift.value = Math.round(s)
}
const sizer = new ResizeObserver(() => fit())
watch(shelfEl, (el, old) => {
  if (old) sizer.unobserve(old)
  if (el) sizer.observe(el)
  fit()
})
watch([side, alignEnd, () => dockConfig().x, () => dockConfig().y, () => view.value.lines.map(l => l.msg.text).join('\n'), () => steady.value.map(x => x.steady.text + (x.steady.sub ?? '')).join('\n'), asking], () => nextTick(fit))
window.addEventListener('resize', fit)
onUnmounted(() => { sizer.disconnect(); window.removeEventListener('resize', fit) })

function art (e: DockEntry): string | null {
  return dockArt(e.props)
}
function left (m: DockMessage): string | null {
  return countdownText(m, now.value)
}
// The countdown bar: drains from the share of its time left to nothing, as
// one animation on its own layer (it used to set a width every tick and ease
// to it, a relayout every frame for the message's 30 s). Started again only
// when the message's end moves (the same message put again).
type DrainEl = HTMLElement & { drainFor?: string, drain?: Animation }
const vDrain: Directive<DrainEl, DockMessage> = {
  mounted: (el, { value }) => { drain(el, value) },
  updated: (el, { value }) => { drain(el, value) }
}
function drain (el: DrainEl, m: DockMessage) {
  const key = `${m.until}:${m.ms}`
  if (el.drainFor === key) return
  el.drainFor = key
  el.drain?.cancel()
  if (typeof el.animate !== 'function') return
  const rest = Math.max(0, m.until - Date.now())
  const from = Math.min(1, rest / m.ms)
  el.drain = el.animate([{ transform: `scaleX(${from})` }, { transform: 'scaleX(0)' }], { duration: rest, easing: 'linear', fill: 'forwards' })
}
function close (owner: DockEntry, m: DockMessage) {
  owner.closed = [...owner.closed.slice(-19), { key: m.key, text: m.text }]
  owner.messages = owner.messages.filter(x => x !== m)
}
// A line's icon opens its tool's card, the same as a hotkey would; a tool shown
// inside another's card opens that one.
function openCard (e: DockEntry) {
  const host = e.props.into ? props.entries.find(h => h.props.id === e.props.into) ?? e : e
  host.pinned = host.pinned ? null : 'key'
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
.end { left: auto; right: 0; }
.line { position: relative; display: flex; align-items: center; gap: 6px; padding: 2px 4px 3px; min-height: 26px; min-width: 0; }
.line + .line, .more { border-top: 1px solid color-mix(in srgb, var(--w-line) 60%, transparent); }
.ico { width: 20px; height: 20px; flex: none; display: grid; place-items: center; color: var(--w-accent); font-size: calc(11px * var(--w-text-scale, 1)); cursor: pointer; }
.ico:hover { outline: 1px solid var(--w-line); }
.ico img { width: 16px; height: 16px; object-fit: contain; }
.text { flex: 1; min-width: 0; display: flex; flex-direction: column; }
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
.bar { position: absolute; left: 0; bottom: 0; width: 100%; height: 2px; transform-origin: left; background: color-mix(in srgb, var(--w-accent) 60%, transparent); }
.more { padding: 2px 8px 3px 4px; text-align: left; color: var(--w-accent); cursor: pointer; }
.more:hover { text-decoration: underline; }
/* Art set: the same smoked plate as the slots. */
:global([data-woke-art]) .shelf { background: rgba(18, 13, 8, 0.82); border: 0; box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.7), inset 0 0 0 1px rgba(168, 136, 79, 0.6); }
</style>
