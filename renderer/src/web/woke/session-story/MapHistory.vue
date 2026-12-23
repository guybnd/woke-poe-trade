<template>
  <div ref="root" class="flex flex-col gap-2" data-map-history>
    <GhostRows v-if="readError" shape="maps" state="error" line="Couldn't read" retry
      :tip="errTip(`Couldn't read your map history: ${readError}`)" @retry="read" />
    <GhostRows v-else-if="store.mapsError.value" shape="maps" state="error" line="Couldn't read"
      :tip="errTip(`Couldn't read your recent maps: ${store.mapsError.value}`)" retry @retry="store.retryMaps()" />
    <GhostRows v-else-if="loading" shape="maps" state="loading" :rows="4" />
    <GhostRows v-else-if="!inView.length && !looseDeaths.length" shape="maps" state="empty" :art="{ mechanic: 'map' }" line="Run a map"
      tip="Maps show here as you run them. They're read from the game's log." />
    <template v-else>
      <!-- Four fixed cells (Guy's pick a2 A); the range is the switch above, named in the Maps tip. -->
      <div class="flex items-center gap-2">
        <div :class="$style.cells" class="w-num" data-history-summary>
          <div data-cell="maps" :title="`Maps ${rangeText}`"><span :class="$style.k">Maps</span><b>{{ mapCount }}</b></div>
          <div data-cell="avg" title="Average map time; quick looks under 30 s left out"><span :class="$style.k">Avg map</span><b>{{ counted.length ? formatClock(avgMs) : '—' }}</b></div>
          <div data-cell="deaths" :title="diedIn ? `${deaths} ${deaths === 1 ? 'death' : 'deaths'} in ${diedIn} ${diedIn === 1 ? 'map' : 'maps'}` : 'No deaths in these maps'">
            <span :class="$style.k">Deaths</span><span><b :class="{ 'w-down': deaths }">{{ deaths }}</b><span v-if="diedIn" class="w-dim text-xs"> in {{ diedIn }}</span></span>
          </div>
          <div data-cell="vaults" title="Vaults and other side areas are never counted. Filter › Also list vaults shows them."><span :class="$style.k">Vaults</span><b class="w-dim">{{ vaultCount ? `${vaultCount} out` : '—' }}</b></div>
        </div>
        <!-- Filters behind one button: the mechanics met, maps with a death, and vaults. -->
        <WButton variant="ghost" size="sm" class="ml-auto flex-none" :class="{ 'w-accent': filter || showSkipped }" data-history-filter
          @click="filterMenu">{{ filterLabel }} ▾</WButton>
      </div>
      <div v-if="notSaved" class="text-xs w-dim" data-history-not-saved>
        {{ notSaved === 'range' ? 'That map is outside this range. Pick League or All above to see it.' : 'That map shows here once you start the next one.' }}
      </div>
      <div data-history-list>
        <template v-for="line in lines" :key="lineKey(line)">
          <!-- A day: its date and totals. -->
          <button v-if="line.kind === 'day'" type="button" :class="$style.day" data-history-day :data-folded="isFolded(line.at) || undefined"
            :aria-expanded="!isFolded(line.at)" @click="toggleDay(line.at)">
            <WFoldCaret :open="!isFolded(line.at)" :class="$style.fold" />
            <span class="w-head-font w-accent" :class="$style.dayTitle">{{ dayLabel(line.at, now).title }}</span>
            <span v-if="dayLabel(line.at, now).date" class="w-dim text-xs">{{ dayLabel(line.at, now).date }}</span>
            <span class="ml-auto text-xs w-num w-dim">
              {{ line.maps }} {{ line.maps === 1 ? 'map' : 'maps' }}<template v-if="line.avgMs != null"> · avg {{ formatClock(line.avgMs) }}</template><template v-if="line.reads"> · <span :class="line.chaos >= 0 ? 'w-up' : 'w-down'">{{ dayMoney(line) }}</span></template>
            </span>
          </button>
          <!-- The character, at the top of a day and when you switch. -->
          <!-- How the character is read lives in its tip (pick a2 A), not a foot note. -->
          <div v-else-if="line.kind === 'char'" :class="$style.char" class="text-xs w-num" data-history-char
            :title="`${line.className ? `${line.char}, ${line.className}` : line.char}\nRead from the last level-up the log saw, so a switch shows from its first level-up.`">
            {{ line.char }}<template v-if="line.level != null"> · Level {{ line.level }}</template>
          </div>
          <!-- A Net worth stash read: what came in since the read before. PoE 2: what sold since the row before. -->
          <div v-else-if="line.kind === 'read'" :class="$style.read" class="text-xs w-num" data-income-row
            @mouseenter="tip($event, readTip(line.read))" @mouseleave="untip">
            <span class="w-dim">{{ line.read.sales != null ? `${line.read.sales} sold` : 'Stash read' }}<template v-if="line.read.maps"> · {{ line.read.maps }} {{ line.read.maps === 1 ? 'map' : 'maps' }}</template><template v-if="line.read.purchase"> · purchase<template v-if="line.read.spent"> ({{ money(line.read.spent, line.read.rate) }} spent)</template></template><template v-if="line.read.perHour != null && !line.read.purchase"> · {{ money(line.read.perHour, line.read.rate) }}/h</template></span>
            <span class="ml-auto" :class="line.read.chaos >= 0 ? 'w-up' : 'w-down'">{{ signed(line.read.chaos, line.read.rate) }}</span>
          </div>
          <!-- A death outside the listed maps. -->
          <template v-else-if="line.kind === 'death'">
            <div class="w-row px-0" :class="[$style.grid, $style.mapRow]" data-death-row v-item-tip="deathTip(line.death)" @click="toggleOpen(line.death.id)">
              <span class="w-dim w-num">{{ clockTime(line.death.at) }}</span>
              <span class="w-trunc">{{ line.death.name }} <span class="w-dim">{{ line.death.runKey ? tierText(line.death.level, line.death.name) : `Level ${line.death.level}` }}</span><WFoldCaret :open="openRow === line.death.id" :class="$style.unfold" /></span>
              <span class="text-right w-num w-down"><i class="fas fa-skull" :class="$style.skull" aria-label="Death" /></span>
              <span />
            </div>
            <MapDeaths v-if="openRow === line.death.id" :deaths="[line.death]" :run="runOf(line.death.runKey)" :in-map="!!line.death.runKey" :char="null" />
          </template>
          <template v-else>
            <div class="w-row px-0" :class="[$style.grid, $style.mapRow, { [$style.sel]: isFocus(line.map) }]" data-map-row
              :data-map-at="line.map.enteredAt" v-item-tip="mapTip(line.map)" @click="pickRow(line.map)">
              <span class="w-dim w-num">{{ clockTime(line.map.enteredAt) }}</span>
              <span class="w-trunc" :class="{ 'w-dim': skippedRow(line.map) }">{{ line.map.name }} <span class="w-dim">{{ skippedRow(line.map) ? 'not counted' : tierText(line.map.areaLevel, line.map.name) }}</span><span v-for="n in line.map.npcs" :key="n" :class="$style.mech" data-history-mech><WIcon v-if="logMechanic(n)" :mechanic="logMechanic(n)" title="" size="sm" />{{ n }}</span><span v-if="line.map.levelsGained" :class="$style.mech" class="w-accent">+{{ line.map.levelsGained }} {{ line.map.levelsGained === 1 ? 'level' : 'levels' }}</span><WFoldCaret v-if="deathsIn(line.map).length" :open="openRow === line.map.key" :class="$style.unfold" /></span>
              <!-- Deaths keep their own column, so the times stay lined up. -->
              <!-- Dimmed: only a party member died there. -->
              <span class="text-right w-num" :class="line.map.deaths ? 'w-down' : 'w-dim'" data-history-deaths><template v-if="line.map.deaths || deathsIn(line.map).length"><i class="fas fa-skull" :class="$style.skull" aria-label="Deaths" /> {{ line.map.deaths || deathsIn(line.map).length }}</template></span>
              <!-- Pick a3 A: green when faster than your usual for this map, amber when slower, a hairline from the usual (the tick) to this run. -->
              <span :class="$style.pace" :data-pace="paceOf(line.map)?.tone">
                <span class="w-num" :class="paceTone(paceOf(line.map))">{{ formatClock(line.map.mapMs) }}</span>
                <s v-if="paceOf(line.map)" :class="$style.track" aria-hidden="true"><i :class="$style[paceOf(line.map)!.tone]" :style="{ left: `${paceOf(line.map)!.left}%`, width: `${paceOf(line.map)!.width}%` }" /><u /></s>
              </span>
            </div>
            <MapDeaths v-if="openRow === line.map.key && deathsIn(line.map).length" :deaths="deathsIn(line.map)" :run="runOf(line.map.key)" in-map :char="line.map.char" />
          </template>
        </template>
        <button v-if="drawn.more" type="button" class="w-accent text-xs pt-1" @click="limit += PAGE">
          Show more ({{ drawn.more }} older)
        </button>
      </div>
    </template>
  </div>
</template>
<script setup lang="ts">
// The Sessions window's Map history tab: every map read from Client.txt, with
// what killed you in it.
import { computed, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import { AppConfig } from '@/web/Config'
import { saveConfig } from '@/web/Config'
import { WButton, WIcon, openMenu, vItemTip } from '../ui'
import GhostRows from './GhostRows.vue'
import { usualFor } from './usual'
import { logMechanic } from '../ui/game-icons'
import type { ItemTipRef } from '../ui/tooltip/item-tip'
import { hideHelp, showHelp } from '../ui/help-tip'
import { formatChaos, formatClock, formatSigned } from '../ui/format'
import { inRange } from '../analytics/stats'
import type { AnalyticsRange } from '../analytics/types'
import { runIsItem, runItemName, tierText } from './map-log'
import { incomeRows, interleave } from './income'
import type { IncomeRow } from './income'
import { clockTime, dayLabel, dayStart, mapPace, openIndex, withDays, errTip } from './history-days'
import type { DayLine, HistoryLine, MapPace } from './history-days'
import { stashGains } from '../shared/stash-gains'
import type { StashGain } from '../shared/stash-gain'
import { isSkippedArea } from '../shared/skip-areas'
import { salesIncome } from '../analytics/sales-income-ref'
import type { MapRecord } from './map-log'
import { useNights } from './store'
import { lastDays, readAllMaps, readMapDay } from '../shared/map-history'
import { ANALYTICS_TYPE } from '../analytics/types'
import type { AnalyticsWidget } from '../analytics/types'
import MapDeaths from '../death-recap/MapDeaths.vue'
import { useDeathRecap } from '../death-recap/store'
import type { DeathRecord, RunRecord } from '../death-recap/death-log'
import WFoldCaret from '../ui/WFoldCaret.vue'
const props = defineProps<{
  range: AnalyticsRange
  league: string
  now: number
  // A map picked on tonight's strip, by when you entered it: shown and scrolled to.
  focus?: number | null
  // The window's div / chaos switch, and today's chaos per divine for reads without their own.
  unit: 'div' | 'chaos'
  divine?: number | null
}>()
const emit = defineEmits<{ select: [enteredAt: number] }>()
const root = shallowRef<HTMLElement | null>(null)
const store = useNights()
// Read from disk while the tab is open, and let go when it closes. Seven days
// read only their own files; League and All read every day.
const all = shallowRef<MapRecord[]>([])
const loading = shallowRef(false)
const readError = shallowRef('')
let readId = 0
// Also Try again after a failed read.
async function read () {
  const range = props.range
  const id = ++readId
  loading.value = true
  try {
    const got = range === '7d'
      ? (await Promise.all(lastDays(props.now, 8).map(k => readMapDay(k)))).flat()
          .sort((a, b) => b.enteredAt - a.enteredAt)
      : await readAllMaps()
    if (id !== readId) return
    all.value = got
    readError.value = ''
  } catch (e) {
    if (id === readId) readError.value = e instanceof Error ? e.message : String(e)
  } finally {
    if (id === readId) loading.value = false
  }
}
watch(() => props.range, read, { immediate: true })
// A map finished while the tab is open: add it, without reading every day again.
watch(() => store.lastSaved.value, (rec) => {
  // The newest saved copy already holds any earlier visit to the same map.
  if (rec) all.value = [rec, ...all.value.filter(m => m.key !== rec.key)]
}, { flush: 'sync' }) // several saved at once (a day that was locked) come one by one
// Vaults and other skipped areas: listed only when asked for, never counted.
// Kept on the window's settings, next to the list itself.
const sessionsConfig = () => AppConfig().widgets.find(w => w.wmType === ANALYTICS_TYPE) as AnalyticsWidget | undefined
const showSkipped = computed({
  get: () => sessionsConfig()?.historySkipped === true,
  set: (v: boolean) => {
    const c = sessionsConfig()
    if (!c) return
    c.historySkipped = v
    saveConfig()
  }
})
const skippedRow = (m: MapRecord) => isSkippedArea(m.name)
// "League" and "7 days" are this league's; maps saved before leagues were noted count as this one.
const inView = computed(() => all.value.filter(m =>
  (props.range === 'all' || !m.league || m.league === props.league) && inRange(m.enteredAt, props.range, props.now)))
const maps = computed(() => inView.value.filter(m => !skippedRow(m)))
// Chips: the mechanics met in the listed maps, and maps with a death.
const filter = shallowRef<string | null>(null)
// Not a name the log gives an NPC.
const DEATHS = '#deaths'
const chips = computed(() => {
  const count = new Map<string, number>()
  for (const m of maps.value) for (const n of new Set(m.npcs)) count.set(n, (count.get(n) ?? 0) + 1)
  const out = [...count.entries()].sort((a, b) => b[1] - a[1]).slice(0, 6).map(([id, n]) => ({ id, label: id, count: n }))
  const died = maps.value.filter(m => m.deaths > 0).length
  if (died) out.push({ id: DEATHS, label: 'a death', count: died })
  // The picked chip stays while its maps are listed.
  return out
})
watch(chips, (list) => { if (filter.value && !list.some(c => c.id === filter.value)) filter.value = null })
const matches = (m: MapRecord) => !filter.value || (filter.value === DEATHS ? m.deaths > 0 : m.npcs.includes(filter.value))
// The filter button's menu: one mechanic (or maps with a death) at a time, and vaults.
const filterLabel = computed(() => {
  const c = chips.value.find(c => c.id === filter.value)
  return c ? `Only ${c.label}` : 'Filter'
})
function filterMenu (e: MouseEvent) {
  openMenu(e, [
    { label: 'All maps', checked: !filter.value, action: () => { filter.value = null } },
    ...(chips.value.length ? [{ separator: true as const, heading: 'Only maps with' }] : []),
    ...chips.value.map(c => ({ label: `${c.label} (${c.count})`, checked: filter.value === c.id, action: () => { filter.value = filter.value === c.id ? null : c.id } })),
    { separator: true as const },
    { label: 'Also list vaults', checked: showSkipped.value, action: () => { showSkipped.value = !showSkipped.value } }
  ])
}
const list = computed(() => (showSkipped.value ? inView.value : maps.value).filter(matches))
const mapCount = computed(() => maps.value.length)
// Vaults and other skipped areas in the range: never counted, listed on request.
const vaultCount = computed(() => inView.value.length - maps.value.length)
const PAGE = 100
const limit = shallowRef(PAGE)
// Net worth's stash reads in the same range, as their own rows between maps.
const gains = shallowRef<StashGain[]>([])
let gainsId = 0
async function readGains () {
  const id = ++gainsId
  const got = props.league ? await stashGains(props.league) : []
  if (id === gainsId) gains.value = got
}
watch(() => props.league, readGains, { immediate: true })
// A read lands a few minutes after a map, and a purchase can be marked later
// on the Net worth chart: look again each minute while the tab is open.
watch(() => [store.lastSaved.value, props.now], readGains)
// Purchases are worked out over every read, then cut to the range.
// PoE 2 has no stash reads: your sales on the trade site stand in for them.
const sales = salesIncome()
const reads = computed(() => (sales.value ? sales.value.rows(maps.value) : incomeRows(gains.value, maps.value)).filter(r => inRange(r.at, props.range, props.now)))
// Deaths belong to their map's row (one map instance, by its area and seed).
// The rest get a row of their own: the campaign, a boss, a vault that isn't
// listed, a map that's still going.
const deathStore = useDeathRecap()
deathStore.load()
// A logbook or a listed vault is a row here, but no map to the death log.
const rowKey = (d: DeathRecord) => d.rowKey ?? d.runKey ?? d.key
const deathsByRun = computed(() => {
  const out = new Map<string, DeathRecord[]>()
  // Saved newest first; read oldest first under a map.
  for (const d of [...deathStore.deaths.value].reverse()) {
    out.set(rowKey(d), [...(out.get(rowKey(d)) ?? []), d])
  }
  return out
})
const deathsIn = (m: MapRecord): readonly DeathRecord[] => deathsByRun.value.get(m.key) ?? []
const runOf = (key: string | null): RunRecord | null => key ? deathStore.runByKey.value.get(key) ?? null : null
const looseDeaths = computed(() => {
  const known = new Map(all.value.map(m => [m.key, m]))
  const vaults = new Set(inView.value.filter(skippedRow).map(m => m.key))
  // One in a map of another league or range stays out with its map. Deaths
  // don't note their league: this one's are those since the last map of another.
  const shown = new Set(inView.value)
  const since = props.range !== 'all' ? Math.max(0, ...all.value.filter(m => !shown.has(m)).map(m => m.enteredAt)) : 0
  return deathStore.deaths.value.filter(d => d.at > since && inRange(d.at, props.range, props.now) &&
    (!known.has(rowKey(d)) || (!showSkipped.value && vaults.has(rowKey(d)))))
})
// A mechanic's filter is about maps: only "a death" keeps these rows.
const items = computed(() => interleave(list.value, reads.value, !filter.value || filter.value === DEATHS ? looseDeaths.value : []))
// The row whose deaths and mods are unfolded: a map's key, or a death's id.
const openRow = shallowRef<string | null>(null)
function toggleOpen (key: string) { openRow.value = openRow.value === key ? null : key }
function pickRow (m: MapRecord) {
  // Picking another map unfolds it (showPick).
  if (isFocus(m)) toggleOpen(m.key)
  else emit('select', m.enteredAt)
}
// Days fold with a click on their header. Today (or the newest day) starts
// open and older days folded; a click flips a day from that.
const flipped = shallowRef<ReadonlySet<number>>(new Set())
const newestDay = computed(() => items.value.length ? dayStart(items.value[0].at) : null)
const isFolded = (day: number) => (day !== newestDay.value) !== flipped.value.has(day)
const folded = computed(() => new Set([...new Set(items.value.map(it => dayStart(it.at)))].filter(isFolded)))
function toggleDay (day: number) {
  const next = new Set(flipped.value)
  if (next.has(day)) next.delete(day)
  else next.add(day)
  flipped.value = next
}
function openDay (day: number) {
  if (isFolded(day)) toggleDay(day)
}
// Day headers add up every counted map and read of the day, whatever the filter.
const dayTotals = computed(() => interleave(maps.value, reads.value))
const drawn = computed(() => withDays(items.value, limit.value, isSkippedArea, folded.value, dayTotals.value))
// A day's stash income: in divines each read counts at its own rate, as its line does.
function dayMoney (d: DayLine): string {
  if (props.unit === 'div' && d.div != null) return formatSigned(d.div, x => formatChaos(x, 1, 'div'))
  return signed(d.chaos, d.rate)
}
const lines = computed(() => drawn.value.lines)
const lineKey = (l: HistoryLine) => l.kind === 'day' || l.kind === 'char' ? l.key : l.kind === 'death' ? l.death.id : `${l.kind}:${l.at}`
const RANGE_TEXT: Record<AnalyticsRange, string> = { '7d': 'in the last 7 days', 'league': 'this league', 'all': 'in all leagues' }
// PoE 2: the sales rows are this league's only (see analytics/poe2/sales-income.ts).
const rangeText = computed(() => props.range === 'all' && sales.value ? 'in all leagues, sales from this league' : RANGE_TEXT[props.range])
// The strip and the log stamp a map with the same log line's time.
const isFocus = (m: MapRecord) => props.focus != null && m.enteredAt === props.focus
// A pick waits for the maps to load, then shows once (later loads don't jump back).
let pending: number | null = null
// A pick with no row: not saved yet (a map is saved when you start
// the next one), or outside the range or league picked above.
const notSaved = shallowRef<false | 'range' | 'later'>(false)
async function showPick () {
  const at = pending
  if (at == null || loading.value) return
  pending = null
  // A chip that hides the map lets go; then page down to it and scroll there.
  const source = showSkipped.value ? inView.value : maps.value
  if (filter.value && !source.some(m => m.enteredAt === at && matches(m))) filter.value = null
  const picked = items.value.find(it => it.kind === 'map' && it.map.enteredAt === at)
  if (picked?.kind !== 'map') {
    notSaved.value = all.value.some(m => m.enteredAt === at) || !inRange(at, props.range, props.now) ? 'range' : 'later'
    return
  }
  notSaved.value = false
  openRow.value = picked.map.key
  // Its day opens, then the page reaches it.
  openDay(dayStart(at))
  const idx = openIndex(items.value, folded.value, it => it.kind === 'map' && it.map.enteredAt === at)
  if (idx >= limit.value) limit.value = idx + PAGE
  await nextTick()
  root.value?.querySelector<HTMLElement>(`[data-map-at="${at}"]`)?.scrollIntoView({ block: 'nearest' })
}
watch(() => props.focus, (at) => { pending = at ?? null; notSaved.value = false; showPick() }, { immediate: true })
watch(loading, () => { showPick() })
// In the window's unit: a read's own divine rate, else today's.
const money = (chaos: number, rate: number | null) => formatChaos(chaos, rate ?? props.divine ?? null, props.unit)
const signed = (chaos: number, rate: number | null) => formatSigned(chaos, x => money(x, rate))
// As the usual time counts it: maps under 30 s (a quick look in) left out.
const counted = computed(() => maps.value.filter(m => m.mapMs > 30_000))
const avgMs = computed(() => counted.value.reduce((s, m) => s + m.mapMs, 0) / Math.max(1, counted.value.length))
const deaths = computed(() => maps.value.reduce((s, m) => s + m.deaths, 0))
const diedIn = computed(() => maps.value.filter(m => m.deaths > 0).length)
// Each drawn map against your usual time for it (usual.ts). Only the maps on
// screen are worked out.
const PACE_LOOKBACK = 120
const paces = computed(() => {
  const at = new Map(all.value.map((m, i) => [m.key, i]))
  const out = new Map<string, MapPace | null>()
  for (const l of lines.value) {
    if (l.kind !== 'map' || skippedRow(l.map)) continue
    const i = at.get(l.map.key)
    const older = i != null ? all.value.slice(i + 1, i + 1 + PACE_LOOKBACK) : all.value.filter(m => m.enteredAt < l.map.enteredAt).slice(0, PACE_LOOKBACK)
    out.set(l.map.key, mapPace(l.map.mapMs, usualFor(l.map, older)))
  }
  return out
})
const paceOf = (m: MapRecord): MapPace | null => paces.value.get(m.key) ?? null
const paceTone = (p: MapPace | null) => p?.tone === 'fast' ? 'w-up' : p?.tone === 'slow' ? 'w-warn' : ''
function paceText (p: MapPace): string {
  if (p.tone === 'even') return `Usual ${formatClock(p.usualMs)}, about the same`
  return `Usual ${formatClock(p.usualMs)}, ${formatClock(Math.abs(p.diffMs))} ${p.diffMs < 0 ? 'faster' : 'slower'}`
}
// The map's tooltip ("Fortress Map", or a unique map by its own name), with
// the run under it. A vault or other area that isn't counted shows just its
// name and the run.
function mapTip (m: MapRecord): ItemTipRef {
  const item = runItemName(m)
  const run = [
    `Entered ${clockTime(m.enteredAt)} · ${formatClock(m.mapMs)} ${skippedRow(m) ? 'inside' : 'in the map'}${m.deaths ? ` · ${m.deaths} ${m.deaths === 1 ? 'death' : 'deaths'}` : ''}`,
    ...(paceOf(m) ? [paceText(paceOf(m)!)] : []),
    ...(m.char ? [`${m.char}${m.className ? `, ${m.className}` : ''}${m.charLevel != null ? `, level ${m.levelsGained ? `${m.charLevel} → ${m.charLevel + m.levelsGained}` : m.charLevel}` : ''}`] : []),
    ...(m.npcs.length ? [`Met ${m.npcs.join(', ')}`] : [])
  ].join('\n')
  // Maps aren't their own items in the item data, so the card is the map's
  // name and run, with its poe.ninja price when it has one.
  // A PoE 2 league castle is no item: its name and run, no price look-up.
  return skippedRow(m) || !runIsItem(m) ? { name: m.name, note: run, noPrice: true, noMenu: true } : { name: item, note: run, noMenu: true }
}
// An area's name isn't an item's, so the card is the name and the death.
function deathTip (d: DeathRecord): ItemTipRef {
  return { name: d.name, note: `Died at ${clockTime(d.at)}\n${d.character}`, noPrice: true, noMenu: true }
}
function readTip (r: IncomeRow): string {
  if (r.sales != null) {
    const what = `${r.sales} ${r.sales === 1 ? 'sale' : 'sales'} on the trade site`
    const when = r.since != null ? ` between ${clockTime(r.since)} and ${clockTime(r.at)}` : `, the last at ${clockTime(r.at)}`
    const unpriced = r.unpriced ? `
${r.unpriced} without a price left out.` : ''
    return `${what}${when}: ${signed(r.chaos, r.rate)}.${unpriced}
PoE 2 has no stash reads, so what you sold stands in for your loot.`
  }
  const since = r.since != null ? ` since the read at ${clockTime(r.since)}` : ''
  return r.purchase
    ? `Stash read at ${clockTime(r.at)}. Marked as a purchase: what was spent is left out of profit.`
    : `Stash read at ${clockTime(r.at)}: your stash's value changed by ${signed(r.chaos, r.rate)}${since}.`
}
// The app's own tooltip card, not the browser's.
const tipOwner = {}
function tip (e: MouseEvent, text: string) { showHelp(tipOwner, e.currentTarget as HTMLElement, text) }
function untip () { hideHelp(tipOwner) }
onUnmounted(untip)
</script>
<style module>
.grid {
  display: grid;
  grid-template-columns: 3rem minmax(0, 1fr) 1.75rem 3.25rem;
  gap: 8px;
  align-items: baseline;
}
.mapRow { cursor: pointer; }
.unfold { margin-left: 6px; }
/* Four fixed summary cells (pick a2 A). */
.cells { flex: 1; min-width: 0; display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); border: 1px solid var(--w-line); border-radius: var(--w-r-sm); }
.cells > div { display: flex; flex-direction: column; padding: 3px 8px; white-space: nowrap; overflow: hidden; }
.cells > div + div { border-left: 1px solid var(--w-line-soft); }
.k { font-size: var(--w-fs-xs); color: var(--w-dim); }
/* The map time over a hairline pace bar (pick a3 A). */
.pace { display: grid; justify-items: end; gap: 2px; text-align: right; }
.track { position: relative; display: block; width: 100%; max-width: 40px; height: 2px; background: var(--w-line); text-decoration: none; margin-bottom: 2px; }
.track i { position: absolute; top: 0; bottom: 0; }
.track u { position: absolute; left: 50%; top: -2px; width: 1px; height: 6px; background: var(--w-dim); }
.fast { background: var(--w-up); }
.slow { background: var(--w-warn); }
.even { background: var(--w-dim); }
.skull { font-size: 0.8em; }
.sel { box-shadow: inset 2px 0 0 var(--w-accent); background: var(--w-accent-soft); }
.day {
  display: flex;
  width: 100%;
  text-align: left;
  cursor: pointer;
  align-items: baseline;
  gap: 8px;
  margin-top: 8px;
  padding: 2px 0 3px;
  border-bottom: 1px solid var(--w-line-strong);
}
.day:first-child { margin-top: 0; }
.day:hover .fold { color: var(--w-fg); }
.dayTitle { font-size: 1.05em; }
.char { padding: 4px 0 1px; color: var(--w-accent); opacity: 0.8; }
.mech {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  vertical-align: middle;
  margin-left: 4px;
  padding: 0 5px;
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm, 2px);
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  line-height: 1.4;
}
/* A stash read: a thin line between maps, not a row of its own weight. */
.read {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 2px 0;
}
.read::before {
  content: "";
  flex: 0 0 3rem;
  border-top: 1px dashed var(--w-line-strong);
}
</style>
