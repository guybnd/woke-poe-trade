<template>
  <div v-if="menu" :class="$style.backdrop" @mousedown="closeMenu" @contextmenu.prevent="closeMenu" />
  <div v-if="menu" ref="menuEl" data-w-popup :data-woke-frame="menu.frame ? '' : undefined" :class="[$style.menu, 'w-enter', { [$style.withItem]: menu.item, [$style.wide]: menu.items.some(m => 'wrap' in m && m.wrap) }]" :style="menuPos" role="menu" tabindex="-1"
    @keydown="onMenuKey" @contextmenu.prevent>
    <template v-if="menu.item">
      <div :class="$style.head">
        <img v-if="menu.item.art" :src="menu.item.art" class="w-game-icon" :class="$style.art" alt="">
        <span class="w-trunc" :class="[$style.name, menu.item.nameClass]">{{ menu.item.name }}</span>
        <span v-if="menu.item.price" class="w-num" :class="$style.price">{{ menu.item.price }}</span>
      </div>
      <div :class="$style.strip" data-strip role="group" :aria-label="menu.item.name">
        <button v-for="(a, i) in menu.item.actions" :key="i" type="button" role="menuitem" :class="$style.act"
          :disabled="a.disabled" :title="a.title" :data-tip-keys="a.keys" :aria-label="a.title ?? a.label" @click="pickAction(a)">
          <i :class="a.icon" />
          <span>{{ a.label }}</span>
        </button>
      </div>
      <div v-if="menu.items.length" :class="$style.sep" role="separator" />
    </template>
    <!-- Guy's pick A (2026-12-17): gold headings with an icon, every row's icon in a
         small framed square (lit when on), numbers boxed at the right. -->
    <template v-for="(item, i) in menu.items" :key="i">
      <div v-if="'separator' in item && item.heading" :class="[$style.heading, { [$style.first]: i === 0 }]" role="separator">
        <i v-if="item.headingIcon ?? headingIcon(item.heading)" :class="[item.headingIcon ?? headingIcon(item.heading), $style.hic]" aria-hidden="true" />{{ item.heading }}
      </div>
      <div v-else-if="'separator' in item" :class="$style.sep" role="separator" />
      <div v-else-if="'switch' in item" :class="$style.switch" role="radiogroup" data-menu-switch>
        <button v-for="(o, j) in item.options" :key="j" type="button" role="menuitemradio" :aria-checked="o.on" :title="o.title"
          :class="{ [$style.on]: o.on }" @click="o.action()">
          <img v-if="o.img" :src="o.img" :class="$style.swimg" alt=""><i v-else-if="o.icon" :class="o.icon" aria-hidden="true" />{{ o.label }}
        </button>
      </div>
      <button v-else type="button" :role="item.checked !== undefined ? 'menuitemcheckbox' : 'menuitem'" :aria-checked="item.checked" :disabled="item.disabled"
        :class="[$style.item, { [$style.danger]: item.danger, [$style.hl]: i === hl, [$style.tall]: item.wrap, [$style.lit]: item.checked }]"
        :title="item.title" :data-hl="i === hl ? '' : undefined" @mouseenter="hl = i" @click="pick(item)">
        <!-- Drawing only: the row's name stays its label. Its own art or icon keeps its
             place when the row is on, with a small ✓ on the square's corner. -->
        <span :class="$style.sq" data-menu-icon aria-hidden="true">
          <img v-if="item.gameIcon" :src="item.gameIcon" class="w-game-icon" alt="">
          <i v-else-if="item.icon" :class="item.icon" />
          <i v-else-if="item.checked" class="fas fa-check" />
          <i v-else :class="autoIcon(item.label)" />
          <i v-if="item.checked && (item.gameIcon || item.icon)" class="fas fa-check" :class="$style.badge" />
        </span>
        <span :class="[$style.label, item.wrap ? $style.wrap : 'w-trunc']"><span :class="{ [$style.drawn]: item.labelStyle }" :style="item.labelStyle">{{ item.label }}</span><span v-if="item.note" :class="$style.note">{{ item.note }}</span></span>
        <span v-if="item.value" class="w-num" :class="$style.val" data-menu-value>{{ item.value }}</span>
        <WKbd v-if="item.keys" :keys="item.keys" :class="$style.keys" />
      </button>
    </template>
  </div>

  <!-- A note slides in from the side and fades out (pick B, 22 Dec). -->
  <TransitionGroup name="w-toast" @before-leave="quietLeaving"><ToastRow v-for="t in list" :key="t.id" :toast="t" /></TransitionGroup>
</template>

<script setup lang="ts">
// Mounted once in the overlay. Renders the shared menu and done/undo notes.
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import WKbd from './WKbd.vue'

// A note fading out is no longer the note: screen readers and tests see only
// the one that replaced it.
function quietLeaving (el: Element) {
  el.removeAttribute('role')
  el.setAttribute('aria-hidden', 'true')
}
import ToastRow from './ToastRow.vue'
import { closeMenu, menuRefreshed, menuRefreshing, menuState, toasts, undoToast, type MenuEntry, type MenuItemAction } from './layer'
import { autoIcon, headingIcon } from './menu-icons'
import { Host } from '@/web/background/IPC'

const menu = menuState
const list = toasts
const menuEl = ref<HTMLElement | null>(null)
const hl = ref(-1)
const size = ref({ w: 0, h: 0 })
// Menus and notes follow the panel size setting like panels do. With CSS zoom,
// left/top are in zoomed units, so screen coordinates are divided by it.
const scale = ref(1)
function readScale () {
  scale.value = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
}

// A menu never outlives what it was opened on: the overlay going inactive or
// hidden, or its panel closing (Esc, a hotkey, a click on the game) closes it.
Host.onEvent('MAIN->OVERLAY::focus-change', (state) => { if (!state.overlay) closeMenu() })
Host.onEvent('MAIN->OVERLAY::visibility', (e) => { if (!e.isVisible) closeMenu() })
let anchorTimer: ReturnType<typeof setInterval> | undefined
function watchAnchor (anchor: Element | null | undefined) {
  clearInterval(anchorTimer)
  anchorTimer = undefined
  if (!anchor) return
  // Gone from the page, or drawn nowhere (display: none on a hidden panel).
  anchorTimer = setInterval(() => {
    if (!anchor.isConnected || anchor.getClientRects().length === 0) closeMenu()
  }, 250)
}
onUnmounted(() => clearInterval(anchorTimer))

watch(toasts, readScale)
watch(menu, async (m) => {
  // A switch redrew it (refreshMenu): keep highlight, focus and the anchor timer.
  if (menuRefreshing) { menuRefreshed(); return }
  hl.value = m?.choice ? m.items.findIndex(it => 'checked' in it && it.checked) : -1
  watchAnchor(m?.anchor)
  if (!m) return
  readScale()
  await nextTick()
  const el = menuEl.value
  if (!el) return
  const r = el.getBoundingClientRect()
  size.value = { w: r.width, h: r.height }
  el.focus({ preventScroll: true })
  if (hl.value >= 0) showLine()
})

// Keep the menu inside the window.
const menuPos = computed(() => {
  const m = menu.value
  if (!m) return {}
  const x = Math.max(8, Math.min(m.x, window.innerWidth - size.value.w - 8))
  const y = m.y + size.value.h > window.innerHeight - 8 ? Math.max(8, m.y - size.value.h) : m.y
  return { left: `${x / scale.value}px`, top: `${y / scale.value}px` }
})

function pick (item: MenuEntry) {
  if ('separator' in item || 'switch' in item || item.disabled) return
  closeMenu()
  item.action()
}

function pickAction (a: MenuItemAction) {
  if (a.disabled) return
  closeMenu()
  a.action()
}

// A list longer than the window scrolls: keep the highlighted line in it.
async function showLine () {
  await nextTick()
  menuEl.value?.querySelector('[data-hl]')?.scrollIntoView({ block: 'nearest' })
}

function move (dir: 1 | -1) {
  const items = menu.value?.items ?? []
  // Nothing highlighted yet: Down starts at the top, Up at the bottom (it
  // used to skip the last item).
  const start = hl.value < 0 ? (dir === 1 ? -1 : items.length) : hl.value
  for (let n = 0, i = start; n < items.length; n++) {
    i = (i + dir + items.length) % items.length
    const it = items[i]
    if (!('separator' in it) && !('switch' in it) && !it.disabled) { hl.value = i; showLine(); return }
  }
}

// Left and Right walk the item strip; with no list under it, Up and Down too.
function stripKey (e: KeyboardEvent): boolean {
  if (!menu.value?.item) return false
  const listEmpty = !menu.value.items.some(it => !('separator' in it) && !('switch' in it) && !it.disabled)
  const dir = e.key === 'ArrowRight' || (listEmpty && e.key === 'ArrowDown') ? 1 : e.key === 'ArrowLeft' || (listEmpty && e.key === 'ArrowUp') ? -1 : 0
  if (!dir) return false
  const buttons = [...(menuEl.value?.querySelectorAll<HTMLButtonElement>('[data-strip] button:not(:disabled)') ?? [])]
  if (!buttons.length) return false
  e.preventDefault()
  const at = buttons.indexOf(document.activeElement as HTMLButtonElement)
  const next = at < 0 ? (dir === 1 ? 0 : buttons.length - 1) : (at + dir + buttons.length) % buttons.length
  hl.value = -1
  buttons[next].focus()
  return true
}

function onMenuKey (e: KeyboardEvent) {
  if (stripKey(e)) return
  // Enter or Space on a switch button is that button's, not the highlighted row's.
  if ((e.target as Element | null)?.closest?.('[data-menu-switch]') && e.key !== 'Escape') return
  if (e.key === 'ArrowDown') { e.preventDefault(); move(1) } else if (e.key === 'ArrowUp') { e.preventDefault(); move(-1) } else if (e.key === 'Escape') { e.preventDefault(); closeMenu() } else if ((e.key === 'Enter' || (e.key === ' ' && menu.value?.choice)) && hl.value >= 0) {
    e.preventDefault()
    pick(menu.value!.items[hl.value])
  }
}

function onKey (e: KeyboardEvent) {
  // A window's own Ctrl + Z (useWindowKeys) came first.
  if (e.defaultPrevented) return
  const t = e.target as HTMLElement | null
  if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA')) return
  // Ctrl + Shift + Z is redo, never a note's undo.
  if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === 'z' && undoToast()) e.preventDefault()
}
onMounted(() => window.addEventListener('keydown', onKey))
onUnmounted(() => window.removeEventListener('keydown', onKey))
</script>

<style module>
.drawn {
  padding: 0 6px;
  font-family: FontinSmallCaps, Georgia, serif;
  /* A filter label's look: no shadow from the menu around it. */
  text-shadow: none;
}
.backdrop { position: fixed; inset: 0; z-index: 1000; }
.wrap { white-space: normal; line-height: 1.3; }
.menu.wide { max-width: 440px; }
.menu {
  position: fixed; z-index: 1001; min-width: 200px; max-width: 320px; padding: var(--w-s1);
  background: var(--w-panel); backdrop-filter: var(--w-blur);
  border: 1px solid var(--w-line-strong); border-radius: var(--w-r-md); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-md); color: var(--w-fg);
  outline: none;
  max-height: calc((100vh - 16px) / var(--w-ui-scale, 1)); overflow-y: auto;
  zoom: var(--w-ui-scale, 1);
}
.item {
  display: flex; align-items: center; gap: 9px; width: 100%; height: calc(var(--w-row-h) + 2px);
  padding: 0 var(--w-s2) 0 6px; border-radius: var(--w-r-sm); text-align: left; color: var(--w-fg);
}
/* The row's icon in a small framed square; lit when the row is on. */
.sq {
  width: calc(22px * var(--w-text-scale, 1)); height: calc(22px * var(--w-text-scale, 1)); flex: none; display: inline-grid; place-items: center; border-radius: 2px;
  background: color-mix(in srgb, var(--w-panel-solid-base, #0a0806) 70%, var(--w-gold, var(--w-accent)) 6%);
  border: 1px solid color-mix(in srgb, var(--w-frame, var(--w-line-strong)) 55%, transparent);
  color: var(--w-gold, var(--w-accent)); font-size: calc(11px * var(--w-text-scale, 1));
}
.sq { position: relative; }
.sq img { width: 18px; height: 18px; object-fit: contain; }
.badge { position: absolute; right: -4px; bottom: -4px; padding: 1px; border-radius: 2px; background: var(--w-panel-solid-base, #0a0806); color: var(--w-gold-hi, var(--w-accent)); font-size: calc(8px * var(--w-text-scale, 1)); }
.hl .sq { border-color: var(--w-frame-hi, var(--w-accent)); color: var(--w-gold-hi, var(--w-accent)); }
.lit .sq { background: var(--w-accent-soft); border-color: var(--w-frame-hi, var(--w-accent)); color: var(--w-gold-hi, var(--w-accent)); }
.danger .sq { color: var(--w-down); }
.sq :global(.w-menu-dot) { font-size: calc(4px * var(--w-text-scale, 1)); opacity: .6; }
.note { margin-left: 0.4em; color: var(--w-dim); font-size: var(--w-fs-sm, var(--w-fs-md)); }
/* A number the row sets, boxed so they line up down the menu. */
.val {
  flex: none; min-width: 2.6em; text-align: center; padding: 0 6px; line-height: calc(18px * var(--w-text-scale, 1)); border-radius: 2px;
  border: 1px solid color-mix(in srgb, var(--w-frame, var(--w-line-strong)) 70%, transparent);
  background: var(--w-well, var(--w-panel-2)); color: var(--w-gold-hi, var(--w-fg)); font-weight: 600;
}
/* One choice with several states: every state shows, the current one lit. */
.switch { display: flex; margin: 2px 6px 6px; border: 1px solid color-mix(in srgb, var(--w-frame, var(--w-line-strong)) 80%, transparent); border-radius: 2px; overflow: hidden; }
.switch button { flex: 1 1 0; display: inline-flex; align-items: center; justify-content: center; gap: 5px; padding: 3px 4px; color: var(--w-dim); }
.switch button + button { border-left: 1px solid color-mix(in srgb, var(--w-frame, var(--w-line-strong)) 80%, transparent); }
.switch button:hover { color: var(--w-fg); background: var(--w-accent-soft); }
.switch button.on { background: var(--w-accent-soft); color: var(--w-gold-hi, var(--w-accent)); box-shadow: inset 0 -2px 0 var(--w-gold, var(--w-accent)); }
.switch .swimg { width: 16px; height: 16px; object-fit: contain; }
.switch i { font-size: calc(10px * var(--w-text-scale, 1)); }
.item:disabled { opacity: 0.45; }
.tall { height: auto; min-height: var(--w-row-h); padding-top: 4px; padding-bottom: 4px; }
.hl { background: var(--w-accent-soft); }
/* Each line set apart from the next by a hairline, and the one under the mouse
   framed in gold (WOKEPOET-1039): drawn as shadows, so no line grows or moves. */
.item + .item:not(.hl) { box-shadow: inset 0 1px 0 color-mix(in srgb, var(--w-line) 75%, transparent); }
.item.hl:not(:disabled) { box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--w-gold, var(--w-accent)) 60%, transparent); }
.label { flex: 1; }
.keys { margin-left: var(--w-s3); }
.danger { color: var(--w-down); }
.withItem { min-width: 320px; max-width: 420px; }
.head { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) var(--w-s2) var(--w-s2); }
.art { width: 22px; height: 22px; flex: none; object-fit: contain; }
.name { flex: 1; font-family: FontinSmallCaps, Georgia, serif; font-size: var(--w-fs-lg); }
.price { color: var(--w-dim); flex: none; }
.strip { display: flex; gap: 2px; }
.act {
  flex: 1 1 0; min-width: 44px; display: flex; flex-direction: column; align-items: center; gap: 3px;
  padding: var(--w-s2) 2px; border-radius: var(--w-r-sm); color: var(--w-fg); font-size: var(--w-fs-md);
}
.act i { font-size: calc(16px * var(--w-text-scale, 1)); color: var(--w-accent); }
.act:hover:not(:disabled), .act:focus-visible { background: var(--w-accent-soft); outline: none; }
.act:disabled { opacity: 0.4; }
.sep { height: 1px; margin: var(--w-s1) 2px; background: var(--w-line); }
.heading {
  display: flex; align-items: center; gap: 7px;
  margin-top: 3px; padding: 7px var(--w-s2) 3px; border-top: 1px solid var(--w-line);
  font-family: FontinSmallCaps, Georgia, serif; font-size: var(--w-fs-md); color: var(--w-gold, var(--w-accent));
}
.hic { font-size: calc(10px * var(--w-text-scale, 1)); color: var(--w-frame-hi, var(--w-accent)); }
.heading.first { margin-top: 0; border-top: 0; }
</style>
