<template>
  <div data-night-card :class="$style.card">
    <div :class="$style.head">
      <span class="w-head-font w-accent" :class="$style.title">{{ title }}</span>
      <!-- When it began, so "1 map" reads right next to a list of earlier ones. -->
      <span class="w-dim text-xs w-num" data-night-span>{{ live ? `since ${clock(story.startedAt)}` : `${clock(story.startedAt)} → ${clock(story.endedAt)}` }}</span>
      <span class="ml-auto text-xs w-num">{{ formatDuration(played) }} · {{ story.maps.length }} {{ story.maps.length === 1 ? 'map' : 'maps' }}</span>
    </div>
    <div :class="$style.strip" data-night-strip>
      <span v-for="(p, i) in story.strip" :key="i"
        :class="[p.afk ? $style.afk : p.skipped ? $style.skipped : p.map == null ? $style.out : $style.map, { [$style.pick]: pickable && p.map != null, [$style.sel]: p.map != null && story.maps[p.map].enteredAt === selected }]"
        :style="{ flexGrow: p.ms }" @mouseenter="tip($event, partTitle(p))" @mouseleave="untip"
        @click="p.map != null && pickable && emit('pick', story.maps[p.map].enteredAt)" />
      <span v-for="(x, i) in deathMarks" :key="'d' + i" :class="$style.death" :style="{ left: `${x}%` }" />
    </div>
    <div :class="$style.totals" class="w-num" data-night-totals>
      <span v-if="profit" @mouseenter="tip($event, profit.from)" @mouseleave="untip"><span class="w-dim">Profit</span> <span :class="profit.chaos >= 0 ? 'w-up' : 'w-down'">{{ signed(profit.chaos) }}</span></span>
      <span v-if="perHour != null" @mouseenter="tip($event, hoursTip)" @mouseleave="untip">{{ formatChaos(perHour, story.divine) }}<span class="w-dim">/h</span></span>
      <span v-if="perMap != null" data-night-per-map @mouseenter="tip($event, PER_MAP_TIP)" @mouseleave="untip"><span class="w-dim">Per map</span> {{ signed(perMap) }}</span>
      <span v-if="story.maps.length"><span class="w-dim">Avg map</span> {{ formatClock(story.mapMs / story.maps.length) }}</span>
      <span v-if="mapsPerHour != null"><span class="w-dim">Maps/h</span> {{ mapsPerHour }}</span>
      <span v-for="r in outRows" :key="r.label" :data-night-out="r.label" @mouseenter="tip($event, OUT_TIPS[r.label])" @mouseleave="untip"><span class="w-dim">{{ r.label }}</span> {{ formatDuration(r.ms) }}</span>
      <span v-if="(story.afkMs ?? 0) >= 60_000" @mouseenter="tip($event, AFK_TIP)" @mouseleave="untip"><span class="w-dim">AFK</span> {{ formatDuration(story.afkMs!) }}</span>
      <span v-if="story.longestBreakMs && story.longestBreakMs >= 60_000"><span class="w-dim">Longest break</span> {{ formatClock(story.longestBreakMs) }}</span>
      <span><span class="w-dim">Deaths</span> {{ story.deathsAt.length }}</span>
      <RateTimePick :class="$style.ratePick" />
    </div>
    <div v-if="story.levelUps?.length" :class="$style.line" class="w-num" data-night-levels>
      <span v-for="l in story.levelUps" :key="l.char"><span class="w-dim">{{ story.levelUps.length > 1 ? l.char : 'Level' }}</span> {{ l.from }} → {{ l.to }}</span>
    </div>
    <div v-if="story.best" :class="$style.line" class="w-num" data-night-best>
      <span :class="$style.best"><img v-if="bestArt" :src="bestArt" alt="" draggable="false" :class="$style.bestArt"><span v-else class="w-accent">★</span> <span v-item-tip="{ name: bestItem(story.best) }">{{ story.best.name }}</span> · {{ formatChaos(story.best.chaos, story.divine) }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted } from 'vue'
import { hideHelp, showHelp } from '../ui/help-tip'
import { nightRateMs, playedMs } from './night-rate'
import { leftOutText, RATE_TIME_WHERE } from '../shared/rate-time'
import { rateTime } from '../shared/rate-time-now'
import RateTimePick from '../shared/RateTimePick.vue'
import { clockTime } from './history-days'
import { formatChaos, formatClock, formatDuration, formatSigned } from '../ui/format'
import { bestItem, outOfMapsRows } from './story'
import { itemArt } from '../ui/game-icons'
import type { NightStory, StripPart } from './story'
import { vItemTip } from '../ui'
import { areaRules } from '../shared/area-rules'

const props = defineProps<{
  story: NightStory
  live?: boolean
  title: string
  // Profit from Farming sessions inside the night, used when the stash reader
  // didn't read. In PoE 2, your sales in the night (`from` says so, and
  // `perMap` adds the per map figure: PoE 2's analytics have no map rows).
  farm?: { chaos: number, sessions: number, from?: string, perMap?: true } | null
  // Map segments can be clicked (Session analytics: opens that map's row).
  pickable?: boolean
  // The map shown as picked, by when you entered it.
  selected?: number | null
}>()
const emit = defineEmits<{ pick: [enteredAt: number] }>()

// Time played: AFK left out.
const played = computed(() => playedMs(props.story))
// Per hour counts what the Per hour setting counts (shared/rate-time.ts), as
// Net worth's and Ctrl+Space's do.
const rateHours = computed(() => nightRateMs(props.story, rateTime()) / 3_600_000)
const hoursTip = computed(() => `Per hour of ${formatDuration(rateHours.value * 3_600_000)}: ${props.story.hubMs == null && rateTime() === 'play' ? 'hideout time not recorded for this session' : leftOutText(rateTime())}\n${RATE_TIME_WHERE}`)
const profit = computed(() => {
  if (props.story.profitChaos != null) return { chaos: props.story.profitChaos, from: 'From stash reads (Net worth)' }
  if (props.farm?.from) return { chaos: props.farm.chaos, from: props.farm.from }
  if (props.farm) return { chaos: props.farm.chaos, from: `From Farming's loot, ${props.farm.sessions} ${props.farm.sessions === 1 ? 'session' : 'sessions'}` }
  return null
})
const perHour = computed(() => {
  const hours = rateHours.value
  return profit.value && hours >= 0.25 ? profit.value.chaos / hours : null
})
// PoE 2: profit over the maps run (sales can't be pinned on one map).
const perMap = computed(() => props.farm?.perMap && profit.value && props.story.maps.length ? profit.value.chaos / props.story.maps.length : null)
const PER_MAP_TIP = 'What sold during the session, shared out over its maps'
const mapsPerHour = computed(() => {
  const hours = rateHours.value
  // A night of bosses or Delve only has no maps to count.
  return hours >= 0.25 && props.story.maps.length ? (props.story.maps.length / hours).toFixed(1) : null
})
const deathMarks = computed(() => {
  // The strip is drawn by the clock, AFK included.
  const span = props.story.endedAt - props.story.startedAt
  return span > 0 ? props.story.deathsAt.map(at => Math.min(100, Math.max(0, (at - props.story.startedAt) / span * 100))) : []
})

// The night's biggest drop shows its own art, the star where it has none.
const bestArt = computed(() => props.story.best ? itemArt({ name: bestItem(props.story.best) }) : null)
const OUT_TIPS = {
  'Hideout': 'Hideout and town, AFK left out',
  'Other': 'Out of maps but not in the hideout: Delve, Heist, the lab, bosses, vaults, game closed. AFK left out',
  'Out of maps': "Hideout, town, vaults and anything else that isn't a map, AFK left out"
}
const outRows = computed(() => outOfMapsRows(props.story))
const AFK_TIP = 'AFK in the game, left out of the time played. 15 minutes AFK ends the session'

// The app's own tooltip card, not the browser's.
const tipOwner = {}
function tip (e: MouseEvent, text: string) {
  showHelp(tipOwner, e.currentTarget as HTMLElement, text)
}
function untip () { hideHelp(tipOwner) }
onUnmounted(untip)

function tier (level: number, name?: string): string {
  // PoE 2's waystone tiers (shared/area-rules.ts); PoE 1 as it was.
  const r = areaRules()
  if (r) return r.tierText(level, name)
  return level >= 68 && level <= 83 ? `T${level - 67}` : `level ${level}`
}
function partTitle (p: StripPart): string {
  if (p.afk) return `AFK · ${formatClock(p.ms)}`
  if (p.skipped) return `Vault, counted as time out of maps · ${formatClock(p.ms)}`
  if (p.map == null) return `Out of maps · ${formatClock(p.ms)}`
  const m = props.story.maps[p.map]
  const deaths = m.deaths ? ` · ${m.deaths} ${m.deaths === 1 ? 'death' : 'deaths'}` : ''
  return `${m.name} ${tier(m.level, m.name)} · ${formatClock(m.mapMs)} in the map${deaths}`
}
// The same clock as Map history's rows.
const clock = clockTime
function signed (chaos: number): string {
  return formatSigned(chaos, x => formatChaos(x, props.story.divine))
}
</script>

<style module>
.head { display: flex; align-items: baseline; gap: 8px; padding: 4px var(--w-pad) 0; }
.title { font-size: 1.1em; }
.strip {
  position: relative;
  display: flex;
  gap: 1px;
  height: 18px;
  margin: 6px var(--w-pad) 2px;
}
.map { min-width: 2px; background: var(--w-accent); opacity: 0.75; }
.map:hover { opacity: 1; }
.pick { cursor: pointer; }
.sel { opacity: 1; outline: 2px solid var(--w-fg); outline-offset: 1px; position: relative; z-index: 1; }
.out {
  min-width: 1px;
  background: repeating-linear-gradient(90deg, var(--w-line) 0 3px, transparent 3px 6px);
}
.skipped { min-width: 1px; background: var(--w-line); opacity: 0.45; }
.afk { min-width: 1px; }
.death {
  position: absolute;
  top: -3px;
  bottom: -3px;
  width: 2px;
  background: var(--w-down);
  pointer-events: none;
  z-index: 2;
}
.ratePick { margin-left: auto; }
.totals {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 12px;
  padding: 6px var(--w-pad) 0;
}
.best { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px; min-width: 0; }
.bestArt { width: var(--w-icon-sm); height: var(--w-icon-sm); object-fit: contain; flex: none; }
.line { display: flex; flex-wrap: wrap; gap: 2px 12px; padding: 3px var(--w-pad) 0; }
.card { padding-bottom: 6px; }
</style>
