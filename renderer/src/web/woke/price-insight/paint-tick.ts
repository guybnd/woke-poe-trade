// Paint to tick (WOKEPOET-1039): hold the button on a price check mod row and
// sweep up or down; every row between the first and the one under the mouse
// glows with what it will become, and letting go applies it to all of them.
// Nothing changes during the sweep, so a line turning into a row with boxes
// never moves the rest under the mouse. A press and release on one row is the
// row's own click, as before.
//
// Rows are found by their data-stat-row index (FiltersBlock); the sweep's value
// is the opposite of the first row's: starting on a ticked row unticks. Letting
// go clicks each row that isn't that yet, as a click on it would.

import { onUnmounted, type Ref } from 'vue'
import type { StatFilter } from '@/web/price-check/filters/interfaces'

export const SWEPT = 'w-paint-swept'
const ROW = '[data-stat-row]'
// Presses on these keep their own meaning: typing, the tier toggle, chips.
const OWN = 'input, select, textarea, .w-poe-tier-open, [data-catalyst-tag], [data-clear-nums], .w-poe-chip, .w-poe-qtag'

/** The rows a sweep covers: from the first to the current, in list order. */
export function sweptRange<T> (order: T[], from: T, to: T): T[] {
  const a = order.indexOf(from)
  const b = order.indexOf(to)
  if (a < 0 || b < 0) return []
  return order.slice(Math.min(a, b), Math.max(a, b) + 1)
}

/** Whether a row can be painted: a stat filter that isn't a mod taken off
 *  (FiltersBlock leaves out hybrid lines and open totals before this). */
export function paintable (f: StatFilter | undefined): f is StatFilter {
  return !!f && !f.removedMod
}

export function usePaintTick (root: Ref<HTMLElement | null>, filterOf: (i: number) => StatFilter | undefined) {
  let from: HTMLElement | null = null
  let to: HTMLElement | null = null
  let value = true
  let swallowClick = false

  const rows = () => [...(root.value?.querySelectorAll<HTMLElement>(ROW) ?? [])]
  const filterAt = (el: HTMLElement) => filterOf(Number(el.dataset.statRow))

  function mark () {
    const all = rows()
    const on = new Set(from && to ? sweptRange(all, from, to) : [])
    for (const el of all) {
      const swept = on.size > 1 && on.has(el) && paintable(filterAt(el))
      el.classList.toggle(SWEPT, swept)
      if (swept) el.dataset.paintTo = value ? 'on' : 'off'
      else delete el.dataset.paintTo
    }
  }

  function down (e: MouseEvent) {
    if (e.button !== 0 || e.ctrlKey || e.altKey || e.shiftKey || e.metaKey) return
    const t = e.target as Element | null
    if (!t || t.closest(OWN)) return
    const row = t.closest<HTMLElement>(ROW)
    const f = row ? filterAt(row) : undefined
    if (!row || !paintable(f)) return
    // No text selection while sweeping; the row's click still comes.
    e.preventDefault()
    from = to = row
    value = f.disabled
    window.addEventListener('mouseup', up, true)
  }

  function over (e: MouseEvent) {
    if (!from || !(e.buttons & 1)) return
    const row = (e.target as Element | null)?.closest<HTMLElement>(ROW)
    if (!row || row === to || !root.value?.contains(row)) return
    to = row
    mark()
  }

  function up () {
    window.removeEventListener('mouseup', up, true)
    const all = rows()
    const range = from && to && from !== to ? sweptRange(all, from, to) : []
    from = to = null
    mark()
    if (range.length < 2) return
    // Each row as its own click would: a total, a group or a split keeps its rules.
    for (const el of range) {
      const f = filterAt(el)
      if (!paintable(f) || f.disabled === !value) continue
      const toggle = el.classList.contains('w-poe-line') ? el : el.querySelector<HTMLElement>('.w-pc-check')
      // detail 1: a row's toggle ignores clicks that no pointer made (Enter on a button).
      toggle?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail: 1 }))
    }
    // The release may land back on a row: its click would undo that row.
    swallowClick = true
    setTimeout(() => { swallowClick = false }, 0)
  }

  function click (e: MouseEvent) {
    if (!swallowClick) return
    swallowClick = false
    e.stopPropagation()
    e.preventDefault()
  }

  onUnmounted(() => { window.removeEventListener('mouseup', up, true) })
  return { down, over, click }
}
