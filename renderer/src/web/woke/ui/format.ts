// Shared formatting for data age (P11). One 30 s clock for every panel instead
// of a timer per widget.
import { shallowRef } from 'vue'
import { divineChaos, exaltChaos, inDivines, mixedExalt } from './small-unit'

export const nowMinute = shallowRef(Date.now())
setInterval(() => { nowMinute.value = Date.now() }, 30_000)

// "just now", "4m", "2h", "3d". Reads nowMinute so callers re-render on tick.
export function ago (ts: number | null | undefined): string {
  if (!ts) return ''
  const s = Math.max(0, (nowMinute.value - ts) / 1000)
  if (s < 60) return 'just now'
  if (s < 3600) return `${Math.floor(s / 60)}m`
  if (s < 86400) return `${Math.floor(s / 3600)}h`
  return `${Math.floor(s / 86400)}d`
}

// For a sentence: "just now", "4m ago". (`ago` + " ago" read "just now ago".)
export function agoPhrase (ts: number | null | undefined): string {
  const a = ago(ts)
  return !a || a === 'just now' ? a : `${a} ago`
}

// Written out, for a line on its own: "just now", "4 min ago", "2 h ago", "3 d ago".
export function agoLong (ts: number, now = Date.now()): string {
  const mins = Math.max(0, Math.round((now - ts) / 60_000))
  if (mins < 1) return 'just now'
  if (mins < 60) return `${mins} min ago`
  const h = Math.round(mins / 60)
  return h < 24 ? `${h} h ago` : `${Math.round(h / 24)} d ago`
}

export type Freshness = 'fresh' | 'aging' | 'stale'

// fresh under `freshMin` minutes, stale past `staleMin`.
export function freshness (ts: number | null | undefined, freshMin = 15, staleMin = 120): Freshness {
  if (!ts) return 'stale'
  const m = (nowMinute.value - ts) / 60_000
  return m < freshMin ? 'fresh' : m < staleMin ? 'aging' : 'stale'
}

// ---- prices ----

// A price that isn't there yet: WPrice shows a dim "—" with this on hover, on every screen.
export const NO_PRICE = 'No poe.ninja price yet'
// A price from a thin market: WThin's "!" after the price, with this on hover.
export const THIN_MARKET = 'Thin market: few poe.ninja days this week'

// One rounding for every price on screen: 1 decimal under 10, whole above,
// and under 0.1 the first digit that isn't zero, so it never reads as 0 or 0.1.
export function formatAmount (v: number): string {
  const abs = Math.abs(v)
  if (abs >= 10) return Math.round(v).toString()
  if (abs > 0 && abs < 0.1) return (+v.toPrecision(1)).toString()
  return (+v.toFixed(1)).toString()
}

// formatAmount's text with thousands grouped like the rest of the app, for
// display only: "90,000". Kept apart so text read back as a number
// (+formatAmount) still parses. The one grouping (WPrice, Market Prices and Map).
export function groupAmount (text: string): string {
  return text.replace(/\B(?=(\d{3})+$)/g, ',')
}

// Decided on the price and the divine both rounded as shown, so 199.6c with
// divine at 200 reads "1 div", not "200 c", and a Divine Orb with divine at
// 404.4 ex reads "1 div", not "404 ex". With a small divine (PoE 2's in
// chaos, ~15) rounding both can pass at 0.94 of one, so the divine text must
// read at least 1 too: never "0.9 div".
export function worthADivine (chaos: number, divine: number): boolean {
  const abs = Math.abs(chaos)
  return +formatAmount(abs) >= +formatAmount(divine) && +formatAmount(abs / divine) >= 1
}

// "45 c" or "1.5 div": divines once it's worth at least one (or when `unit`
// says so, e.g. so every point on a chart uses the same unit). In PoE 2 the
// small unit is the exalt: "120 ex" (small-unit.ts; 'chaos' means it there).
// With Divines picked (small-unit.ts), every price reads in divines whatever `unit` says.
export function formatChaos (chaos: number, divine: number | null | undefined, unit: 'auto' | 'chaos' | 'div' = 'auto', exalt = exaltChaos.value): string {
  if (inDivines(divine)) return `${formatAmount(chaos / (divine || divineChaos.value!))} div`
  const useDiv = !!divine && unit !== 'chaos' && (unit === 'div' || worthADivine(chaos, divine))
  if (useDiv) return `${formatAmount(chaos / divine!)} div`
  if (exalt) return `${formatAmount(chaos / exalt)} ex`
  // PoE 2 with Chaos picked mixes by size (Guy 2026-12-19): under 1c in
  // exalts, so a price never reads "0.1 c". A column (unit 'chaos') keeps one
  // unit; an Exalted Orb's own price stays in chaos.
  const mix = unit === 'auto' ? mixedExalt(chaos, exalt) : undefined
  if (mix) return `${formatAmount(chaos / mix)} ex`
  return `${formatAmount(chaos)} c`
}

// A price in the player's unit (small-unit.ts, Guy's pick where A, 2026-12-19)
// with poe.ninja's divine rate when none is passed: the one helper for any
// text that names a price, so the unit pick reaches it.
export function formatPrice (chaos: number, divine?: number | null): string {
  return formatChaos(chaos, divine || divineChaos.value)
}

// No "one unit down a column" variant any more (Guy 2026-12-22): a list of
// "25,298 ex" says nothing, so lists read in divines from one up too.

// Bulk items worth under 1c (lifeforce, low currency) read better as how many
// a divine buys than as "0.009c". Returns that count, rounded so it reads at a
// glance (whole under 100, two significant figures above: 12,345 -> 12,000),
// or null when the price isn't under 1c or there's no divine rate.
export function bulkPerDivine (chaos: number | null | undefined, divine: number | null | undefined): number | null {
  if (chaos == null || !divine || !(chaos > 0) || chaos >= 1 || !(divine > 0)) return null
  const n = divine / chaos
  if (!Number.isFinite(n) || n < 1) return null
  if (n < 100) return Math.round(n)
  const step = 10 ** (Math.floor(Math.log10(n)) - 1)
  return Math.round(n / step) * step
}

// "1 div / 12,000" for a bulk price (see bulkPerDivine), else formatChaos.
export function formatUnitPrice (chaos: number, divine: number | null | undefined): string {
  // PoE 2: only under an exalt, its small unit.
  const exalt = exaltChaos.value
  const n = exalt && chaos >= exalt ? null : bulkPerDivine(chaos, divine)
  return n != null ? `1 div / ${n.toLocaleString('en-US')}` : formatChaos(chaos, divine)
}

// A gain or loss: "+12 c", "−12 c" (a true minus, not a hyphen), and no sign
// for no change. `fmt` writes the size (e.g. formatChaos); it gets 0 or more.
export function formatSigned (n: number, fmt: (size: number) => string = formatAmount): string {
  if (n === 0 || !Number.isFinite(n)) return fmt(n === 0 ? 0 : n)
  return `${n > 0 ? '+' : '−'}${fmt(Math.abs(n))}`
}

// ---- time ----

// "4:05", or "1:04:05" past an hour (always with hours when `hours` is set).
export function formatClock (ms: number, hours = false): string {
  const s = Math.floor(Math.max(0, ms) / 1000)
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const sec = String(s % 60).padStart(2, '0')
  return h || hours ? `${h}:${String(m).padStart(2, '0')}:${sec}` : `${m}:${sec}`
}

// A time of day, "09:05": always 24 hour with two digits, so time columns
// stay one width on every locale.
// One formatter for all calls: toLocaleTimeString builds a new one each time,
// and lists (the death log) call this per row on every render.
let timeOfDay: Intl.DateTimeFormat | null = null
export function formatTimeOfDay (at: number | Date): string {
  timeOfDay ??= new Intl.DateTimeFormat([], { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' })
  return timeOfDay.format(new Date(at))
}

// "45m" or "2h 05m".
export function formatDuration (ms: number): string {
  const m = Math.round(Math.max(0, ms) / 60_000)
  if (m < 60) return `${m}m`
  return `${Math.floor(m / 60)}h ${String(m % 60).padStart(2, '0')}m`
}
