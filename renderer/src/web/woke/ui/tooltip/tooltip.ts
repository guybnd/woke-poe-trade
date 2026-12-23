// The one game-style tooltip, drawn by GameTooltip.vue (mounted once in the
// overlay). Screens use v-item-tip (item-tip.ts) from an item's name; the build
// panel passes its own gems and items.
import { shallowRef } from 'vue'
import { tipZoom } from '../popup-zoom'
import type { PobItem } from '../../pob-builds/widget'
import type { ListingDetail } from '../../price-insight/listing-tip-detail'
import type { SwapResult } from '../../pob-builds/swap-check'
import type { DropSource, TipModel } from './tip-content'

export interface GemTip {
  kind: 'gem'
  name: string
  level?: number | null
  quality?: number | null
  // Where to get it, shown at the bottom.
  note?: string
}

export interface ItemTip {
  kind: 'item'
  item: PobItem
  // A trade listing also has its tiers, rolls and weapon stats.
  listing?: ListingDetail
  // A build's item against the one you wear in its slot, shown under it.
  compare?: { title: string, source?: string, result: SwapResult }
}

// The market strip at the foot of a looked-up item.
export interface TipMarket {
  chaos: number
  // Which variant the price is for, when the caller didn't name one.
  variant?: string
  // Over the 7 days of the graph, as a ratio: 0.12 is +12%.
  change: number | null
  graph: number[]
  // How many the caller holds (a stack, a stash line): the strip adds their value.
  count?: number
  // A name with several prices: shown instead of the one price and its graph.
  range?: { low: number, high: number, count: number }
  // A rolled unique (a jewel) drops unidentified: what those sell for on
  // trade, when any window has looked it up.
  unid?: { chaos: number, listings: number, at?: number }
  // The unid price is the whole price: no poe.ninja strip beside it.
  unidOnly?: boolean
  // A rolled unique with no unid price yet: "depends on the roll", no number.
  varies?: boolean
  // poe.ninja's price looks fake (shared/price-trust.ts): the line saying so.
  doubt?: string
}

// One unique a base can drop as, for a base in a filter's unique tiers.
export interface TipBaseUnique {
  name: string
  chaos: number | null
  grade: 'high' | 'mid' | 'trash' | 'unknown'
  // Says what the price means: "worth it", "trash".
  label: string
  thin: boolean
  // Not a random drop on this base: only from somewhere in particular.
  drop?: DropSource
}

export interface LookupTip {
  kind: 'lookup'
  model: TipModel
  market: TipMarket | null
  uniques?: TipBaseUnique[]
  // A Viscera's effects, one price each, most valuable first.
  effects?: TipEffect[]
}

export interface TipEffect {
  text: string
  chaos: number
  // The effect of the row that was hovered.
  hovered?: boolean
}

// A checked item against the one your build wears there.
export interface SwapTip {
  kind: 'swap'
  title: string
  // Where "Yours" came from: the game, or a PoB set.
  source?: string
  result: SwapResult
}

// A passive tree node, framed as the game frames its kind.
export interface PassiveTip {
  kind: 'passive'
  name: string
  stats: string[]
  frame: 'normal' | 'rare' | 'unique'
  note?: string
}

// A price check mod row's tiers on its item class (price-insight/mod-tip.ts):
// each tier's range and the item level it needs, the row's own lit, and the
// bench craft for the same line.
export interface ModTip {
  kind: 'mod'
  title: string
  // "Prefix · Body Armour"
  sub: string
  // An eldritch implicit's tiers have a name (label) and no item level.
  // text: a line of two numbers ("1–4 to 40–43"); min/max are then averages.
  steps: Array<{ tier: number, min: number, max: number, level?: number, label?: string, text?: string }>
  mine: number
  itemLevel?: number
  // "Raised 70% on this item: 170–193": a catalyst or magnitude implicit.
  raised?: string
  // Why the table is short: the copy's own tier only.
  note?: string
  bench?: { text: string, cost: string, where: string }
}

// One tier of a mod's ladder (TierLadder.vue); weight: its spawn weight, where known.
export type LadderRow = ModTip['steps'][number] & { weight?: number }

export type TipContent = GemTip | ItemTip | LookupTip | SwapTip | PassiveTip | ModTip

// `menu`: a right-click on the hovered row opens the item's menu (item-tip.ts),
// so the tooltip can say so (shared/hints.ts).
// `zoom`: the tooltip's size, that of the window it came from (popup-zoom.ts).
// `el`: the row itself, to tell whether the pointer is still on it (a kept one
// lets go of it: parkTip).
export const tip = shallowRef<{ content: TipContent, anchor: DOMRect, el?: HTMLElement, menu?: boolean, zoom: number } | null>(null)

// Holding Alt pins the tooltip, as the game's Alt "Inspect" does: it stays
// where it is, takes the mouse so its underlined keywords open their own
// tooltips, and hovering other rows leaves it alone. Letting go of Alt, Esc or
// a click outside lets it go (GameTooltip.vue).
export const tipPinned = shallowRef(false)
// Alt is held down: keywords open on hover only then, as in the game's inspect.
export const altHeld = shallowRef(false)

export function pinTip (on: boolean = !tipPinned.value) {
  tipPinned.value = on && tip.value != null
}

export function showTipAt (target: HTMLElement, content: TipContent, opts: { menu?: boolean } = {}) {
  if (tipPinned.value) return
  tip.value = { content, anchor: target.getBoundingClientRect(), el: target, menu: opts.menu, zoom: tipZoom(target) }
}

export function showTip (e: Event, content: TipContent) {
  showTipAt(e.currentTarget as HTMLElement, content)
}

// A tooltip still on its way (item-tip.ts) must not appear after a hide: the
// overlay may have closed, and it would sit over the game.
let cancelPending: ((scrolled: boolean) => void) | null = null
export function onTipHide (fn: (scrolled: boolean) => void) {
  cancelPending = fn
}

// The pointer left its row: a pinned tooltip stays.
export function hideTip () {
  cancelPending?.(false)
  if (tipPinned.value) return
  tip.value = null
}

// Gone whether pinned or not: the overlay closed or lost focus, a drag began.
export function closeTip () {
  tipPinned.value = false
  hideTip()
}

// A scroll moved the page under the tooltip. The hovered row may get it back
// once the scroll stops (item-tip.ts). A pinned one stays: it no longer
// belongs to the row.
export function hideTipOnScroll () {
  cancelPending?.(true)
  if (tipPinned.value) return
  tip.value = null
}

// A poe.ninja row as the price strip shows it: one's price, the change over
// its 7-day line (the last point is the % change over the whole line), and
// how many the caller holds.
export function marketFromRow (
  info: { chaos: number, variant?: string, graph?: Array<number | null> },
  ref: { variant?: string, count?: number }
): TipMarket {
  const graph = (info.graph ?? []).filter((v): v is number => v != null)
  return {
    chaos: info.chaos,
    variant: ref.variant ? undefined : info.variant,
    change: graph.length ? graph[graph.length - 1] / 100 : null,
    graph,
    count: ref.count && ref.count > 1 ? ref.count : undefined
  }
}

// Tooltips dragged off their row while pinned (Alt): each stays where it was
// dropped, over everything, until its X or Esc closes it, while hovering
// other rows goes on opening the live tooltip (GameTooltip.vue draws each).
export type TipEntry = NonNullable<typeof tip.value>
export interface ParkedTip {
  id: number
  entry: TipEntry
  // Where it sits, in its own zoom's pixels, and the zoom it was drawn at.
  at: { left: number, top: number }
  fit: number
  // The pointer that dragged it off, so the new copy goes on following it.
  drag?: { x: number, y: number }
  // A skill's tab it was kept on (TipSections.vue).
  tab?: number
  // Stays up over the game when the overlay closes: click-through, Alt to
  // move or close it (Guy's pick, 20 Dec).
  overGame?: boolean
  // Snapped beside another kept one to compare: that one's id.
  pair?: number
}
const MOST_PARKED = 6
let parkedId = 0
export const parkedTips = shallowRef<ParkedTip[]>([])

export function parkTip (entry: TipEntry, at: ParkedTip['at'], fit: number, drag?: ParkedTip['drag'], tab?: number) {
  const list = [...parkedTips.value, { id: ++parkedId, entry: { ...entry, el: undefined }, at, fit, drag, tab }].slice(-MOST_PARKED)
  // One pushed out by the limit frees its pair.
  const ids = new Set(list.map(p => p.id))
  parkedTips.value = list.map(p => p.pair != null && !ids.has(p.pair) ? { ...p, pair: undefined } : p)
}

export function unparkTip (id?: number) {
  const list = parkedTips.value
  // No id: the newest goes (Esc).
  const gone = id ?? list.at(-1)?.id
  parkedTips.value = list.filter(p => p.id !== gone).map(p => p.pair === gone ? { ...p, pair: undefined } : p)
}

// Moved on its own: it leaves its pair.
export function moveParked (id: number, at: ParkedTip['at']) {
  const was = parkedTips.value.find(p => p.id === id)?.pair
  parkedTips.value = parkedTips.value.map(p => p.id === id ? { ...p, at, drag: undefined, pair: undefined } : p.id === was ? { ...p, pair: undefined } : p)
}

// Bumped when a paired kept tooltip changes size, so both mark their differences again.
export const keptResized = shallowRef(0)

export function setParkedOverGame (id: number, on: boolean) {
  parkedTips.value = parkedTips.value.map(p => p.id === id ? { ...p, overGame: on } : p)
}

// Dropped on another kept one: snapped beside it, the two compare.
export function pairParked (id: number, with_: number, at: ParkedTip['at']) {
  parkedTips.value = parkedTips.value.map(p => {
    if (p.id === id) return { ...p, at, drag: undefined, pair: with_ }
    if (p.id === with_) return { ...p, pair: id }
    // Whatever either was paired with before goes back to standing alone.
    if (p.pair === id || p.pair === with_) return { ...p, pair: undefined }
    return p
  })
}

/** A tooltip's lines that its pair lacks, by their text: what lights up when two
 *  kept tooltips compare. Numbers count, so "+40 to Life" and "+52 to Life" differ. */
export function linesNotIn (mine: string[], theirs: string[]): Set<number> {
  const norm = (t: string) => t.replace(/\s+/g, ' ').trim()
  const have = new Set(theirs.map(norm))
  const out = new Set<number>()
  mine.forEach((t, i) => { if (norm(t) && !have.has(norm(t))) out.add(i) })
  return out
}

// Brought to the front when pressed.
export function raiseParked (id: number) {
  const list = parkedTips.value
  const p = list.find(x => x.id === id)
  if (p && list.at(-1)?.id !== id) parkedTips.value = [...list.filter(x => x.id !== id), p]
}
