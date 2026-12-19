<template>
  <div data-night-card :class="$style.card">
    <div :class="$style.head">
      <span class="w-head-font w-accent" :class="$style.title">{{ title }}</span>
      <!-- When it began, so "1 map" reads right next to a list of earlier ones. -->
      <span class="w-dim text-xs w-num" data-night-span>{{ live ? `since ${clock(story.startedAt)}` : `${clock(story.startedAt)} → ${clock(story.endedAt)}` }}</span>
      <span class="ml-auto text-xs w-num">{{ formatDuration(played) }} · {{ story.maps.length }} {{ story.maps.length === 1 ? 'map' : 'maps' }}</span>
      <!-- The dock card's settings cog (WidgetSessionStory). -->
      <slot name="head" />
    </div>
    <div :class="$style.strip" data-night-strip>
      <span v-for="(p, i) in story.strip" :key="i"
        :class="[p.afk ? $style.afk : p.skipped ? $style.skipped : p.map == null ? $style.out : $style.map, { [$style.pick]: pickable && p.map != null, [$style.sel]: p.map != null && story.maps[p.map].enteredAt === selected }]"
        :style="{ flexGrow: p.ms }" @mouseenter="tip($event, partTitle(p))" @mouseleave="untip"
        @click="p.map != null && pickable && emit('pick', story.maps[p.map].enteredAt)" />
      <span v-for="(x, i) in deathMarks" :key="'d' + i" :class="$style.death" :style="{ left: `${x}%` }" />
    </div>
    <!-- Ten tiles, label over value, always in the same places (pick s1 B);
         one the session hasn't got shows a dash. -->
    <div :class="$style.tiles" class="w-num" data-night-totals>
      <div v-for="t in tiles" :key="t.key" :class="$style.tile" :data-night-tile="t.key" :data-night-out="t.key === 'out' || t.key === 'other' ? t.label : undefined"
        :data-night-per-map="t.key === 'perMap' ? '' : undefined" @mouseenter="tileTip(t) && tip($event, tileTip(t))" @mouseleave="untip">
        <span class="w-dim w-trunc" :class="$style.k">{{ t.label }}</span>
        <span :class="[$style.v, toneOf(t)]"><WPriceText v-if="t.value != null && (t.kind === 'chaos' || t.kind === 'signed')" :text="tileText(t)" /><template v-else>{{ tileText(t) }}</template></span>
      </div>
    </div>
    <div :class="$style.rateRow"><RateTimePick /></div>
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
import { bestItem } from './story'
import { nightTiles } from './night-tiles'
import type { NightTile } from './night-tiles'
import WPriceText from '../ui/WPriceText.vue'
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
const tiles = computed(() => nightTiles(props.story, profit.value?.chaos ?? null, rateHours.value))
// PoE 2: sales can't be pinned on one map, so they are shared out over the maps run.
const PER_MAP_TIP = 'What sold during the session, shared out over its maps'
const PER_MAP_TIP_STASH = 'Profit shared out over the maps run'
const DASH = '\u2014'
function tileText (t: NightTile): string {
  if (t.value == null) return DASH
  switch (t.kind) {
    case 'signed': return signed(t.value)
    case 'chaos': return formatChaos(t.value, props.story.divine)
    case 'duration': return formatDuration(t.value)
    case 'clock': return formatClock(t.value)
    case 'rate': return t.value.toFixed(1)
    default: return String(t.value)
  }
}
function toneOf (t: NightTile): string | undefined {
  if (t.value == null) return 'w-faint'
  if (t.key === 'profit' || t.key === 'perMap') return t.value >= 0 ? 'w-up' : 'w-down'
  if (t.key === 'deaths' && t.value > 0) return 'w-down'
  return undefined
}
function tileTip (t: NightTile): string {
  switch (t.key) {
    case 'profit': return profit.value?.from ?? 'No stash read or sales this session'
    case 'perHour': return hoursTip.value
    case 'perMap': return props.farm?.perMap ? PER_MAP_TIP : PER_MAP_TIP_STASH
    case 'out': case 'other': return OUT_TIPS[t.label as keyof typeof OUT_TIPS]
    case 'afk': return AFK_TIP
    case 'break': return 'Longest break: the longest time out of maps between two maps'
    case 'mapsPerHour': return hoursTip.value
    default: return ''
  }
}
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
/* Two rows of five, each tile the same width whatever it holds. */
.tiles {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 4px;
  padding: 6px var(--w-pad) 0;
}
.tile {
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 2px 6px 3px;
  border: 1px solid var(--w-line-soft, var(--w-line));
  background: color-mix(in srgb, var(--w-fg) 3%, transparent);
}
.k { font-size: var(--w-fs-xs, 11px); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.v { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.rateRow { display: flex; justify-content: flex-end; padding: 4px var(--w-pad) 0; }
.best { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px; min-width: 0; }
.bestArt { width: var(--w-icon-sm); height: var(--w-icon-sm); object-fit: contain; flex: none; }
.line { display: flex; flex-wrap: wrap; gap: 2px 12px; padding: 3px var(--w-pad) 0; }
.card { padding-bottom: 6px; }
</style>
