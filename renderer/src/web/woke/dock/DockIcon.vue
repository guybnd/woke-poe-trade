<template>
  <span ref="rootEl" :class="$style.root" :data-dock="host.props.id">
    <span ref="iconEl" data-woke-frame :class="[$style.icon, { [$style.peek]: peekText, [$style.hot]: cardOpen, [$style.withRead]: readouts.length, [$style.twoLine]: !peekText && twoLine, [$style.glow]: host.props.glow, [$style.withStack]: stack }]"
      :title="wm.active.value ? host.props.title : undefined" :data-tip-acts="wm.active.value ? iconActs : undefined"
      @click="click" @contextmenu.prevent="openIconMenu" @wheel="onWheel">
      <svg v-if="host.props.progress != null" :class="$style.ring" width="36" height="36" viewBox="0 0 36 36" aria-hidden="true">
        <circle cx="18" cy="18" r="16" :class="$style.ringTrack" />
        <circle cx="18" cy="18" r="16" :class="$style.ringFill" pathLength="100" :stroke-dasharray="`${Math.min(1, Math.max(0, host.props.progress)) * 100} 100`" transform="rotate(-90 18 18)" />
      </svg>
      <span :class="$style.glyph">
        <img v-if="dockArt(host.props) && !artFailed" :src="dockArt(host.props)!" alt="" draggable="false" :class="$style.art" @error="artFailed = true">
        <i v-else :class="dockIcon(host.props)" />
      </span>
      <span v-if="peekText" :class="$style.peekText">{{ peekText }}</span>
      <span v-else-if="twoLine" :class="$style.reads">
        <span :class="$style.readRow">
          <span v-for="r in inline" :key="r.id" class="w-num" :class="[$style.read, r.tone && $style['read-' + r.tone]]">{{ r.text }}</span>
        </span>
        <span v-for="r in below" :key="r.id" :class="[$style.read, $style.readBelow, r.tone && $style['read-' + r.tone]]">{{ r.text }}</span>
      </span>
      <template v-else>
        <span v-for="r in readouts" :key="r.id" class="w-num" :class="[$style.read, r.tone && $style['read-' + r.tone]]">{{ r.text }}</span>
      </template>
      <span v-if="stack" class="w-num" :class="[$style.stack, stack.tone && $style['stack-' + stack.tone]]">{{ stack.text }}</span>
      <span v-if="badge != null && badge !== ''" data-layout-ok="the badge sits on the icon's corner" :class="[$style.badge, $style['tone-' + (host.props.tone ?? 'accent')]]">{{ badge }}</span>
      <span v-if="host.props.led" :class="[$style.led, $style['led-' + host.props.led]]" />
      <i v-if="offDock" class="fas fa-thumbtack" :class="$style.pinMark" title="Pinned: the card is on screen" />
    </span>
    <div v-if="menuOpen" ref="menuEl" data-w-popup data-woke-frame :class="[$style.card, placement]">
      <DockMenu :host="host" :extras="extras" @close="menuOpen = false" />
    </div>
    <div v-if="cardOpen" ref="cardEl" data-w-popup :class="[$style.card, placement]"
      :style="{ width: host.props.cardWidth ?? '20rem' }">
      <div :class="$style.cardHead">
        <ToolIcon :art="dockArt(host.props)" :icon="dockIcon(host.props)" class="w-accent" />
        <span class="w-head-font w-accent w-trunc">{{ host.props.title }}</span>
        <span :class="$style.headActs">
          <button v-if="host.props.headAction" type="button" :class="$style.pinBtn" class="w-focusable"
            :title="host.props.headAction.label" :aria-label="host.props.headAction.label"
            v-bind="host.props.headAction.attr ? { [`data-${host.props.headAction.attr}`]: '' } : {}"
            @click="host.props.headAction.action()"><i :class="host.props.headAction.icon" /></button>
          <button type="button" :class="$style.pinBtn" class="w-focusable" data-dock-pin
            title="Pin on screen" aria-label="Pin this card"
            @click="pinCard"><i class="fas fa-thumbtack" /></button>
        </span>
      </div>
      <SlotOut :entry="host" />
      <template v-for="ex in extras" :key="ex.key">
        <div :class="$style.extraHead"><ToolIcon :art="dockArt(ex.props)" :icon="dockIcon(ex.props)" :class="$style.extraIcon" /> {{ ex.props.title }}</div>
        <SlotOut :entry="ex" />
      </template>
      <button v-if="host.props.wmId != null" type="button" :class="$style.open" data-dock-open @click="openFull">
        Open {{ DOCK_NAMES[host.props.id] ?? host.props.title }} <i class="fas fa-external-link-alt" />
      </button>
    </div>
  </span>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, defineComponent, inject, onMounted, onUnmounted, shallowRef, useCssModule, watch } from 'vue'
import type { PropType } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { Host } from '@/web/background/IPC'
import { useHoverZone } from '../shared/hover'
import type { DockEntry } from './dock'
import { DOCK_NAMES, dockArt, dockCardOwner, dockConfig, dockIcon, dockPinId, holdOpen, openOverlay } from './dock'
import { wheelStep } from './wheel'
import { addPin, isPinned } from '../pins/pins'
import { clickWhilePlaying } from './click'
// The card head shows the icon's own art, as the dock does.
import ToolIcon from '../tab-bar/ToolIcon.vue'
// Loaded on the first right-click: kept out of the startup JS (perf budget).
const DockMenu = defineAsyncComponent(() => import('./DockMenu.vue'))

const props = defineProps<{
  host: DockEntry
  extras: DockEntry[]
  vertical: boolean
}>()

const wm = inject<WidgetManager>('wm')!

const rootEl = shallowRef<HTMLElement | null>(null)
const iconEl = shallowRef<HTMLElement | null>(null)
const cardEl = shallowRef<HTMLElement | null>(null)
const menuEl = shallowRef<HTMLElement | null>(null)
// With the overlay open: what the icon's clicks, right-click and wheel do
// (hidden-features audit F7), as mouse glyphs under its name (title-tip.ts).
const iconActs = computed(() => {
  const p = props.host.props
  return [p.wmId != null ? 'click:Open' : null, 'right:Menu', p.wheel ? 'wheel:Step through' : null].filter(Boolean).join('|')
})

const badge = computed(() => props.host.props.badge)
// The badge wins: both sit on the icon.
const stack = computed(() => badge.value != null && badge.value !== '' ? null : props.host.props.stack ?? null)
const readouts = computed(() => props.host.props.readouts ?? [])
const inline = computed(() => readouts.value.filter(r => !r.below))
const below = computed(() => readouts.value.filter(r => r.below))
// A line below needs one above it: on their own, below readouts sit inline.
const twoLine = computed(() => inline.value.length > 0 && below.value.length > 0)

// Game art, with the Font Awesome icon as fallback if it doesn't load.
const artFailed = shallowRef(false)
watch(() => dockArt(props.host.props), () => { artFailed.value = false })

// The peek line, while it lasts.
const now = shallowRef(Date.now())
const peekText = computed(() => {
  const p = props.host.peek
  return p && p.until > now.value ? p.text : null
})
watch(() => props.host.peek, (p) => {
  now.value = Date.now()
  if (p) setTimeout(() => { now.value = Date.now() }, Math.max(0, p.until - Date.now()) + 20)
})

const showCard = shallowRef(false)
// The right-click menu takes the card's place while it's open.
const menuOpen = shallowRef(false)
// Open from hovering, or held open by a pin.
// A card pinned off the dock shows there instead.
const offDock = computed(() => isPinned(dockPinId(props.host.props.id)))
const cardOpen = computed(() => !offDock.value && !menuOpen.value && (showCard.value || props.host.pinned != null))

// Hover works while the game has focus (main process watches the mouse).
// Both take the mouse while it's over them, so a click lands here instead of
// walking the character there.
const overIcon = useHoverZone(iconEl, { enabled: () => true, activate: () => true, onClick: pressedInGame, onRightClick: openIconMenu })
const overCard = useHoverZone(cardEl, { enabled: () => cardOpen.value, activate: () => true })
const overMenu = useHoverZone(menuEl, { enabled: () => menuOpen.value, activate: () => true })
const hovering = computed(() => overIcon.value || overCard.value || overMenu.value)

// Opens once the mouse rests on the icon, so sweeping past it doesn't pop the
// card; closes a moment after leaving so moving onto the card doesn't flicker.
const OPEN_AFTER_MS = 120
const CLOSE_AFTER_MS = 250
let timer: ReturnType<typeof setTimeout> | null = null
watch(hovering, (on) => {
  if (timer) { clearTimeout(timer); timer = null }
  // Its card is up as a pin: nothing to open here.
  if (offDock.value) { showCard.value = false; return }
  if (menuOpen.value) return
  if (on === showCard.value) return
  if (on && dockConfig().hoverOpens === false) return
  timer = setTimeout(() => { showCard.value = on }, on ? OPEN_AFTER_MS : CLOSE_AFTER_MS)
})
function openCard () {
  if (timer) { clearTimeout(timer); timer = null }
  menuOpen.value = false
  showCard.value = true
}

// One at a time: a new card or menu closes the one before.
watch([showCard, menuOpen], ([card, menu]) => {
  if (card || menu) dockCardOwner.value = props.host.key
})
watch(dockCardOwner, (key) => {
  if (key === props.host.key) return
  if (timer) { clearTimeout(timer); timer = null }
  showCard.value = false
  menuOpen.value = false
})

// Goes when the mouse leaves it, like the card: nothing stays on screen.
let menuTimer: ReturnType<typeof setTimeout> | null = null
watch(hovering, (on) => {
  if (menuTimer) { clearTimeout(menuTimer); menuTimer = null }
  if (!on && menuOpen.value) menuTimer = setTimeout(() => { menuOpen.value = false }, CLOSE_AFTER_MS)
})
function openIconMenu () {
  if (timer) { clearTimeout(timer); timer = null }
  if (menuTimer) { clearTimeout(menuTimer); menuTimer = null }
  showCard.value = false
  place()
  menuOpen.value = true
}
// Entries told the card is open; extras can join or leave while it is.
const told = new Set<DockEntry>()
function tellOpen (open: boolean) {
  const now = open ? [props.host, ...props.extras] : []
  for (const e of told) if (!now.includes(e)) { holdOpen(e, false); told.delete(e) }
  for (const e of now) if (!told.has(e)) { holdOpen(e, true); told.add(e) }
}
watch(cardOpen, (open) => {
  if (open) place()
  tellOpen(open)
})
// Back after being unmounted (settings open) with a pinned card: nothing changed to trigger the watch.
onMounted(() => {
  if (!cardOpen.value) return
  place()
  tellOpen(true)
})
watch(() => [props.host, ...props.extras], () => { tellOpen(cardOpen.value) })
onUnmounted(() => {
  if (timer) clearTimeout(timer)
  if (menuTimer) clearTimeout(menuTimer)
  tellOpen(false)
})

// Card opens below (or beside, for a vertical dock), flipped when there's
// no room on that side.
const placement = shallowRef('')
function place () {
  const r = rootEl.value?.getBoundingClientRect()
  if (!r) return
  const cls: string[] = []
  if (props.vertical) {
    cls.push(r.left > window.innerWidth * 0.6 ? styles.left : styles.right)
    if (r.top > window.innerHeight * 0.55) cls.push(styles.up)
  } else {
    cls.push(r.top > window.innerHeight * 0.55 ? styles.above : styles.below)
    if (r.left > window.innerWidth * 0.6) cls.push(styles.alignEnd)
  }
  placement.value = cls.join(' ')
}

// Takes the card off the dock, where it stood, as a pin you can drag anywhere.
function pinCard () {
  const r = cardEl.value?.getBoundingClientRect()
  const at = r ? { x: r.left / window.innerWidth * 100, y: r.top / window.innerHeight * 100 } : undefined
  addPin({ id: dockPinId(props.host.props.id), kind: 'dock', title: props.host.props.title, icon: dockIcon(props.host.props), data: { id: props.host.props.id }, at })
  props.host.pinned = null
  closeCard()
}

// The card makes way for the window it opened.
function closeCard () {
  if (timer) { clearTimeout(timer); timer = null }
  showCard.value = false
  menuOpen.value = false
}
const windowUp = computed(() => wm.active.value &&
  wm.widgets.value.some(w => w.wmId === props.host.props.wmId && w.wmWants === 'show'))
watch(windowUp, (up) => { if (up) closeCard() })

// Clicked on purpose, so the overlay opens with it.
function openFull () {
  closeCard()
  props.host.pinned = null
  if (!wm.active.value) openOverlay()
  props.host.onClick()
}

// While playing, a click on the icon opens its full window, runs its gameClick if
// it has one, or else opens its card or closes it again. One click arrives twice:
// from main's mouse hook as the button goes down, and as a page click as it comes
// up (only if the mouse was taken, so not always). Only the hook counts, in the
// app; the browser demo has only the page click.
let hookOpened = false
function pressedInGame (taken: boolean) {
  hookOpened = false
  if (wm.active.value) { openCard(); return }
  const does = clickWhilePlaying(props.host.props, dockConfig().hoverOpens)
  if (does === 'card') {
    if (offDock.value) return
    toggleCard()
    return
  }
  // Not taken: the game got this click too. It may be walking away from what
  // gameClick would act on, or a skill on its way past the window's icon, or not
  // even in focus.
  if (!taken) return
  if (does === 'window') {
    hookOpened = true
    openFull()
  } else {
    props.host.props.gameClick?.()
  }
}
function toggleCard () {
  if (!cardOpen.value) {
    openCard()
    return
  }
  if (timer) { clearTimeout(timer); timer = null }
  showCard.value = false
  props.host.pinned = null
}

function onWheel (e: WheelEvent) {
  const wheel = props.host.props.wheel
  if (!wheel) return
  e.preventDefault()
  const dir = wheelStep(e)
  if (dir) wheel(dir)
}

function click () {
  // The other half of the click that just opened the overlay.
  if (hookOpened) { hookOpened = false; return }
  if (!wm.active.value) {
    if (!Host.isElectron) toggleCard()
    return
  }
  openCard()
  if (props.host.props.pinnable) props.host.pinned = props.host.pinned ? null : 'click'
  props.host.onClick()
}

// Renders an item's card slot here; the slot still reads its widget's state.
const SlotOut = defineComponent({
  props: { entry: { type: Object as PropType<DockEntry>, required: true } },
  setup (p) {
    return () => p.entry.slots.card?.() ?? null
  }
})

const styles = useCssModule()
</script>

<style module>
.root { position: relative; display: inline-flex; flex: none; }
.icon {
  position: relative;
  height: 30px;
  min-width: 30px;
  display: inline-flex;
  align-items: center;
  border-radius: 15px;
  color: var(--w-accent);
  background: color-mix(in srgb, var(--w-panel) 55%, transparent);
  border: 1px solid var(--w-line);
  opacity: 0.6;
  transition: opacity 0.15s, background 0.15s;
  cursor: default;
}
.icon:hover, .hot, .peek { opacity: 1; }
.hot { box-shadow: 0 0 0 2px color-mix(in srgb, var(--w-accent) 35%, transparent); }
.peek { background: var(--w-panel); padding-right: 10px; }
/* A steady glow while something is running (P15: nothing pulses for attention). */
.glow { opacity: 1; box-shadow: 0 0 6px 1px color-mix(in srgb, var(--w-accent) 45%, transparent); }
.ring { position: absolute; left: -4px; top: -4px; pointer-events: none; }
.ringTrack { fill: none; stroke: var(--w-line); stroke-width: 2.5; }
.ringFill { fill: none; stroke: var(--w-accent); stroke-width: 2.5; }
.glyph { width: 28px; display: grid; place-items: center; font-size: calc(13px * var(--w-text-scale, 1)); }
.art { width: 20px; height: 20px; object-fit: contain; }
.icon.withRead, .icon.withStack { opacity: 0.85; }
.icon.withRead:hover, .icon.withRead.hot, .icon.withRead.peek, .icon.withStack:hover { opacity: 1; }
.withRead { gap: 8px; padding-right: 12px; background: var(--w-panel); }
.read { font-size: calc(12px * var(--w-text-scale, 1)); color: var(--w-fg); white-space: nowrap; max-width: 18rem; overflow: hidden; text-overflow: ellipsis; }
/* A second, smaller line under the readouts: the pill grows down, the icon stays put. */
.twoLine { height: auto; min-height: 30px; align-items: flex-start; padding-bottom: 4px; }
.twoLine .glyph { height: 28px; }
.reads { display: flex; flex-direction: column; min-width: 0; }
.readRow { display: flex; gap: 8px; align-items: center; height: 28px; }
.readBelow { font-size: calc(11.5px * var(--w-text-scale, 1)); line-height: 1.25; max-width: 30rem; }
.read-up { color: var(--w-up); }
.read-down { color: var(--w-down); }
.read-dim { color: var(--w-dim); }
.peekText { font-size: calc(12px * var(--w-text-scale, 1)); color: var(--w-fg); white-space: nowrap; max-width: 30rem; overflow: hidden; text-overflow: ellipsis; }
.badge {
  /* One count badge across the shell (shell polish pick 6): round, gold with a
     dark ring and a lit rim, on the slot's top-right corner; red for problems. */
  position: absolute;
  top: -5px;
  right: -5px;
  min-width: calc(16px * var(--w-text-scale, 1));
  height: calc(16px * var(--w-text-scale, 1));
  padding: 0 4px;
  border-radius: 8px;
  font: 700 var(--w-fs-xs)/calc(14px * var(--w-text-scale, 1)) var(--w-num);
  text-align: center;
  white-space: nowrap;
  color: var(--w-accent-fg);
  background: var(--w-gold, var(--w-accent));
  border: 1px solid #000;
  box-shadow: 0 0 0 1px var(--w-frame-hi, var(--w-accent));
  pointer-events: none;
}
/* On the art, outlined in black like a stack size in the game. */
.stack {
  position: absolute;
  left: 15px;
  bottom: -4px;
  transform: translateX(-50%);
  font: 700 calc(11px * var(--w-text-scale, 1))/1 var(--w-num);
  white-space: nowrap;
  color: #fff;
  text-shadow: -1px -1px 0 #000, 1px -1px 0 #000, -1px 1px 0 #000, 1px 1px 0 #000, 0 0 3px #000;
  pointer-events: none;
}
.stack-up { color: #8fe39c; }
.stack-down { color: #ff8a7d; }
.tone-up { background: var(--w-up); color: #0d1f13; }
.tone-down { background: var(--w-down); color: #fff; }
.tone-warn { background: var(--w-warn); color: #1a1408; }
/* The game art (shell polish pick 2): each icon sits in the toolbar's bag slot,
   full strength, with the toolbar's copper glow while its card is open. Readouts
   sit in a bronze strip beside the slot. PoE 2's art brings its own slot. */
:global([data-woke-art]) .icon {
  height: 32px; min-width: 32px; border-radius: 0; border: 0; background: none; opacity: 1;
}
:global([data-woke-art]) .icon { --slot-tint: rgba(24, 17, 10, 0.45); --slot-line: rgba(168, 136, 79, 0.6); --slot-edge: rgba(0, 0, 0, 0.7); }
/* Smoked slot (Guy's pick A, 2026-12-20): the slot art at half strength over a
   warm tint, so the game shows through; a bronze line inside, a dark edge outside. */
:global([data-woke-art]) .glyph {
  width: 32px; height: 32px; flex: none; position: relative; isolation: isolate;
  background: var(--slot-tint); box-shadow: 0 0 0 1px var(--slot-edge), inset 0 0 0 1px var(--slot-line);
}
:global([data-woke-art]) .glyph::before {
  content: ''; position: absolute; inset: 0; z-index: -1; pointer-events: none;
  background: var(--art-slot) center / 100% 100% no-repeat; opacity: 0.5; transition: opacity 0.15s;
}
:global([data-woke-art]) .icon:hover .glyph::before, :global([data-woke-art]) .hot .glyph::before, :global([data-woke-art]) .glow .glyph::before { opacity: 0.75; }
:global([data-woke-art]) .art { width: 22px; height: 22px; }
:global([data-woke-art]) .hot .glyph, :global([data-woke-art]) .glow .glyph {
  box-shadow: 0 0 0 1px var(--slot-edge), inset 0 0 0 1px #a8834c, inset 0 0 12px rgba(214, 160, 80, 0.45), 0 0 8px rgba(214, 160, 80, 0.35);
}
:global([data-woke-art]) .hot { box-shadow: none; }
/* One plate (Guy's pick A): the slot and its readout share one tinted plate,
   one outline, a thin divider; the text centred in it. */
:global([data-woke-art]) .withRead, :global([data-woke-art]) .peek {
  gap: 9px; padding-right: 10px; background: rgba(24, 17, 10, 0.55);
  box-shadow: 0 0 0 1px var(--slot-edge), inset 0 0 0 1px var(--slot-line);
}
:global([data-woke-art]) .withRead .glyph, :global([data-woke-art]) .peek .glyph { background: none; box-shadow: inset -1px 0 0 var(--slot-line); }
:global([data-woke-art]) .hot.withRead .glyph, :global([data-woke-art]) .hot.peek .glyph,
:global([data-woke-art]) .glow.withRead .glyph, :global([data-woke-art]) .glow.peek .glyph { box-shadow: inset 0 0 0 1px #a8834c, inset 0 0 12px rgba(214, 160, 80, 0.45); }
:global([data-woke-art]) .twoLine { height: auto; min-height: 32px; }
:global([data-woke-art]) .twoLine .glyph, :global([data-woke-art]) .readRow { height: 32px; }
:global([data-woke-art]) .ring { left: -2px; top: -2px; z-index: 1; }
.led {
  position: absolute;
  bottom: -1px;
  right: -1px;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  border: 1px solid var(--w-panel);
}
.led-on { background: var(--w-up); box-shadow: 0 0 5px var(--w-up); }
.led-warn { background: var(--w-warn); }
.led-error { background: var(--w-down); box-shadow: 0 0 5px var(--w-down); }
.card {
  position: absolute;
  z-index: 10;
  max-height: 70vh;
  overflow: auto;
  background: var(--w-panel);
  border: 1px solid var(--w-line-strong, var(--w-line));
  border-radius: var(--w-radius);
  box-shadow: var(--w-shadow);
  color: var(--w-fg);
  font-size: var(--w-fs-md);
}
.below { top: calc(100% + 6px); left: 0; }
.above { bottom: calc(100% + 6px); left: 0; }
.alignEnd { left: auto; right: 0; }
.right { left: calc(100% + 6px); top: 0; }
.left { right: calc(100% + 6px); top: 0; }
.up { top: auto; bottom: 0; }
.cardHead {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px var(--w-pad);
  background: var(--w-header-bg);
  border-bottom: 1px solid var(--w-line);
  font-size: var(--w-fs-md);
}
/* The game look (P5): bronze frame, centred small caps title over a gold fade line. */
/* Corner marks as background layers: a card scrolls, and an ::after overlay would scroll away with it. */
:global([data-woke-look="game"]) .card {
  font-family: var(--w-body); border-color: var(--w-frame); box-shadow: var(--w-frame-shadow);
  --c: linear-gradient(var(--w-frame-hi), var(--w-frame-hi));
  background-image: var(--c), var(--c), var(--c), var(--c), var(--c), var(--c), var(--c), var(--c);
  background-repeat: no-repeat;
  background-size: 10px 2px, 2px 10px, 10px 2px, 2px 10px, 10px 2px, 2px 10px, 10px 2px, 2px 10px;
  background-position: 0 0, 0 0, 100% 0, 100% 0, 0 100%, 0 100%, 100% 100%, 100% 100%;
}
:global([data-woke-look="game"]) .cardHead :global(:is(.w-accent, .w-head-font):not(i)) { font-family: var(--w-label); letter-spacing: 0.04em; }
:global([data-woke-look="game"]) .cardHead :global(:is(.w-accent, .w-head-font)) { color: var(--w-gold); }
:global([data-woke-look="game"]) .cardHead {
  position: relative; justify-content: center; border-bottom-color: transparent;
  /* The top corner marks, since the header covers the card's own. */
  --c: linear-gradient(var(--w-frame-hi), var(--w-frame-hi));
  background: var(--c) 0 0 / 10px 2px no-repeat, var(--c) 0 0 / 2px 10px no-repeat,
    var(--c) 100% 0 / 10px 2px no-repeat, var(--c) 100% 0 / 2px 10px no-repeat, var(--w-head-ground);
  font-family: var(--w-label); font-size: var(--w-fs-lg); letter-spacing: 0.04em; color: var(--w-gold);
}
:global([data-woke-look="game"]) .cardHead::after {
  content: ""; position: absolute; left: 12px; right: 12px; bottom: -1px; height: 1px; pointer-events: none; background: var(--w-gold-fade);
}
.headActs { margin-left: auto; display: flex; align-items: center; gap: 1px; }
:global([data-woke-look="game"]) .headActs { position: absolute; right: 6px; top: 50%; transform: translateY(-50%); }
/* Room for the head's buttons, so a long title stops short of them. */
:global([data-woke-look="game"]) .cardHead:has(.headActs > :nth-child(2)) { padding-right: 58px; padding-left: 58px; }
:global([data-woke-look="game"]) .cardHead:has(.headActs > :only-child) { padding-right: 32px; padding-left: 32px; }
.pinBtn {
  padding: 2px 6px;
  border-radius: var(--w-radius-sm);
  color: var(--w-dim);
  font-size: var(--w-fs-xs);
}
.pinBtn:hover { color: var(--w-fg); background: var(--w-accent-soft); }
.pinMark {
  position: absolute;
  top: -5px;
  left: -5px;
  font-size: var(--w-fs-xs);
  color: var(--w-accent);
  pointer-events: none;
}
.extraHead {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 4px var(--w-pad) 2px;
  border-top: 1px solid var(--w-line);
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
.extraIcon { --w-icon-md: 14px; --w-fs-lg: var(--w-fs-caps); }
.open { display: block; width: 100%; padding: var(--w-s1) var(--w-pad); text-align: left; font-size: var(--w-fs-sm); color: var(--w-accent); border-top: 1px solid var(--w-line); }
:global([data-woke-look="game"]) .open { font-family: var(--w-label); font-size: var(--w-fs-md); letter-spacing: 0.03em; color: var(--w-gold); }
:global([data-woke-look="game"]) .open:hover { color: var(--w-gold-hi); }
.open i { font-size: 0.8em; margin-left: 2px; }
.open:hover { background: var(--w-accent-soft); }
.open:focus-visible { outline: 2px solid var(--w-accent); outline-offset: -2px; }
@media (prefers-reduced-motion: reduce) { .icon { transition: none; } }
</style>
