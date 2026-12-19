<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false" :readonly="true">
    <!-- Only after a death this session. The game logs no killer and no mods: see death-log.ts. -->
    <DockItem id="death-recap" title="Death recap" :show="store.sessionDeaths.value > 0"
      :badge="store.sessionDeaths.value || null" tone="down" :wake="store.sessionDeaths.value" :wm-id="config.wmId"
      card-width="27rem" :menu="dockMenu">
      <template #card>
        <div v-if="last" data-death-card>
          <div style="padding: 4px var(--w-pad) 0;">
            <div class="w-head-font w-accent" :class="$style.cardName">{{ last.name }}</div>
            <div class="w-dim text-xs">{{ subText(last) }}</div>
          </div>
          <div :class="$style.facts">
            <div>
              <div :class="{ 'w-down': last.nth > 1 }" class="font-semibold">{{ ordinal(last.nth) }} death</div>
              <div class="w-dim text-xs">in this {{ last.runKey ? 'map' : 'area' }}</div>
            </div>
            <div>
              <div class="font-semibold w-num">{{ shortTime(last.sinceEnterMs) }}</div>
              <div class="w-dim text-xs">{{ last.returned ? 'after coming back' : 'after entering' }}</div>
            </div>
            <div v-if="last.voice" class="min-w-0">
              <div class="font-semibold w-trunc">{{ last.voice.name }}</div>
              <div class="w-dim text-xs">last voice, {{ shortTime(last.voice.msBefore) }} before</div>
            </div>
          </div>
          <DeathMods v-if="last.runKey" :run="runOf(last)" />
          <div :class="$style.more">
            <div v-for="d in earlier" :key="d.id" class="flex gap-2 w-dim text-xs">
              <span class="flex-1 w-trunc" style="color: var(--w-fg);">{{ d.name }}</span>
              <span>{{ ordinal(d.nth) }} death</span>
              <span class="w-num">{{ whenText(d.at) }}</span>
            </div>
            <button type="button" class="w-accent text-xs text-left" data-death-open @click="openLog">All deaths and mods you die to</button>
          </div>
        </div>
      </template>
    </DockItem>
    <WPanel :title="config.wmTitle || 'Death recap'" width="60rem" max-height="80vh">
      <template v-if="store.loadError.value" #banner>
        <WBanner>Couldn't read your saved deaths: {{ store.loadError.value }}</WBanner>
      </template>
      <template v-if="characters.length > 1" #actions>
        <WSelect v-model="character" class="mr-1" :options="characterOptions" />
      </template>
      <WEmpty v-if="!store.deaths.value.length" icon="fas fa-skull" :art="{ item: 'Portal Scroll' }">
        No deaths saved yet. They're read from the game's log as they happen.
      </WEmpty>
      <div v-else :class="$style.columns">
        <div :class="$style.left">
          <div class="w-group-label">Deaths</div>
          <!-- Day headings like Map history (pick r3); rows keep the time only. -->
          <template v-for="day in days" :key="day.key">
            <div :class="$style.day" data-death-day>
              <span class="w-head-font w-accent" :class="$style.dayTitle">{{ day.title }}</span>
              <span v-if="day.date" class="w-dim text-xs">{{ day.date }}</span>
              <span class="ml-auto text-xs w-num w-down" :title="`${day.deaths} ${day.deaths === 1 ? 'death' : 'deaths'}`"><i class="fas fa-skull" :class="$style.dayIcon" /> {{ day.deaths }}</span>
            </div>
            <template v-for="d in day.rows" :key="d.id">
              <button type="button" :class="[$style.death, { [$style.on]: selected?.id === d.id }]" data-death-row @click="picked = d.id">
                <div class="flex items-center gap-2">
                  <span class="flex-1 w-trunc font-semibold">{{ d.name }}</span>
                  <!-- How sure the mods are, as one pip (pick r1): the word is its tip. -->
                  <span v-if="pipOf(d)" :class="[$style.pip, $style[pipOf(d)!.level]]" :title="pipOf(d)!.tip" :aria-label="pipOf(d)!.tip" :data-death-pip="pipOf(d)!.level" />
                </div>
                <div class="w-dim text-xs">{{ rowText(d) }}</div>
              </button>
              <div v-if="selected?.id === d.id && d.runKey" :class="$style.detail"><DeathMods :run="runOf(d)" /></div>
            </template>
          </template>
          <button v-if="shown.length > visible.length" type="button" class="w-accent text-xs" :class="$style.showMore" @click="limit += ROW_PAGE">
            Show more ({{ shown.length - visible.length }} older)
          </button>
        </div>
        <div class="min-w-0">
          <div class="flex items-baseline gap-2 w-group-label">
            <span class="flex-1">Mods you die to</span>
            <span class="w-dim text-xs" style="text-transform: none;">From {{ noun }}s you checked</span>
          </div>
          <!-- Each bar has a tick at your usual rate (pick r2); its words are the bar's tip. -->
          <div v-for="r in stats.rows" :key="r.matcher" :class="$style.stat" data-death-stat>
            <div class="flex gap-2">
              <span class="flex-1">{{ r.matcher }}</span>
              <span class="font-semibold whitespace-nowrap w-num" :title="`${r.deaths} ${r.deaths === 1 ? 'death' : 'deaths'} in ${r.maps} checked ${r.maps === 1 ? noun : `${noun}s`}`">{{ modCountText(r.deaths, r.maps, noun) }}</span>
            </div>
            <div :class="$style.bar" :title="usualTip"><div :class="$style.fill" :style="{ width: `${barPercent(r.rate)}%` }" /><span :class="$style.usual" :style="{ left: `${barPercent(stats.usual)}%` }" data-death-usual /></div>
          </div>
          <div v-if="!stats.rows.length" class="w-dim text-xs" :class="$style.stat">
            <template v-if="stats.maps">{{ stats.maps }} checked {{ stats.maps === 1 ? noun : `${noun}s` }} and {{ stats.deaths }} {{ stats.deaths === 1 ? 'death' : 'deaths' }} so far <WInfo text="A mod shows here once it has 2 deaths and beats your usual rate." /></template>
            <template v-else-if="poe2">Nothing yet. This fills in as you check waystones before opening them, then die in their maps.</template>
            <template v-else>Nothing yet. This fills in as you check maps before opening them, then die in them.</template>
          </div>
        </div>
      </div>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetDeathRecapSpec } from '../widget-specs'
import { initDeathRecapWidget } from './widget'

export default { widget: widgetDeathRecapSpec }
</script>

<script setup lang="ts">
import { computed, inject, onUnmounted, shallowRef } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { parseClipboard } from '@/parser'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WBanner, WEmpty, WInfo, WPanel, WSelect } from '../ui'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { hideWhilePlaying, showWithOverlay } from '../dock/dock'
import { followGameLog } from '../shared/game-log'
import { activeGame } from '../game'
import { hostRequest } from '../shared/host'
import { TooltipMatcher } from '../map-mods/tooltip-parse'
import { allAreaMods } from '../map-mods/data'
import DeathMods from './DeathMods.vue'
import { parseAreaModLines } from './area-list'
import { DeathTracker, modDeathStats, ordinal, shortTime, usualText, whenText } from './death-log'
import { barPercent, deathDays, modCountText, modPip } from './death-view'
import { formatTimeOfDay } from '../ui/format'
import type { AreaRules, DeathRecord, LogEvents, MapCheck, MapEntry, RunRecord } from './death-log'
import type { Poe2DeathRules } from './poe2/rules'
import { checkFromItem, useDeathRecap } from './store'
import type { DeathRecapWidget } from './widget'

const props = defineProps<{ config: DeathRecapWidget }>()
const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  Object.assign(props.config, initDeathRecapWidget(props.config.wmId))
}
hideWhilePlaying(props.config)

const store = useDeathRecap()
store.load()

// PoE 2: its own map rules and waystone matching (poe2/rules.ts), loaded
// before the log is read.
const poe2 = activeGame.value === 'poe2'
const noun = poe2 ? 'waystone' : 'map'
let poe2Rules: Poe2DeathRules | null = null

let live = false
// A line can be in the tail and also queued live while the tail was loading.
let tailLines = new Set<string>()
const events: LogEvents = {
  onMap: (map) => {
    store.enterMap(map, live, poe2Rules?.match)
    // The on-screen list reader knows PoE 1's map mods only.
    if (live && !poe2) readModList(map)
  },
  onDeath: (death) => { store.addDeath(death) }
}
let tracker = new DeathTracker(events)

// The game's own mod list, read off the screen after the map has drawn. It only
// looks: nothing goes to the game. No list (collapsed) means the check stands.
// Main does the waiting, so the overlay's page has no timers waking it in a map.
const READ_WAITS_MS = [3000, 5000]
let matcher: TooltipMatcher | null = null
let readToken = 0
let ocrMissing = false
onUnmounted(() => { readToken++ })

function readModList (map: MapEntry) {
  const token = ++readToken
  if (ocrMissing || store.runByKey.value.get(map.key)?.match === 'screen') return
  const here = () => token === readToken && tracker.currentKey === map.key
  const attempt = async (i: number) => {
    let lines: string[] | null = null
    try {
      const read = await hostRequest('area-mods-read', { delayMs: READ_WAITS_MS[i] }, 20_000)
      // No OCR files: the checks still work. Other failures get the next try.
      if (read.ocrMissing) ocrMissing = true
      lines = read.lines
    } catch {}
    if (ocrMissing || !here()) return
    if (lines) {
      matcher ??= new TooltipMatcher(allAreaMods())
      const { mods, weak } = parseAreaModLines(lines, matcher)
      if (mods.length || weak.length) store.readFromScreen(map, mods, weak)
    }
    // Always both tries: a tooltip can hide part of the list on one of them.
    if (i + 1 < READ_WAITS_MS.length) await attempt(i + 1)
  }
  attempt(0).catch(() => {})
}

// The tail gives what happened while the app was closed, and where you are now.
const follow = () => followGameLog({
  since: () => null,
  onTail: (tail) => {
    live = false
    tailLines = new Set(tail.lines)
    for (const line of tail.lines) tracker.feed(line, Date.now())
  },
  onLines: (lines) => {
    live = true
    for (const { line, at } of lines) {
      if (!tailLines.delete(line)) tracker.feed(line, at)
    }
  }
})
// PoE 2 starts following after setup, outside the component's scope: stopped by hand.
let unmounted = false
let stopFollow: (() => void) | null = null
onUnmounted(() => { unmounted = true; stopFollow?.() })
// Waystones checked before PoE 2's rules are in wait for them.
const waitingChecks: MapCheck[] = []
function loadPoe2 () {
  import('./poe2/rules')
    .then(m => m.loadPoe2DeathRules())
    .then(rules => {
      if (unmounted) return
      poe2Rules = rules
      tracker = new DeathTracker(events, rules.areas satisfies AreaRules)
      for (const check of waitingChecks.splice(0)) addCheck(check)
      stopFollow = follow()
    })
    .catch(e => {
      console.warn('[death-recap] PoE 2 rules did not load, trying again', e)
      if (!unmounted) setTimeout(loadPoe2, 30_000)
    })
}
if (poe2) {
  loadPoe2()
} else {
  follow()
}

// Every way of reading a map counts: the map check, price check and item info.
const items = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (!e.clipboard.startsWith(poe2 ? 'Item Class: Waystones' : 'Item Class: Maps')) return
  const item = parseClipboard(e.clipboard).unwrapOr(null)
  const check = item && checkFromItem(item, Date.now())
  if (!check) return
  const placed = { ...check, position: e.position }
  if (poe2 && !poe2Rules) waitingChecks.push(placed)
  else addCheck(placed)
})
onUnmounted(() => { items.abort() })
function addCheck (check: MapCheck) {
  if (poe2Rules) check.unknown = check.unknown.map(poe2Rules.clean)
  store.addCheck(check)
}

const last = computed(() => store.deaths.value[0] ?? null)
const earlier = computed(() => store.deaths.value.slice(1, 3))

function runOf (d: DeathRecord): RunRecord | null {
  return d.runKey ? store.runByKey.value.get(d.runKey) ?? null : null
}
function pipOf (d: DeathRecord) {
  return modPip(runOf(d), !!d.runKey, poe2)
}
function tierText (d: DeathRecord) {
  const tier = runOf(d)?.tier
  return tier ? `T${tier}` : `Level ${d.level}`
}
function subText (d: DeathRecord) {
  return `${tierText(d)} · ${whenText(d.at)} · ${d.character}`
}
// The day is its heading: the row keeps the time.
function rowText (d: DeathRecord) {
  const when = d.nth > 1 ? `${ordinal(d.nth)} here` : `${shortTime(d.sinceEnterMs)} in`
  const voice = d.voice ? ` · ${d.voice.name}, ${shortTime(d.voice.msBefore)} before` : ''
  return `${formatTimeOfDay(d.at)} · ${tierText(d)} · ${when}${voice}`
}

const ALL = ''
const character = shallowRef(ALL)
const characters = computed(() => [...new Set(store.deaths.value.map(d => d.character))])
const characterOptions = computed(() => [
  { value: ALL, label: 'All characters' },
  ...characters.value.map(c => ({ value: c, label: c }))
])
const shown = computed(() => store.deaths.value
  .filter(d => character.value === ALL || d.character === character.value))

// The panel stays mounted while hidden, so it doesn't draw every saved death.
const ROW_PAGE = 100
const limit = shallowRef(ROW_PAGE)
const visible = computed(() => shown.value.slice(0, limit.value))

const picked = shallowRef<string | null>(null)
const selected = computed(() => shown.value.find(d => d.id === picked.value) ?? shown.value[0] ?? null)

const stats = computed(() => modDeathStats(store.runs.value, shown.value))
const usualTip = computed(() => `Your usual rate (the tick): ${usualText(stats.value.usual, noun)}. Only mods above it show.`)
// Read when the list draws: a list open over midnight gets new headings on its next change.
const days = computed(() => deathDays(visible.value, shown.value))

function openLog () {
  showWithOverlay(wm, props.config.wmId)
}
const dockMenu = computed<DockMenuAction[]>(() => [{
  label: 'All deaths',
  icon: 'fas fa-list',
  action: openLog
}])
</script>

<style module>
.cardName { font-size: 1.15em; }
.facts {
  display: flex;
  gap: 18px;
  margin-top: 6px;
  padding: 7px var(--w-pad);
  border-top: 1px solid var(--w-line);
  border-bottom: 1px solid var(--w-line);
}
.more {
  display: flex;
  flex-direction: column;
  gap: 3px;
  margin-top: 6px;
  padding: 6px var(--w-pad) 2px;
  border-top: 1px solid var(--w-line);
}
.columns {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
}
.left { border-right: 1px solid var(--w-line); min-width: 0; }
.death {
  display: block;
  width: 100%;
  padding: 7px var(--w-pad);
  text-align: left;
  border-top: 1px solid var(--w-line-soft);
}
.death:hover, .on { background: var(--w-panel-2); }
.detail { background: var(--w-panel-2); padding-bottom: 8px; }
.pip { flex: none; width: 10px; height: 10px; border-radius: 50%; border: 1px solid var(--w-gold, var(--w-accent)); }
.pip.full { background: var(--w-gold, var(--w-accent)); box-shadow: 0 0 4px color-mix(in srgb, var(--w-gold, var(--w-accent)) 50%, transparent); }
.pip.half { background: linear-gradient(90deg, var(--w-gold, var(--w-accent)) 50%, transparent 50%); }
.pip.none { border-color: var(--w-faint, var(--w-dim)); }
.day { display: flex; align-items: baseline; gap: 8px; padding: 8px var(--w-pad) 3px; border-top: 1px solid var(--w-line); }
.dayTitle { font-size: 1.05em; }
.dayIcon { font-size: 0.8em; }
.showMore { display: block; width: 100%; padding: 7px var(--w-pad); text-align: left; }
.stat { padding: 7px var(--w-pad); border-top: 1px solid var(--w-line-soft); }
.bar { position: relative; height: 4px; margin-top: 5px; border-radius: var(--w-r-sm); background: var(--w-panel-3); }
.usual { position: absolute; top: -3px; bottom: -3px; width: 2px; margin-left: -1px; background: var(--w-fg); }
.fill { height: 4px; border-radius: var(--w-r-sm); background: var(--w-down); }
</style>
