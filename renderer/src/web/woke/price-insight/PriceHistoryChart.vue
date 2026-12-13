<template>
  <div :class="$style.box">
    <div :class="$style.head">
      <w-segmented v-if="ranges.length > 1" :model-value="range" :options="options" @update:model-value="pick" />
      <span v-else class="w-dim text-xs">{{ RANGE_LABEL[range] }}</span>
      <span class="flex-1" />
      <!-- woke: the one link to poe.ninja's page (WOKEPOET-933, Guy's pick A): its icon, no words. -->
      <a v-if="ninjaUrl" :href="ninjaUrl" target="_blank" :class="$style.ninjaLink" data-ninja-link
        title="Open this item on poe.ninja"><w-ninja-mark /><i class="fas fa-external-link-alt" /></a>
    </div>
    <svg v-if="geo" ref="svgEl" :viewBox="`0 0 ${W} ${H}`" :class="$style.chart" role="img"
      :aria-label="`Price history, ${RANGE_LABEL[range]}`" @mousemove="onHover" @mouseleave="offHover">
      <path v-if="lastLine" :d="lastLine" :class="$style.lastLeague" data-last-league />
      <line v-for="t in geo.yTicks" :key="'g' + t.y" :x1="axisLeft" :x2="W - 6" :y1="t.y" :y2="t.y" :class="$style.grid" />
      <text v-for="t in geo.yTicks" :key="'y' + t.y" :x="axisLeft - AXIS_GAP" :y="t.y + 3" text-anchor="end" :class="$style.lab" data-y-label>{{ fmt(t.chaos) }}</text>
      <text v-for="(t, i) in xTicks" :key="'x' + i" :x="t.x" :y="H - 3" :text-anchor="i ? 'end' : 'start'" :class="$style.lab">{{ t.label }}</text>
      <path :d="geo.area" :class="$style.area" />
      <line v-if="hover" :x1="hover.x" :x2="hover.x" :y1="geo.plot.top" :y2="geo.plot.bottom" :class="$style.guide" data-chart-guide />
      <path :d="geo.path" :class="$style.line" />
      <g v-for="m in shownMarks" :key="'p' + m.at" :class="[$style.patch, { [$style.seen]: m.seen }]" data-patch-mark :data-patch="m.label">
        <line :x1="m.x" :x2="m.x" :y1="geo.plot.top" :y2="geo.plot.bottom" :class="$style.patchLine" />
        <text v-if="m.showLabel" :x="m.flip ? m.x - 3 : m.x + 3" :y="m.y" :text-anchor="m.flip ? 'end' : 'start'" :class="$style.patchLab">{{ m.label }}</text>
        <line :x1="m.x" :x2="m.x" :y1="geo.plot.top" :y2="geo.plot.bottom" :class="$style.patchHit"><title>{{ m.title }}</title></line>
      </g>
      <circle v-if="hover && hover.y != null" :cx="hover.x" :cy="hover.y" r="3" :class="$style.hoverPt" data-hover-dot />
      <circle v-if="hover && hover.lastY != null" :cx="hover.lastX" :cy="hover.lastY" r="2.6" :class="$style.lastPt" data-hover-last-dot />
      <circle v-for="(d, i) in shownDots" :key="i" :cx="d.x" :cy="d.y" :r="i === shownDots.length - 1 ? 3.2 : 2.2" :class="[$style.pt, $style.quiet]" />
      <text v-if="lastLine && dayLabel" :x="dayLabel.x" :y="dayLabel.y" :text-anchor="dayLabel.anchor" :class="$style.dayLab" data-league-day>day {{ lastLeague!.day }}</text>
    </svg>
    <div v-else class="w-faint text-xs" :class="$style.empty">{{ emptyText }}</div>
  </div>
</template>

<script setup lang="ts">
import { computed, inject, nextTick, onBeforeUnmount, onMounted, shallowRef, watch } from 'vue'
import type { Ref } from 'vue'
import { WSegmented } from '../ui'
import WNinjaMark from './NinjaMark.vue'
import { dayLabelAt, leagueDayOf, sameDayExtend, sameDayPath, sameDayPoint, sameDayTicks } from './same-day-line'
import type { SameDayLine } from './last-league'
import { formatChaos } from '../ui/format'
import { exaltChaos } from '../ui/small-unit'
import { chartGeometry, HistoryPoint, HistoryRange, openingRange, orderRanges, pathPoints, placeLabels, pointReadout, RANGE_LABEL, timeX } from './history'
import { usePatchMarks } from '../shared/use-patch-marks'
import { hideHelp, showHelp } from '../ui/help-tip'

const props = defineProps<{
  ranges: HistoryRange[]
  series: (r: HistoryRange) => HistoryPoint[]
  divine: number | undefined
  loading: boolean
  /** Last league's price on the same league days (League range only). */
  lastLeague?: SameDayLine | null
  /** The view to open on (by the league's age); the next longer one when it can't be drawn. */
  openOn?: HistoryRange
  /** poe.ninja's page for the item: the chart head's link. */
  ninjaUrl?: string
}>()
const emit = defineEmits<{ (e: 'range', r: HistoryRange): void, (e: 'ready'): void }>()
// Lets the price check keep its small line until this lazy chart is on screen.
onMounted(() => emit('ready'))

const W = 400
const H = 88

// The view picked by hand on this check, else the one for the league's age
// (or the next longer one that has points: 24h needs the app's own saved prices).
const picked = shallowRef<HistoryRange | null>(null)
const shownRanges = computed(() => orderRanges(props.ranges))
const range = computed<HistoryRange>(() => {
  if (picked.value && shownRanges.value.includes(picked.value)) return picked.value
  return openingRange(props.openOn ?? shownRanges.value[0] ?? 'mine', shownRanges.value) ?? 'mine'
})
watch(range, (r) => emit('range', r), { immediate: true })

const options = computed(() => shownRanges.value.map(r => ({ value: r, label: RANGE_LABEL[r] })))
function pick (v: string) { picked.value = v as HistoryRange }

const points = computed(() => props.series(range.value))
// Same day, last league (Guy's pick A, WOKEPOET-912): a faint dashed line,
// "day N" at the end of this league's line.
const lastPoints = computed(() => range.value === 'league' ? sameDayExtend(props.lastLeague?.points, points.value) : [])
const lastLine = computed(() => geo.value && lastPoints.value.length ? sameDayPath(geo.value, lastPoints.value) : '')
const dayLabel = computed(() => geo.value ? dayLabelAt(geo.value, W) : null)
const xTicks = computed(() => geo.value && lastLine.value && props.lastLeague ? sameDayTicks(geo.value, lastPoints.value, props.lastLeague.start, W) : geo.value?.xTicks ?? [])
const geo = computed(() => chartGeometry(points.value, W, H, axisLeft.value, 16, lastPoints.value))

// A thin line at each game patch inside the range; hover names it.
const marks = usePatchMarks(() => geo.value ? [geo.value.plot.t0, geo.value.plot.t1] : null)
// Labels: the version at the top right of its line, at the left of it when it
// would run past the right edge. When the price line (or last league's line)
// runs through that spot: along the bottom edge, between the lines, or on the
// other side instead (last league's line gives way when nothing is clear).
// A label that would cross the price line anywhere, or touch one already
// placed, is left to the hover. Sized by the label text as drawn (Text size).
const shownMarks = computed(() => {
  const g = geo.value
  if (!g) return []
  return placeLabels(marks.value.flatMap(m => {
    const x = timeX(g, m.at)
    return x == null ? [] : [{ ...m, x }]
  }), g.plot.left, g.plot.right, 4, {
    top: g.plot.top,
    bottom: g.plot.bottom,
    price: pathPoints(g.path),
    soft: [pathPoints(lastLine.value)].filter(l => l.length > 1),
    ...labelSize.value
  })
})

// Dots only where they mean single readings (your checks) or a short series.
const shownDots = computed(() => {
  const d = geo.value?.dots ?? []
  return range.value === 'mine' || d.length <= 10 ? d : d.slice(-1)
})

const unitDiv = computed(() => Boolean(props.divine && points.value.some(p => p.chaos >= props.divine!)))
function fmt (chaos: number) {
  return formatChaos(chaos, props.divine, unitDiv.value ? 'div' : 'chaos')
}

// Room on the left for the widest y label ("6.5 div", "1,250c", "120 ex"):
// a guess from its length first, then its measured width once drawn, so no
// digit is cut off at any UI size or unit.
const AXIS_GAP = 4
const AXIS_EDGE = 2
const svgEl = shallowRef<SVGSVGElement | null>(null)
const measured = shallowRef<number | null>(null)
// The patch labels' text size: a character's width and the line height, in
// chart units (the text grows with Text size; the chart doesn't).
const labelSize = shallowRef<{ charPx: number, height: number } | null>(null)
const yLabels = computed(() => {
  const g = chartGeometry(points.value, W, H, 34, 16, lastPoints.value)
  return g ? g.yTicks.map(t => fmt(t.chaos)) : []
})
const axisLeft = computed(() => {
  const widest = measured.value ?? Math.max(0, ...yLabels.value.map(l => l.length)) * 6.5
  return Math.max(34, Math.ceil(widest) + AXIS_GAP + AXIS_EDGE)
})
async function measure () {
  await nextTick()
  const texts = svgEl.value?.querySelectorAll<SVGTextElement>('[data-y-label]')
  if (!texts?.length) return
  let widest = 0
  try {
    for (const t of texts) widest = Math.max(widest, t.getBBox().width)
  } catch { return }
  // 0 while the window is hidden (nothing laid out): back to the guess.
  measured.value = widest > 0 ? widest : null
  measureLabels()
}
function measureLabels () {
  const svg = svgEl.value
  const yLab = svg?.querySelector<SVGTextElement>('[data-y-label]')
  if (!svg || !yLab) return
  const fs = parseFloat(getComputedStyle(yLab).fontSize)
  if (!(fs > 0)) return
  // A drawn patch label gives the real width; before one shows, Inter's average.
  let charPx = fs * 0.55
  const lab = svg.querySelector<SVGTextElement>('[data-patch-mark] text')
  try {
    const b = lab?.getBBox()
    if (b && b.width > 0 && lab!.textContent) charPx = b.width / lab!.textContent.length
  } catch {}
  const next = { charPx, height: fs * 1.2 }
  const was = labelSize.value
  if (!was || Math.abs(was.charPx - next.charPx) > 0.05 || Math.abs(was.height - next.height) > 0.05) labelSize.value = next
}
watch(yLabels, measure, { immediate: true, flush: 'post' })
// Laid out again when the price check window shows (and the UI size may have changed).
const windowShown = inject<Ref<boolean>>('price-check-shown', computed(() => true))
watch(windowShown, (on) => { if (on) measure().catch(() => {}) })
watch(() => shownMarks.value.some(m => m.showLabel), (on) => { if (on) measureLabels() }, { flush: 'post' })

// League range with last league drawn (WOKEPOET-912 follow-up, Guy Dec 3: the
// hover says what each line is, no legend): hovering the chart puts a guide at
// the nearest day, a dot on each line, and the app's card beside the chart
// naming each line's league, its date and its price on that league day. Other ranges and the Market's chart
// read the nearest point instead (pointHover). Patch marks keep their own hover.
const DAY = 86_400_000
const tipOwner = {}
const readout = computed(() => range.value === 'league' && Boolean(lastLine.value && props.lastLeague))
const hover = shallowRef<{ x: number, y: number | null, lastX: number, lastY: number | null } | null>(null)
function nearest (list: HistoryPoint[], ts: number): HistoryPoint | undefined {
  let best: HistoryPoint | undefined
  for (const p of list) if (!best || Math.abs(p.ts - ts) < Math.abs(best.ts - ts)) best = p
  return best
}
function yAt (chaos: number): number | null {
  const g = geo.value
  const [t1, t2] = [g?.yTicks[0], g?.yTicks[g.yTicks.length - 1]]
  if (!t1 || !t2 || t1.chaos === t2.chaos) return null
  return t1.y + (chaos - t1.chaos) / (t2.chaos - t1.chaos) * (t2.y - t1.y)
}
function onHover (e: MouseEvent) {
  const g = geo.value
  const ll = props.lastLeague
  const svg = svgEl.value
  if (!readout.value && g && svg && points.value.length) { pointHover(e, g, svg); return }
  if (!readout.value || !g || !ll || !svg || !points.value.length) { if (hover.value) offHover(); return }
  if ((e.target as Element | null)?.closest?.('[data-patch-mark]')) { offHover(); return }
  const box = svg.getBoundingClientRect()
  if (!box.width) return
  const { left, right, top, bottom, t0, t1 } = g.plot
  if (!(t1 > t0)) return
  const xAt = (ts: number) => left + (ts - t0) / (t1 - t0) * (right - left)
  const x = Math.min(right, Math.max(left, (e.clientX - box.left) / box.width * W))
  const ts = t0 + (x - left) / (right - left) * (t1 - t0)
  // The day nearest the pointer on this league's line; past its end (last
  // league runs on past today) last league's day nearest the pointer.
  const own = nearest(points.value, ts)!
  const past = ts > points.value[points.value.length - 1].ts + DAY / 2
  const at = past ? nearest(lastPoints.value, ts)?.ts ?? ts : own.ts
  // Last league's point on the same league day, by day number.
  const day = leagueDayOf(ll.start, at)
  const key = `${day}|${past}`
  if (hover.value && hoverKey === key) return
  const was = sameDayPoint(ll.points, ll.start, at)
  if (past && !was) { offHover(); return }
  hoverKey = key
  // One unit for both prices on the card.
  const shown = [past ? null : own.chaos, was?.chaos ?? null].filter((v): v is number => v != null)
  const div = Boolean(props.divine && (unitDiv.value || shown.some(v => v >= props.divine!)))
  const price = (c: number) => formatChaos(c, props.divine, div ? 'div' : 'chaos')
  const rows: string[] = []
  const date = (ts: number) => new Date(ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' })
  if (!past) rows.push(`- **${ll.thisLeague ?? 'This league'}** ${date(own.ts)}: ${price(own.chaos)}`)
  if (was) rows.push(`- **${ll.league}** (last league) ${date(was.ts - (ll.shift ?? 0))}: ${price(was.chaos)}`)
  const ownDot = g.dots.find(d => d.ts === own.ts)
  // Last league's dot on its own point of the dashed line, at its price; off
  // the chart (its line runs along the edge there) no dot.
  const drawn = was && sameDayPoint(lastPoints.value, ll.start, at)
  const wasY = was && drawn ? yAt(was.chaos) : null
  hover.value = {
    x: past ? xAt(at) : ownDot?.x ?? xAt(at),
    y: past ? null : ownDot?.y ?? null,
    lastX: drawn ? xAt(drawn.ts) : 0,
    lastY: wasY != null && wasY >= top - 0.5 && wasY <= bottom + 0.5 ? wasY : null
  }
  showHelp(tipOwner, svg as unknown as HTMLElement, `League day ${day}\n\n${rows.join('\n')}`)
}
// Every other view: the guide and a dot on the nearest point, and a card with
// its time and price in each unit (div, ex in PoE 2, chaos).
function pointHover (e: MouseEvent, g: NonNullable<typeof geo.value>, svg: SVGSVGElement) {
  if ((e.target as Element | null)?.closest?.('[data-patch-mark]')) { offHover(); return }
  const box = svg.getBoundingClientRect()
  const { left, right, t0, t1 } = g.plot
  if (!box.width || !(t1 >= t0)) return
  const x = Math.min(right, Math.max(left, (e.clientX - box.left) / box.width * W))
  const ts = t1 > t0 ? t0 + (x - left) / (right - left) * (t1 - t0) : t0
  const p = nearest(points.value, ts)
  if (!p) return
  const key = `p|${p.ts}`
  if (hover.value && hoverKey === key) return
  hoverKey = key
  const dot = g.dots.find(d => d.ts === p.ts)
  hover.value = {
    x: dot?.x ?? (t1 > t0 ? left + (p.ts - t0) / (t1 - t0) * (right - left) : x),
    y: dot?.y ?? yAt(p.chaos),
    lastX: 0,
    lastY: null
  }
  const r = pointReadout(p, range.value, props.divine, exaltChaos.value)
  showHelp(tipOwner, svg as unknown as HTMLElement, `${r.when}\n\n**${r.prices[0]}**${r.prices.length > 1 ? ' · ' + r.prices.slice(1).join(' · ') : ''}`)
}
let hoverKey = ''
function offHover () {
  hover.value = null
  hoverKey = ''
  hideHelp(tipOwner)
}
// Closed when the range, the item or last league's line changes.
// (By the points' span, not the array: the 3 days series is rebuilt every minute.)
watch(() => `${range.value}|${points.value.length}|${points.value[0]?.ts}|${points.value.at(-1)?.chaos}`, offHover)
watch(() => props.lastLeague, offHover)
onBeforeUnmount(offHover)

const emptyText = computed(() => {
  if (props.loading) return 'Reading saved prices…'
  if (range.value === 'league') return 'No league history on this PC yet. Turn on the Market module to save poe.ninja prices daily.'
  if (range.value === 'mine') return 'Check this search again later to build up its history.'
  return 'Not enough points to draw.'
})
</script>

<style module>
.box { display: flex; flex-direction: column; gap: 4px; padding: 6px 1rem 8px; border-top: 1px solid var(--w-line-soft); }
.head { display: flex; align-items: center; gap: 6px; }
.ninjaLink { display: inline-flex; align-items: center; gap: 4px; color: var(--w-faint); font-size: var(--w-fs-xs); }
.ninjaLink:hover { color: var(--w-ninja); }
.chart { display: block; width: 100%; height: auto; }
.grid { stroke: var(--w-line-soft, var(--w-line)); stroke-width: 1; pointer-events: none; }
.lab { fill: var(--w-faint); font-family: var(--w-num); font-size: var(--w-fs-xs); }
.lastLeague { fill: none; stroke: #6a6256; stroke-width: 2; stroke-dasharray: 4 3; stroke-linejoin: round; }
.dayLab { pointer-events: none; fill: var(--w-dim, #a0978a); font-family: var(--w-small, Inter, system-ui, sans-serif); font-size: var(--w-fs-xs); }
.area { fill: var(--w-accent); opacity: 0.12; pointer-events: none; }
.line { fill: none; stroke: var(--w-accent); stroke-width: 1.6; stroke-linejoin: round; pointer-events: none; }
.pt { fill: var(--w-accent); }
.quiet { pointer-events: none; }
/* Patch marks (Guy's pick A): a light blue dashed line, the version beside it. */
.patch { --patch: #7fb5d6; }
.patchLine { stroke: var(--patch); stroke-width: 1; stroke-dasharray: 3 3; opacity: 0.8; pointer-events: none; }
.patchLab { fill: var(--patch); font-family: var(--w-small, Inter, system-ui, sans-serif); font-size: var(--w-fs-xs); pointer-events: none; }
.patchHit { stroke: transparent; stroke-width: 6; }
.seen .patchLine, .seen .patchLab { opacity: 0.6; }
.patch:hover .patchLine { opacity: 1; }
.guide { stroke: var(--w-line-strong, var(--w-line)); stroke-width: 1; pointer-events: none; }
.lastPt { fill: #8a8070; pointer-events: none; }
.hoverPt { fill: var(--w-accent); pointer-events: none; }
.empty { padding: 6px 0; }
</style>
