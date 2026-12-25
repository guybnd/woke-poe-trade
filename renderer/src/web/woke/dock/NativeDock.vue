<script setup lang="ts">
// In the native app this stands in for the dock: it tells the app what each
// icon shows, lays out the cards that are open there, and passes clicks on.
// The page isn't on screen while you play: no animation frames here.
import { computed, defineComponent, inject, nextTick, onMounted, onUnmounted, shallowReactive, shallowRef, watch } from 'vue'
import type { PropType } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import type { BaseType } from '@/assets/data'
import { Host } from '@/web/background/IPC'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { dockArt, dockConfig, dockEntries, dockIcon, ensureDockConfig, holdOpen, runDismissals } from './dock'
import type { DockEntry, DockMenuAction } from './dock'
import { useZone } from '../shared/zone'
import { panelsHidden } from '../shared/hide-all'
import { useHotkeyHealth } from '../switchboard/hotkey-health'
import { HOTKEY_PROBLEMS, healthProblems } from './health'
import { MAIN_KEY } from './shelf'
import { clockEvery, nativeActs, onClocks, pageDock, runClocks } from './native'
import { HOVER, hoverLooks, isTextBox, pictureOf } from './native-card'
import { pinScale, pins } from '../pins/pins'
import { setAppHover } from '../ui/app-hover'
import { helpTip } from '../ui/help-tip'
import { closeMenu, menuRefreshing, menuState, settleMenuOffer, undoToast } from '../ui/layer'
import { useNotesOut } from './notes-out'
import { closeUnheld, keywordStack } from '../ui/tooltip/keyword-stack'
import { closeTip, tip as gameTip, tipPinned } from '../ui/tooltip/tooltip'
import type { CardPicture } from './native-card'
import { uiArt, WOKE_LOOKS } from '../ui/ui-art'
import { clampUiSize, uiSize } from '../ui/ui-size'
import { peekKey } from '../shared/key-peek'
import { searchRequest } from '../search/widget'
import { savedOpenRequest } from '../shared/saved-open'
import { marketSearchRequest } from '../market/widget'
import { openReportDialog } from '../app/report'
import { runUpdateCheck } from '../settings/update-check'
import { toast } from '../ui'

ensureDockConfig()
useZone()
useNotesOut()
onUnmounted(runDismissals())
const hotkeys = useHotkeyHealth()

const every = shallowRef(clockEvery())
onClocks(() => { every.value = clockEvery() })

// Cards open in the app, or pinned there.
const open = shallowReactive(new Map<string, DockEntry>())
// Which of them are pins: as wide as what's in them, with the cards inside them.
const pinned = shallowReactive(new Set<string>())
const hostOf = (id: string) => { const h = byId(id)?.props.into; return h && pinned.has(id) && pinned.has(h) && open.has(h) ? h : id }
const pinHosts = computed(() => [...open].filter(([id]) => pinned.has(id) && hostOf(id) === id).map(([id]) => ({ id, cards: [...open].filter(([o]) => hostOf(o) === id).sort(([o]) => o === id ? -1 : 1) })))
const single = computed(() => [...open].filter(([id]) => !pinned.has(id)))
const pictures = shallowReactive(new Map<string, CardPicture>())
const hits = new Map<string, Map<number, HTMLElement>>()
const byId = (id: string) => dockEntries.value.find(e => e.props.id === id)

function setOpen (id: string, on: boolean) {
  const was = open.get(id)
  const now = on ? byId(id) : undefined
  if (was === now) return
  if (was) { if (menuHost.value === id) closeMenu(); if (under?.id === id) letGo(); open.delete(id); pictures.delete(id); hits.delete(id); holdOpen(was, false) }
  if (now) { holdOpen(now, true); open.set(id, now) }
}
// A widget that was made again has another entry under the same name.
watch(dockEntries, () => { for (const [id, e] of open) if (byId(id) !== e) { setOpen(id, false); setOpen(id, true) } })

const menuOf = (menu?: DockMenuAction[]) => menu?.map((a, i) => ({ label: a.label, icon: a.icon, act: 'menu', arg: String(i), checked: a.checked === true, disabled: a.disabled === true }))
const rem = (width?: string) => !width ? undefined : width.endsWith('rem') ? parseFloat(width) * 16 : parseFloat(width)

// One folded into another's card is as wide as that card.
const widthOf = (e: DockEntry) => {
  const host = e.props.into ? byId(e.props.into) : undefined
  return rem((host?.props.show ? host : e).props.cardWidth) ?? 320
}

function said (e: DockEntry) {
  const p = e.props
  const card = pictures.get(p.id)
  if (!p.show) return { id: p.id, title: p.title, show: false, into: p.into }
  return {
    id: p.id,
    title: p.title,
    show: true,
    art: dockArt(p),
    icon: dockIcon(p),
    badge: p.badge == null || p.badge === '' ? undefined : String(p.badge),
    tone: p.tone,
    led: p.led ?? undefined,
    into: p.into,
    wmId: p.wmId,
    gameClick: p.gameClick != null || undefined,
    cardWidth: rem(p.cardWidth),
    progress: p.progress ?? undefined,
    glow: p.glow || undefined,
    pinnable: p.pinnable || undefined,
    held: e.pinned,
    // Its window is open: the card makes way.
    up: (p.wmId != null && wm.active.value && wm.widgets.value.some(w => w.wmId === p.wmId && w.wmWants === 'show')) || undefined,
    readouts: p.readouts?.map(r => ({ text: r.text, tone: r.tone, minCh: r.minCh ?? 0 })),
    stack: p.stack ?? undefined,
    steady: p.steady ? { text: p.steady.text, sub: p.steady.sub, menu: p.steady.menu?.map((a, i) => ({ label: a.label, icon: a.icon, act: 'steady', arg: String(i) })) ?? [] } : undefined,
    menu: menuOf(p.menu),
    head: p.headAction ? { label: p.headAction.label, icon: p.headAction.icon, act: 'head' } : undefined,
    wheel: p.wheel != null || undefined,
    wake: p.wake,
    // Icons with nothing in their card.
    bare: e.slots.card == null || undefined,
    lines: e.messages.map(m => ({ key: m.key ?? MAIN_KEY, text: m.text, at: m.at, until: Number.isFinite(m.until) ? m.until : undefined, ms: Number.isFinite(m.ms) ? m.ms : undefined })),
    card
  }
}
// ---- A window you pinned (Craft) ----

// While you play it can only be looked at, today too: the app draws a picture
// of it in its place, made anew when something in it changes.
const wm = inject<WidgetManager>('wm')!
const keptWanted = computed(() => !wm.active.value && wm.widgets.value.some(w => w.wmType === 'woke-craft' && w.wmWants === 'show' && (w as { pinned?: boolean }).pinned === true))
const kept = shallowRef<{ id: string, r: number[], card: CardPicture } | null>(null)
let keptDue = false
function lookAtKept () {
  keptDue = false
  const el = keptWanted.value ? document.querySelector<HTMLElement>('[data-craft]') : null
  if (!el) { kept.value = null; return }
  const r = el.getBoundingClientRect()
  const { picture } = pictureOf(el)
  // Nothing in it takes the mouse.
  picture.parts = picture.parts.filter(p => p.k !== 'hit')
  const now = { id: 'craft', r: [r.left, r.top, r.width, r.height].map(Math.round), card: picture }
  if (JSON.stringify(now) !== JSON.stringify(kept.value)) kept.value = now
}
const keptSoon = () => { if (!keptDue) { keptDue = true; queueMicrotask(lookAtKept) } }
const keptChanges = new MutationObserver(keptSoon)
watch(keptWanted, (on) => {
  keptChanges.disconnect()
  if (on) {
    const el = document.querySelector('[data-craft]')
    if (el) keptChanges.observe(el, { subtree: true, childList: true, attributes: true, characterData: true })
  }
  nextTick(lookAtKept).catch(() => {})
}, { immediate: true, flush: 'post' })
onUnmounted(() => { keptChanges.disconnect() })

watch(wm.active, (active) => { document.body.toggleAttribute('data-app-playing', !active) }, { immediate: true })
onUnmounted(() => { document.body.removeAttribute('data-app-playing') })
watch(tipPinned, (held) => { document.body.toggleAttribute('data-app-held', held) }, { immediate: true, flush: 'sync' })
onUnmounted(() => { document.body.removeAttribute('data-app-held') })

// ---- What the mouse is on over there ----

// The page shows what it would show here: an item's tooltip, a row's buttons.
let under: { id: string, n: number, el: HTMLElement } | null = null
interface TipOut {
  id: string
  // The part of the card it is for.
  n: number
  card: CardPicture
  // Held with Alt: it stays where it is and takes the mouse. The keywords open in it, each with
  // the place of its word there and the height of its last line, which a kept one hasn't.
  held?: true
  words?: Array<{ r: number[], card: CardPicture, foot: number }>
  // A gem's level, moved by the wheel, and how far it goes.
  level?: number[]
}
const tipOut = shallowRef<TipOut | null>(null)
let tipHits = new Map<number, HTMLElement>()
// The part the tooltip came from: under Alt the mouse goes on into the tooltip.
let tipFor: { id: string, n: number } | null = null
function pathOf (el: Element | undefined): Element[] {
  const out: Element[] = []
  for (; el && !el.matches('[data-native-card]'); el = el.parentElement ?? undefined) out.unshift(el)
  return out
}
function pointAt (to: typeof under) {
  const was = under
  if (was?.el === to?.el) return
  under = to
  const [before, now] = [pathOf(was?.el), pathOf(to?.el)]
  const at = to?.el.getBoundingClientRect()
  const mouse = (kind: string, bubbles: boolean, other: Element | undefined) => new MouseEvent(kind, { bubbles, relatedTarget: other ?? null, clientX: at?.left, clientY: at?.top })
  setAppHover(to?.el ?? null)
  was?.el.dispatchEvent(mouse('mouseout', true, to?.el))
  for (const el of before.reverse()) if (!now.includes(el)) { el.removeAttribute(HOVER); el.dispatchEvent(mouse('mouseleave', false, to?.el)) }
  for (const el of now) if (!before.includes(el)) { el.setAttribute(HOVER, ''); el.dispatchEvent(mouse('mouseenter', false, was?.el)) }
  to?.el.dispatchEvent(mouse('mouseover', true, was?.el))
  tips.disconnect()
  if (to) tips.observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true })
  else tipOut.value = null
}
function letGo () {
  if (tipPinned.value) closeTip()
  pointAt(null)
}
let tipDue = false
const tips = new MutationObserver(() => { if (!tipDue) { tipDue = true; queueMicrotask(lookAtTip) } })
function lookAtTip () {
  tipDue = false
  // An item's, a mod's, or the card of plain help that a tile or a "?" brings up.
  const wanted = gameTip.value ? '[data-tip-game]:not([data-tip-parked], [data-keyword-tip])' : helpTip.value ? '[data-help-card]' : null
  const el = under && wanted ? document.querySelector<HTMLElement>(wanted) : null
  if (!under || !el) { tipOut.value = null; tipFor = null; return }
  // Hidden until it has its size.
  if (el.style.visibility === 'hidden') return
  const at = el.getBoundingClientRect()
  const picture = whole(el)
  const held = tipPinned.value
  if (!held || !tipFor) tipFor = { id: under.id, n: under.n }
  tipHits = picture.hits
  // Its header would drag it away here.
  const header = el.querySelector('header')
  picture.card.parts = picture.card.parts.filter(p => p.k !== 'hit' || (held && picture.hits.get(p.n) !== header))
  const now: TipOut = { ...tipFor, card: picture.card }
  if (held) {
    now.held = true
    const opened = [...document.querySelectorAll<HTMLElement>('[data-keyword-tip]')]
    if (opened.some(k => k.style.visibility === 'hidden')) return
    now.words = opened.flatMap((k, i) => {
      const from = keywordStack.value[i]?.from.getBoundingClientRect()
      return from ? [{ r: [from.left - at.left, from.top - at.top, from.width, from.height].map(Math.round), card: looked(whole(k).card), foot: Math.round(k.querySelector('footer')?.getBoundingClientRect().height ?? 0) }] : []
    })
  }
  const shown = gameTip.value?.content
  if (shown?.kind === 'lookup' && shown.model.level) now.level = [shown.model.level.at, shown.model.level.min, shown.model.level.max]
  if (JSON.stringify(now) !== JSON.stringify(tipOut.value)) tipOut.value = now
}
onUnmounted(() => { letGo(); tips.disconnect() })
/** As wide as it came out, too. */
function whole (el: HTMLElement) {
  const { picture, hits } = pictureOf(el)
  picture.w = Math.round(el.getBoundingClientRect().width * 10) / 10
  return { card: picture, hits }
}
const looked = (card: CardPicture) => ({ ...card, parts: card.parts.filter(p => p.k !== 'hit') })

// ---- A right-click menu opened from a card ----

// The app draws it at the mouse. Here it is laid out aside.
const menuHost = shallowRef<string | null>(null)
const menuOut = shallowRef<{ id: string, card: CardPicture } | null>(null)
let menuHits = new Map<number, HTMLElement>()
// The card something is being done in just now: a menu that opens is its.
let acting: string | null = null
function doing (id: string, what: () => void) {
  acting = id
  try { what(); settleMenuOffer() } finally { acting = null }
}
watch(menuState, (m) => {
  if (m && menuRefreshing) return
  menuHost.value = m ? acting : null
  document.body.toggleAttribute('data-app-menu', menuHost.value != null)
}, { flush: 'sync' })
let menuDue = false
const menuSoon = () => { if (!menuDue) { menuDue = true; queueMicrotask(lookAtMenu) } }
const menus = new MutationObserver(menuSoon)
function lookAtMenu () {
  menuDue = false
  const el = menuHost.value != null ? document.querySelector<HTMLElement>('[data-layer-menu]') : null
  if (!el) { menuOut.value = null; menuHits = new Map(); return }
  const { card, hits } = whole(el)
  menuHits = hits
  const now = { id: menuHost.value!, card }
  if (JSON.stringify(now) !== JSON.stringify(menuOut.value)) menuOut.value = now
}
watch(menuHost, (id) => {
  menus.disconnect()
  if (id != null) menus.observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true })
  nextTick(lookAtMenu).catch(() => {})
}, { flush: 'post' })
onUnmounted(() => { menus.disconnect(); if (menuHost.value != null) closeMenu(); document.body.removeAttribute('data-app-menu') })

/** What is at this place of a card, for a click that needn't be on one of its hits. */
function partAt (el: Element, x: number, y: number): Element {
  for (const child of [...el.children].reverse()) {
    const style = getComputedStyle(child)
    if (style.display === 'none' || style.visibility === 'hidden') continue
    // All of it has none here: only one of its own counts.
    if (style.pointerEvents === 'none' && getComputedStyle(el).pointerEvents !== 'none') continue
    const r = child.getBoundingClientRect()
    const on = x >= r.left && x < r.right && y >= r.top && y < r.bottom
    if (!on && (style.overflow !== 'visible' || !child.childElementCount)) continue
    const deeper = partAt(child, x, y)
    if (on || deeper !== child) return deeper
  }
  return el
}

// The last word on a held card that got here: what was sent before it is old.
const heldHeard = shallowRef(0)
const all = computed(() => JSON.stringify({
  // The toolbar's own pop-up over there picks them too.
  look: { art: uiArt.value, size: uiSize.value },
  kept: kept.value,
  tip: tipOut.value,
  menu: menuOut.value,
  // The app keeps the pins; these are the ones from before it did.
  pins: JSON.stringify(pins.value),
  pinScale: pinScale.value * uiSize.value / 100,
  icons: dockEntries.value.map(said),
  problems: [...(hotkeys.summary.value ? [{ key: HOTKEY_PROBLEMS, text: hotkeys.summary.value }] : []), ...[...healthProblems].map(([key, text]) => ({ key, text }))],
  every: every.value,
  heldHeard: heldHeard.value
}))
function send () { Host.sendEvent({ name: 'OVERLAY->MAIN::woke-dock', payload: JSON.parse(all.value) }) }
watch(all, send, { flush: 'post' })

// ---- The cards ----

const row = computed(() => dockConfig())
const ROW = 'calc(34px * var(--w-ui-scale, 1))'
const SlotOut = defineComponent({
  props: { entry: { type: Object as PropType<DockEntry>, required: true } },
  setup (p) { return () => p.entry.slots.card?.() ?? null }
})
const root = shallowRef<HTMLElement | null>(null)
let due = false
function measure () {
  due = false
  if (under && !under.el.isConnected) pointAt(null)
  hoverLooks()
  // Off screen a lazy picture never loads, and its stand-in never comes.
  for (const img of root.value?.querySelectorAll<HTMLImageElement>('img[loading="lazy"]') ?? []) img.loading = 'eager'
  for (const el of root.value?.querySelectorAll<HTMLElement>('[data-native-card]') ?? []) {
    const id = el.dataset.nativeCard!
    const { picture, hits: found } = pictureOf(el)
    // How wide it came out, where that wasn't given.
    if (el.dataset.nativePin != null) picture.w = Math.round(el.getBoundingClientRect().width * 10) / 10
    hits.set(id, found)
    if (JSON.stringify(picture) !== JSON.stringify(pictures.get(id))) pictures.set(id, picture)
  }
}
// Once for all changes of one turn; a timer would wait on a page off screen.
const soon = () => { if (!due) { due = true; queueMicrotask(measure) } }
const changes = new MutationObserver(soon)
onMounted(() => {
  changes.observe(root.value!, { subtree: true, childList: true, attributes: true, characterData: true })
  root.value!.addEventListener('load', soon, true)
  document.fonts.addEventListener('loadingdone', soon)
  send()
})
onUnmounted(() => {
  changes.disconnect()
  document.fonts.removeEventListener('loadingdone', soon)
  for (const id of [...open.keys()]) setOpen(id, false)
})

// ---- What the app says ----

interface Heard { id?: string, do: string, arg?: string, on?: boolean, key?: string, n?: number, at?: number[] }
/** A part the app has a number of: in the card, or in what lies over it. */
const partOf = (id: string, n: string | undefined) => n ? hits.get(id)?.get(Number(n)) ?? menuHits.get(Number(n)) ?? tipHits.get(Number(n)) : undefined
function heard ({ id, do: act, arg, on, key, n, at }: Heard) {
  if (act === 'tick') { runClocks(); return }
  // The app started its part again: everything once more.
  if (act === 'all') { send(); return }
  if (act === 'note-undo') { undoToast(Number(arg)); return }
  if (act === 'menu-shut') { if (menuHost.value != null) closeMenu(); return }
  // Held over a tooltip, as in the game. The page off screen hears no keys.
  if (act === 'alt') { document.body.dispatchEvent(new KeyboardEvent(on ? 'keydown' : 'keyup', { key: 'Alt', code: 'AltLeft', altKey: on, bubbles: true, cancelable: true })); return }
  if (act === 'held' && n != null) heldHeard.value = n
  if (!id) return
  const own = nativeActs.get(`${id}:${act}`)
  if (own) { own(arg ?? ''); return }
  const e = byId(id)
  if (!e) return
  const p = e.props
  switch (act) {
    case 'open':
      if (on === true && arg === 'pin') pinned.add(id)
      else pinned.delete(id)
      setOpen(id, on === true)
      break
    case 'held': e.pinned = arg === 'click' || arg === 'key' ? arg : null; break
    case 'menu': (p.menu?.[Number(arg)] ?? p.menu?.find(a => a.label === arg))?.action(); break
    case 'steady': p.steady?.menu?.[Number(arg)]?.action(); break
    case 'head': p.headAction?.action(); break
    case 'game-click': p.gameClick?.(); break
    case 'activate': e.onClick(); break
    case 'wheel': p.wheel?.(Number(arg) > 0 ? 1 : -1); break
    case 'click': {
      const el = partOf(id, arg)
      if (el && isTextBox(el)) el.focus()
      doing(id, () => {
        // What closes on a press elsewhere (a chart's picked point) hears only presses.
        document.dispatchEvent(Object.defineProperty(new PointerEvent('pointerdown'), 'target', { value: el ?? document.body }))
        el?.click()
      })
      // A box that opens takes the keyboard a turn later, and that changes nothing the page would hear of.
      nextTick().then(() => nextTick()).then(measure).catch(() => {})
      break
    }
    case 'hover': {
      const el = partOf(id, arg)
      // Off a word: its own tooltip goes, the one it is in stays.
      if (tipPinned.value && !el?.matches('[data-keyword]')) { closeUnheld(); break }
      if (el) pointAt({ id, n: Number(arg), el })
      else if (under?.id === id) pointAt(null)
      break
    }
    // `at`: how far along and down that part, of 1.
    case 'move': {
      const el = partOf(id, arg)
      if (!el || !at || under?.el !== el) break
      const r = el.getBoundingClientRect()
      el.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: r.left + at[0] * r.width, clientY: r.top + at[1] * r.height }))
      break
    }
    // The mouse is `at` this place of the screen, and there on the card.
    case 'right': {
      const card = root.value?.querySelector(`[data-native-card="${id}"]`)
      if (!card || !at) return
      const r = card.getBoundingClientRect()
      const [x, y] = at.slice(2)
      const el = partAt(card, r.left + x, r.top + y)
      doing(id, () => { el.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, button: 2, clientX: at[0] / devicePixelRatio, clientY: at[1] / devicePixelRatio })) })
      break
    }
    case 'level': partOf(id, arg)?.dispatchEvent(new WheelEvent('wheel', { bubbles: true, cancelable: true, deltaY: key === '1' ? 100 : -100 })); break
    case 'type': case 'press': case 'blur': typed(id, act, Number(arg), key ?? ''); break
    case 'close': {
      const m = e.messages.find(m => (m.key ?? MAIN_KEY) === key)
      if (!m) return
      e.closed = [...e.closed, { key: m.key, text: m.text }].slice(-20)
      e.messages = e.messages.filter(x => x !== m)
    }
  }
}
// A box typed in over there: the same as typing here.
function typed (id: string, act: string, box: number, what: string) {
  const el = hits.get(id)?.get(box)
  if (!el || !isTextBox(el)) return
  if (act === 'type') {
    el.value = what
    el.dispatchEvent(new Event('input', { bubbles: true }))
  } else if (act === 'press') {
    el.dispatchEvent(new KeyboardEvent('keydown', { key: what, code: what, bubbles: true, cancelable: true }))
  } else {
    // A page nobody looks at says nothing when a box loses the keyboard.
    let said = false
    el.addEventListener('blur', () => { said = true }, { once: true })
    el.blur()
    if (!said) el.dispatchEvent(new FocusEvent('blur'))
  }
  nextTick(measure).catch(() => {})
}
// What the toolbar over there can't do itself.
const RAIL_ACTS: Record<string, (arg: string) => void> = {
  'search': (query) => { searchRequest.value = { query } },
  'search-typed': (query) => { searchRequest.value = { query, typed: true } },
  'key-peek': (id) => {
    const w = wm.widgets.value.find(w => w.wmId === Number(id))
    if (w) peekKey(w as unknown as Parameters<typeof peekKey>[0])
  },
  'art': (id) => { uiArt.value = WOKE_LOOKS.find(l => l.id === id)?.id ?? uiArt.value },
  // Its key is the app's: a build or strategy on the game's tree stops here too.
  'panels-hidden': (on) => { panelsHidden.value = on === '1' },
  'ui-size': (size) => { uiSize.value = clampUiSize(Number(size)) },
  // What the app's Ctrl+Space asks of a tool that is still the page's.
  'open-saved': (arg) => { savedOpenRequest.value = { ...JSON.parse(arg) as { tool: string, id: string }, at: Date.now() } },
  'market': (name) => { marketSearchRequest.value = name },
  'report': () => { openReportDialog() },
  'updates': () => { runUpdateCheck().catch(() => {}) },
  'craft': (arg) => { craftByName(JSON.parse(arg) as Parameters<typeof craftByName>[0]).catch(() => {}) }
}
async function craftByName ({ ns, name, x, y }: { ns: BaseType['namespace'], name: string, x: number, y: number }) {
  const info = ITEM_BY_REF(ns, name)?.[0]
  const { entryText, openCraft } = await import('../craft/open')
  const text = info && await entryText(info)
  if (text) openCraft(text, { x, y })
  else toast(`Craft can't open ${name}`)
}
for (const [act, run] of Object.entries(RAIL_ACTS)) nativeActs.set(`rail:${act}`, run)
onUnmounted(() => { for (const act of Object.keys(RAIL_ACTS)) nativeActs.delete(`rail:${act}`) })
const ear = Host.onEvent('MAIN->OVERLAY::woke-dock', heard)
onUnmounted(() => { ear.abort() })
</script>

<template>
  <!-- Where the app draws the row, for a note of the page to stand above it (ui/layer.ts). -->
  <div v-if="!pageDock" data-dock-row :class="$style.row" :style="{ top: `min(${row.y}%, calc(100% - ${ROW}))`, height: ROW }" aria-hidden="true" />
  <!-- Off to the side: laid out, never seen. -->
  <div ref="root" :class="$style.cards" class="w-surface" style="line-height: inherit" data-w-window aria-hidden="true">
    <div v-for="h in pinHosts" :key="`pin:${h.id}`" :class="$style.pin">
      <div v-for="[id, e] in h.cards" :key="e.key" :data-native-card="id" data-native-pin :class="$style.card"><SlotOut :entry="e" /></div>
    </div>
    <div v-for="[id, e] in single" :key="e.key" :data-native-card="id" :class="$style.card" :style="{ width: `${widthOf(e) - 12}px` }">
      <SlotOut :entry="e" />
    </div>
  </div>
</template>

<style module>
.row { position: fixed; left: 0; width: 1px; visibility: hidden; pointer-events: none; }
.cards { position: fixed; left: -4000px; top: 0; pointer-events: none; }
/* What the frame leaves a pin: 11 px each side, and its line. */
.pin { display: flex; flex-direction: column; width: max-content; min-width: calc(12rem - 24px); max-width: calc(40rem - 24px); }
/* flow-root: a first line's margin counts as the card's own height, as in its pop-up. */
.card { display: flow-root; color: var(--w-fg); font-size: var(--w-fs-md); }
/* Under a held one the app writes the line, as under all its own. */
:global(body[data-app-held]:has([data-app-hover]) :is([data-tip="pin-hint"], [data-tip="menu-hint"])) { display: none; }
/* The game has the keyboard: no Alt gets here. */
:global(body[data-app-playing]:has([data-app-hover]) [data-tip="pin-hint"]) { display: none; }
/* Laid out at once and whole, for the app to draw. */
:global(body[data-app-menu] [data-layer-back]) { display: none; }
:global(body[data-app-menu] [data-layer-menu]) { left: -4000px !important; top: 0 !important; max-height: none !important; overflow: visible !important; animation: none !important; opacity: 1 !important; transition: none !important; }
/* The app draws at once what was laid out: nothing halfway. */
.cards * { transition: none !important; animation: none !important; }
</style>
