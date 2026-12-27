// Overlay-wide layer for the shared right-click menu and the done/undo
// notes. Both render in OverlayLayer.vue, mounted once.
import { shallowRef } from 'vue'

export type MenuEntry =
  | {
    label: string
    action: () => void
    icon?: string // Font Awesome class, for UI actions (P18)
    gameIcon?: string // image URL, for game things
    keys?: string // shown as a key cap, e.g. "Ctrl + C" (P8)
    danger?: boolean
    disabled?: boolean
    labelStyle?: Record<string, string> // draws the label as what it stands for
    wrap?: boolean // a long label wraps instead of being cut (a passive's effect)
    checked?: boolean // an on/off line: a ✓ column, then its icon or art if it has one
    title?: string // what the line does, on hover
    value?: string // a number it sets, in a box at the right ("965"), not in the label
    note?: string // a few dim words after the label ("empty prefix")
  }
  // With a heading: a small title over the lines that follow it, with its own
  // icon (menu-icons.ts picks one from the words when none is given).
  | { separator: true, heading?: string, headingIcon?: string }
  // One choice with several states, as a switch: every state shows, the
  // current one lit. A click keeps the menu open.
  | { switch: true, options: MenuSwitchOption[] }

export interface MenuSwitchOption {
  label: string
  icon?: string
  img?: string // game art (a currency's orb) before the label
  on: boolean
  action: () => void
  title?: string
}

// The item a menu is about: its name, art and price at the top, then a strip of
// big icon buttons for what any item can do (item-menu.ts).
export interface MenuItemAction {
  label: string
  icon: string // Font Awesome class
  action: () => void
  title?: string // the longer name, on hover
  keys?: string // a key that does the same, shown under the hover's title
  disabled?: boolean
}
export interface MenuItemHead {
  name: string
  nameClass?: string // w-rarity-*
  art?: string | null
  price?: string
  actions: MenuItemAction[]
}

// `frame`: opened from the app's frame (Settings, the rail, the dock), so it
// wears the app colours (app-colors.ts) instead of the theme.
// anchor: the panel (widget) right-clicked in; the menu closes once it is gone
// or hidden (the price check dismissed under the open menu). Its panel, not
// the element itself: a hover tip under the menu may hide while it is open.
export interface MenuState { items: MenuEntry[], x: number, y: number, item?: MenuItemHead, frame?: boolean, anchor?: Element | null, choice?: boolean }

// A right-click on an item (v-item-tip) offers that item to whichever menu the
// same click opens, so screens with their own row menu get the item strip too.
let offered: { event: Event, head: () => MenuItemHead | null } | null = null
export function offerMenuItem (e: Event, head: () => MenuItemHead | null) {
  offered = { event: e, head }
}
function offeredItem (at: unknown): MenuItemHead | undefined {
  if (!offered || offered.event !== at) return undefined
  return offered.head() ?? undefined
}

// A right-click on a price (WPrice) adds the price unit switch to whichever
// menu the same click opens, or opens one with just the switch.
let priceOffer: { event: Event, entries: () => MenuEntry[] } | null = null
let lastMenuEvent: unknown = null
// Not prevented here: the panel's own menu (Widget.vue) still opens and gets the switch.
export function offerMenuEntries (e: MouseEvent, entries: () => MenuEntry[]) {
  priceOffer = { event: e, entries }
  // After every handler on the way up has had the click: no menu opened, so its
  // own, unless a handler took the right-click for itself (Craft lets go of an orb).
  settle = () => {
    if (priceOffer?.event === e && lastMenuEvent !== e && !e.defaultPrevented) openMenu(e, [])
    if (priceOffer?.event === e) priceOffer = null
  }
  setTimeout(settle, 0)
}
let settle: (() => void) | null = null
// At once, for a click the page made itself (dock/NativeDock.vue): every
// handler has had that, and off screen a timer takes up to a second.
export function settleMenuOffer () { settle?.() }
// The price unit switch's lines, set at startup (price-unit-menu.ts), so a
// price (WPrice) needn't load the config to offer it.
let priceMenu: (() => MenuEntry[]) | null = null
export function setPriceMenu (fn: () => MenuEntry[]) { priceMenu = fn }
export function offerPriceMenu (e: MouseEvent) {
  if (priceMenu) offerMenuEntries(e, priceMenu)
}
function offeredEntries (at: unknown, items: MenuEntry[]): MenuEntry[] {
  if (!priceOffer || priceOffer.event !== at) return items
  const extra = priceOffer.entries()
  priceOffer = null
  return items.length ? [...items, ...extra] : extra
}

export const menuState = shallowRef<MenuState | null>(null)

// Open at the mouse (or a point). Destructive items go last, after a separator.
// from: what a point-opened menu belongs to (a follow-up menu from a row's menu).
// choice: a dropdown's list, so it opens on the picked line and Space picks too.
export function openMenu (at: MouseEvent | { x: number, y: number, from?: Element | null, choice?: boolean }, items: MenuEntry[], item?: MenuItemHead) {
  lastMenuEvent = at
  items = offeredEntries(at, items)
  const head = item ?? offeredItem(at)
  if (!items.length && !head) return
  const x = 'clientX' in at ? at.clientX : at.x
  const y = 'clientY' in at ? at.clientY : at.y
  if ('preventDefault' in at) at.preventDefault()
  const target = 'target' in at && at.target instanceof Element ? at.target : ('from' in at ? at.from ?? null : null)
  const frame = Boolean(target?.closest('[data-w-settings], [data-woke-frame]'))
  menuState.value = { items, x, y, item: head, frame, anchor: target?.closest('[id^="widget-"]') ?? null, choice: 'choice' in at && at.choice }
}
export function closeMenu () { menuState.value = null }
// Redraws the open menu after a switch changed its options in place.
export let menuRefreshing = false
export function refreshMenu () {
  if (!menuState.value) return
  // Same menu, new state: OverlayLayer keeps its highlight, focus and place.
  menuRefreshing = true
  menuState.value = { ...menuState.value }
}
export function menuRefreshed () { menuRefreshing = false }

export interface Toast {
  id: number
  text: string
  undo?: () => void
  // Undo only by its button, never Ctrl+Z: for steps too big to take back by
  // a stray key press (a whole NeverSink version).
  clickOnly?: boolean
  // Where it wants to be, in screen pixels: centred on x, with its top at y. The
  // note fits itself to the window once it knows its size (see ToastRow).
  x: number
  y: number
  // A dock icon's (or the icon row's) top and bottom: the note stands above it if there's room,
  // else hangs below it.
  beside?: { top: number, bottom: number }
  // Takes the mouse while it's over it, so Undo can be clicked in game.
  clickable: boolean
  since: number
  until: number
  // The dock icon it belongs to: the native app shows it there while the page is off screen.
  icon?: string
}

export const toasts = shallowRef<Toast[]>([])
let nextId = 1

// Short note after an action, with Undo when given (P9: no "are you sure").
// Shown at the bottom of `anchor` (usually the panel), else the screen; 5 s.
// `dock`: from a dock icon's menu, while you may be playing. Sits clear of the
// row, so nothing moves under it, and Undo can be clicked.
// `center`: high in the middle of the screen, above your character.
export function toast (text: string, opts: { undo?: () => void, anchor?: Element | null, ms?: number, dock?: boolean, clickOnly?: boolean, center?: boolean } = {}) {
  const box = opts.anchor?.getBoundingClientRect()
  // A hidden panel has no size: its corner would put the note off screen.
  const r = box && box.width > 0 && box.height > 0 ? box : undefined
  // At the bottom of the screen, a note stands above an icon row kept there.
  const row = r || opts.center ? undefined : window.document?.querySelector('[data-dock-row]')?.getBoundingClientRect()
  const over = row && row.height > 0 && row.bottom > window.innerHeight - 140 ? row : undefined
  const of = opts.anchor?.closest<HTMLElement>('[data-dock], [data-native-card]')?.dataset
  const ms = opts.ms ?? 5000
  const t: Toast = {
    id: nextId++,
    text,
    undo: opts.undo,
    clickOnly: opts.clickOnly,
    x: r ? r.left + r.width / 2 : window.innerWidth / 2,
    y: r ? r.bottom - 10 : opts.center ? Math.round(window.innerHeight * 0.3) : window.innerHeight - 80,
    beside: r && opts.dock ? { top: r.top, bottom: r.bottom } : over && { top: over.top, bottom: over.bottom },
    clickable: opts.dock === true && opts.undo != null,
    since: Date.now(),
    until: Date.now() + ms,
    icon: of?.dock ?? of?.nativeCard
  }
  toasts.value = [...toasts.value.filter(o => Math.abs(o.y - t.y) > 4 || Math.abs(o.x - t.x) > 4), t]
  setTimeout(() => dismissToast(t.id), ms)
  return t.id
}

export function dismissToast (id: number) {
  toasts.value = toasts.value.filter(t => t.id !== id)
}

// After jumping through history, an older note's Undo would put back old settings.
export function clearUndoToasts () {
  toasts.value = toasts.value.filter(t => !t.undo)
}

export function hasUndoToast (): boolean {
  return toasts.value.some(t => t.undo && !t.clickOnly)
}

export function undoToast (id?: number) {
  const t = id != null ? toasts.value.find(o => o.id === id) : [...toasts.value].reverse().find(o => o.undo && !o.clickOnly)
  if (!t?.undo) return false
  t.undo()
  dismissToast(t.id)
  return true
}
