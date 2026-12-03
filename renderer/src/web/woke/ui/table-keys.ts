// The same keys in every table and list (pick A, WOKEPOET-917):
//   /            the table's filter box (a table without one shows one)
//   ↑ ↓          move the row selection; Enter does what a click on the row does
//   Shift ← →    step the time window, where the table has one
//   Esc          leave the filter box (the keys work again)
// Put v-table-keys on the element holding the table, its filter box and its
// time picker (data-time-window on the WSegmented). <WTableKeys> is the hint
// line. Keys count only while the overlay has focus, the table is on screen,
// focus is in the table (or nowhere, right after a click in it), and no text
// field has focus. One window listener for every table, added with the first.
import { nextTick, shallowRef } from 'vue'
import type { Directive } from 'vue'

export type TableKeyAction = 'search' | 'up' | 'down' | 'open' | 'earlier' | 'later' | 'leave' | 'first'

type KeyLike = Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey' | 'defaultPrevented'>

// What a key does in a table, or null. `typing`: a text field has focus.
// Exported for tests.
export function tableKeyAction (e: KeyLike, typing: boolean): TableKeyAction | null {
  if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey) return null
  if (typing) {
    if (e.shiftKey) return null
    return e.key === 'Escape' ? 'leave' : e.key === 'ArrowDown' ? 'first' : null
  }
  // On German, French or Nordic layouts "/" takes Shift.
  if (e.key === '/') return 'search'
  if (e.shiftKey) {
    return e.key === 'ArrowLeft' ? 'earlier' : e.key === 'ArrowRight' ? 'later' : null
  }
  switch (e.key) {
    case 'ArrowDown': return 'down'
    case 'ArrowUp': return 'up'
    case 'Enter': return 'open'
    default: return null
  }
}

// The row after a move: from no selection, ↓ and ↑ both start at the top.
export function stepRow (at: number, count: number, dir: 1 | -1): number {
  if (count <= 0) return -1
  if (at < 0 || at >= count) return 0
  return Math.min(count - 1, Math.max(0, at + dir))
}

// The time window option after a step, or -1 at either end (it doesn't wrap:
// Shift + → on 7d mustn't jump back to 3h).
export function stepOption (at: number, count: number, dir: 1 | -1): number {
  const next = at + dir
  return at < 0 || next < 0 || next >= count ? -1 : next
}

// Which table a key is for: the one holding the focus; with focus nowhere
// (the page itself, after a click on something that can't take focus), the
// table that last click was in. `last` is null when the last click was
// anywhere else, so another window's keys are never taken.
export function pickTable<T extends { contains: (n: Node | null) => boolean }> (
  target: Node | null, nowhere: boolean, tables: T[], last: T | null, shown: (t: T) => boolean
): T | null {
  const holding = tables.filter(t => t.contains(target))
  // Nested tables: the innermost.
  if (holding.length) return holding.find(t => !holding.some(o => o !== t && t.contains(o as unknown as Node))) ?? holding[0]
  if (!nowhere) return null
  return last && tables.includes(last) && shown(last) ? last : null
}

// ---- DOM ----

const ROWS = '.w-row:not(.w-row--head), tr[tabindex], [data-table-row]'
const SEL = 'data-table-sel'
const tables = new Set<HTMLElement>()
let last: HTMLElement | null = null

function typingIn (el: Element | null): boolean {
  const t = el as HTMLElement | null
  return !!t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable)
}
function shown (el: HTMLElement) { return el.isConnected && el.offsetParent !== null }
function own (table: HTMLElement, el: Element) { return el.closest('[data-table-keys]') === table }

function rowsOf (table: HTMLElement): HTMLElement[] {
  return [...table.querySelectorAll<HTMLElement>(ROWS)].filter(r => r.offsetParent !== null && own(table, r))
}
function selectRow (table: HTMLElement, row: HTMLElement) {
  for (const r of table.querySelectorAll(`[${SEL}]`)) r.removeAttribute(SEL)
  row.setAttribute(SEL, '')
  if (row.tabIndex < 0 && !row.hasAttribute('tabindex')) row.tabIndex = -1
  row.focus({ preventScroll: true })
  row.scrollIntoView({ block: 'nearest' })
}
function searchOf (table: HTMLElement): HTMLInputElement | null {
  return [...table.querySelectorAll<HTMLInputElement>('input[type=search]')].find(i => own(table, i)) ?? null
}
function timeOf (table: HTMLElement): HTMLButtonElement[] {
  const seg = [...table.querySelectorAll<HTMLElement>('[data-time-window]')].find(s => own(table, s) && s.offsetParent !== null)
  return seg ? [...seg.querySelectorAll<HTMLButtonElement>('button')] : []
}

function run (table: HTMLElement, what: TableKeyAction, e: KeyboardEvent) {
  const target = e.target as HTMLElement
  if (what === 'leave') {
    // Leaves the box; WField empties it on the same Esc. A list keeps Esc.
    if (target.tagName === 'SELECT') return
    target.blur()
    table.focus({ preventScroll: true })
    return
  }
  if (what === 'search') {
    e.preventDefault()
    // A new filter: the selection starts again at the top.
    for (const r of table.querySelectorAll(`[${SEL}]`)) r.removeAttribute(SEL)
    const box = searchOf(table)
    if (box) { box.focus(); box.select(); return }
    // No box yet: the table shows one (useTableSearch).
    table.dispatchEvent(new CustomEvent('table-search'))
    nextTick(() => searchOf(table)?.focus()).catch(() => {})
    return
  }
  if (what === 'earlier' || what === 'later') {
    const opts = timeOf(table)
    const next = stepOption(opts.findIndex(b => b.getAttribute('aria-pressed') === 'true'), opts.length, what === 'later' ? 1 : -1)
    if (!opts.length) return
    e.preventDefault()
    if (next >= 0) opts[next].click()
    return
  }
  const rows = rowsOf(table)
  const at = rows.findIndex(r => r === document.activeElement || r.hasAttribute(SEL))
  if (what === 'open') {
    // A focused button or link clicks itself on Enter; a row's own Enter
    // (lineKeys: edit the price) has run already and stopped it.
    if (at < 0 || target.tagName === 'BUTTON' || target.tagName === 'A' || (target !== rows[at] && target !== table && target !== document.body)) return
    e.preventDefault()
    rows[at].click()
    return
  }
  if (what === 'first') {
    if (!rows.length || (target as HTMLInputElement).type === 'number') return
    e.preventDefault()
    selectRow(table, rows[0])
    return
  }
  const next = stepRow(at, rows.length, what === 'down' ? 1 : -1)
  if (next < 0) return
  e.preventDefault()
  selectRow(table, rows[next])
}

function handle (e: KeyboardEvent, table: HTMLElement | null) {
  if (!table || !document.hasFocus() || !shown(table)) return
  const what = tableKeyAction(e, typingIn(e.target as Element))
  if (!what) return
  run(table, what, e)
  // Taken here: WPanel's older keys for the whole window don't run as well.
  if (e.defaultPrevented) e.stopPropagation()
}
// Keys from inside a table: on the table itself, before its window sees them.
function onTableKey (e: KeyboardEvent) {
  const t = e.currentTarget as HTMLElement
  if (pickTable(e.target as Node, false, [...tables], null, shown) === t) handle(e, t)
}

// Keys with focus nowhere: the table the last click was in, if any.
function onKey (e: KeyboardEvent) {
  const t = e.target as HTMLElement | null
  if (t && t !== document.body && t !== document.documentElement) return
  handle(e, pickTable(null, true, [...tables], last, shown))
}
function onPointer (e: PointerEvent) {
  const t = e.target as Element | null
  last = [...tables].filter(tb => tb.contains(t)).find(tb => t?.closest('[data-table-keys]') === tb) ?? null
  // A press outside that takes no focus (a title bar, a tab, another window's
  // chip) would leave it in the table, and the keys with it: let it go.
  const active = document.activeElement as HTMLElement | null
  if (!last && active && active.closest('[data-table-keys]')) active.blur()
  // The clicked row is where the arrows go on from.
  const row = last && t?.closest<HTMLElement>(ROWS)
  if (last && row && own(last, row)) {
    for (const r of last.querySelectorAll(`[${SEL}]`)) r.removeAttribute(SEL)
    row.setAttribute(SEL, '')
  }
}

export const vTableKeys: Directive<HTMLElement> = {
  mounted (el) {
    el.setAttribute('data-table-keys', '')
    // A click on a plain row focuses the table, so the keys come from in it.
    if (!el.hasAttribute('tabindex')) el.tabIndex = -1
    el.addEventListener('keydown', onTableKey)
    if (!tables.size) {
      window.addEventListener('keydown', onKey)
      window.addEventListener('pointerdown', onPointer, true)
    }
    tables.add(el)
  },
  unmounted (el) {
    el.removeEventListener('keydown', onTableKey)
    tables.delete(el)
    if (last === el) last = null
    if (!tables.size) {
      window.removeEventListener('keydown', onKey)
      window.removeEventListener('pointerdown', onPointer, true)
    }
  }
}

// For a table without a filter box: "/" shows one. Bind `onAsk` to the
// table's @table-search and show the box while `open` or `query` is set.
export function useTableSearch () {
  const query = shallowRef('')
  const open = shallowRef(false)
  return {
    query,
    open,
    onAsk () { open.value = true },
    // Text in any of the row's words, any case.
    matches (text: string) { return matchesQuery(text, query.value) }
  }
}

export function matchesQuery (text: string, query: string): boolean {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean)
  if (!words.length) return true
  const t = text.toLowerCase()
  return words.every(w => t.includes(w))
}
