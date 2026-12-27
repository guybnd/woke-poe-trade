<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false" :readonly="true" @open="onOpen">
    <!-- With the campaign tracker placed, the run time is in its icon. -->
    <DockItem :menu="dockMenu" id="run-timer" title="Run timer" :show="!docked && !!run && !run.finished"
      :badge="delta != null ? formatDelta(delta) : null" :tone="delta == null ? 'accent' : delta <= 0 ? 'up' : 'down'"
      :wm-id="config.wmId" card-width="17rem" @open-change="cardShown = $event">
      <template #card>
        <div v-if="run" class="flex flex-col gap-1" style="padding: 6px var(--w-pad) 8px;">
          <div class="w-head-font w-accent w-trunc">{{ R.label(run.act) }}<template v-if="run.zone"> · {{ run.zone }}</template></div>
          <div class="flex justify-between w-num"><span class="w-dim">Run</span><span>{{ formatClock(shownTotal) }}</span></div>
          <template v-if="town > 0">
            <div class="flex justify-between w-num"><span class="w-dim">Out of town</span><span>{{ formatClock(total - town) }}</span></div>
            <div class="flex justify-between w-num"><span class="w-dim">Town &amp; hideout</span><span>{{ formatClock(town) }}</span></div>
          </template>
          <div v-if="current" class="flex justify-between w-num"><span class="w-dim">Act</span>
            <span>{{ formatClock(current.segmentMs ?? 0) }}<span v-if="current.cmpSegmentMs != null" class="w-faint"> / {{ formatClock(current.cmpSegmentMs) }}</span></span></div>
          <div class="flex justify-between w-num"><span class="w-dim">Zone</span><span>{{ formatClock(total - run.zoneSinceMs) }}</span></div>
          <div v-if="delta != null" class="flex justify-between w-num"><span class="w-dim">vs {{ cmpLabel }}</span>
            <span :class="delta <= 0 ? 'w-up' : 'w-down'">{{ formatDelta(delta) }}</span></div>
          <div v-if="run.runningSince == null"><span class="w-chip" :class="$style.pausedChip"><i class="fas fa-pause" /> Paused</span></div>
        </div>
      </template>
    </DockItem>
    <!-- Docked with the panel shut there is nothing to show: no empty framed box. -->
    <div v-if="!docked || config.expanded" class="flex flex-col items-start gap-1">
      <!-- HUD strip: with the campaign tracker placed, its card has the run time. -->
      <div v-if="!docked" data-widget-drag data-w-strip :class="[$style.strip, paused && $style.paused]" :data-paused="paused || undefined">
        <template v-if="run">
          <span :class="$style.where" class="w-head-font w-accent w-trunc">
            {{ run.finished ? (R.isComplete(run) ? 'Campaign done' : 'Run ended') : R.label(run.act) }}<template v-if="!run.finished && run.zone"> · {{ run.zone }}</template>
          </span>
          <span :class="$style.sep" />
          <span><span :class="$style.k">Run</span> <span :class="$style.time" class="w-num">{{ formatClock(shownTotal) }}</span><i v-if="paused" class="fas fa-pause" :class="$style.pauseMark" title="Paused" /></span>
          <span v-if="town > 0" title="Run time in towns and hideouts; the rest is out of town"><span :class="$style.k">Town</span> <span class="w-num">{{ formatClock(town) }}</span></span>
          <span v-if="current">
            <span :class="$style.k">Act</span> <span class="w-num">{{ formatClock(current.segmentMs ?? 0) }}</span>
            <span v-if="current.cmpSegmentMs != null" class="w-num w-faint"> / {{ formatClock(current.cmpSegmentMs) }}</span>
          </span>
          <span v-if="delta != null" class="w-num" :class="delta <= 0 ? 'w-up' : 'w-down'">{{ formatDelta(delta) }}</span>
          <template v-if="!run.finished">
            <span :class="$style.sep" />
            <span class="w-dim">Zone <span class="w-num" style="color: var(--w-fg);">{{ formatClock(total - run.zoneSinceMs) }}</span></span>
          </template>
        </template>
        <!-- Not started: a stopwatch and the zone it starts in. -->
        <span v-else class="flex items-center gap-2" :title="`Campaign timer: starts on ${R.startZone}`" data-testid="run-timer-idle">
          <i class="fas fa-stopwatch w-faint" />
          <span :class="$style.where" class="w-head-font w-dim w-trunc">{{ cap(R.startZone) }}</span>
          <span v-if="!wm.active.value" class="w-chip" :class="$style.playChip"><i class="fas fa-play" /></span>
        </span>

        <span v-if="wm.active.value" class="flex items-center gap-0.5">
          <span :class="$style.sep" />
          <button v-if="!run || run.finished" class="w-icon-btn" title="Start a run now" @click="start"><i class="fas fa-play text-xs" /></button>
          <template v-else>
            <button class="w-icon-btn" :title="run.runningSince != null ? 'Pause' : 'Resume'" @click="togglePause">
              <i class="fas text-xs" :class="run.runningSince != null ? 'fa-pause' : 'fa-play'" />
            </button>
            <button class="w-icon-btn" :title="R.endTitle" @click="end"><i class="fas fa-flag-checkered text-xs" /></button>
          </template>
          <button class="w-icon-btn" :class="{ 'w-icon-btn--on': config.expanded }" title="Splits and past runs" @click="config.expanded = !config.expanded">
            <i class="fas text-xs" :class="config.expanded ? 'fa-chevron-up' : 'fa-list'" />
          </button>
        </span>
      </div>

      <!-- Splits panel -->
      <WPanel v-if="config.expanded" ref="panel" :keys="windowKeys.help" width="21rem" max-height="60vh">
        <template #title>
          <template v-if="reviewRun">{{ reviewRun.charName || 'Unknown' }}</template>
          <template v-else-if="run">Run<template v-if="run.charName"> · {{ run.charName }}<span class="w-dim"> ({{ run.className }})</span></template></template>
          <template v-else>Campaign runs</template>
        </template>
        <template v-if="docked" #actions>
          <button v-if="!run || run.finished" class="w-icon-btn" title="Start a run now" @click="start"><i class="fas fa-play text-xs" /></button>
          <template v-else>
            <button class="w-icon-btn" :title="run.runningSince != null ? 'Pause' : 'Resume'" @click="togglePause">
              <i class="fas text-xs" :class="run.runningSince != null ? 'fa-pause' : 'fa-play'" />
            </button>
            <button class="w-icon-btn" :title="R.endTitle" @click="end"><i class="fas fa-flag-checkered text-xs" /></button>
          </template>
          <button class="w-icon-btn" title="Close" @click="config.expanded = false"><i class="fas fa-times text-xs" /></button>
        </template>
        <template #tabs>
          <WTabs v-model="tab" :options="tabOptions" />
        </template>

        <!-- Leave town and hideout, or AFK, time out of every time here: Splits and
             Timeline alike. Lit with a tick: counted. Struck out: left out. -->
        <template v-if="tab === 'splits' || tab === 'timeline' || reviewRun">
          <div :class="$style.leave" data-testid="run-timer-leave" data-goto-spot="leave-out">
            <span class="w-faint">Count</span>
            <WChip v-for="c in leaveChips" :key="c.key" clickable :active="c.counted" :class="!c.counted && $style.chipOut"
              :data-leave="c.key" :aria-pressed="c.counted" :title="c.title" @click="toggleLeave(c.flag)">
              <i class="fas text-xs" :class="c.counted ? 'fa-check' : 'fa-ban'" aria-hidden="true" /> {{ c.label }}
            </WChip>
          </div>
          <div v-if="leaveNote" :class="$style.leaveNote" data-testid="run-timer-leave-note">{{ leaveNote }}</div>
        </template>

        <template v-if="tab === 'splits'">
          <div :class="$style.hero">
            <div>
              <div :class="$style.k">{{ heroLabel }}<span v-if="isApprox(run, leave)" :class="$style.tilde" :title="approxTitle">~</span></div>
              <div :class="$style.big" class="w-num" data-testid="run-timer-total">{{ formatClock(shownTotal) }}</div>
            </div>
            <div class="text-right">
              <div :class="$style.k">vs {{ cmpLabel }}<span v-if="cmpApprox" :class="$style.tilde" :title="approxTitle">~</span></div>
              <div v-if="delta != null" class="w-num" :class="delta <= 0 ? 'w-up' : 'w-down'" style="font-size: var(--w-fs-xl);">{{ formatDelta(delta) }}</div>
              <div v-else class="w-num w-faint" style="font-size: var(--w-fs-xl);">—</div>
            </div>
          </div>
          <div class="w-row w-row--head" :class="$style.grid">
            <span>Act</span><span class="text-right" title="Time spent in this act">Split</span><span class="text-right">Total</span><span class="text-right">±</span>
          </div>
          <template v-for="r in rows" :key="r.act">
            <div class="w-row" :class="[$style.grid, r.state === 'current' && $style.now, r.state === 'todo' && 'w-faint']">
              <span class="w-trunc">
                {{ R.label(r.act) }}
                <span v-if="r.state === 'current'" class="w-faint">now</span>
                <span v-else-if="r.level != null && r.state === 'done'" class="w-faint">lv {{ r.level }}</span>
              </span>
              <span class="text-right w-num" :class="r.gold ? $style.gold : (r.state === 'done' ? 'w-dim' : '')" :title="r.gold ? `Your best ${R.label(r.act)}` : undefined">
                <i v-if="r.gold" class="fas fa-crown" :class="$style.crown" />{{ r.segmentMs != null ? formatClock(r.segmentMs) : '' }}
              </span>
              <span class="text-right w-num" :class="r.state !== 'done' && 'w-faint'">
                {{ r.totalMs != null ? formatClock(r.totalMs) : (r.cmpTotalMs != null ? formatClock(r.cmpTotalMs) : '') }}
              </span>
              <span class="text-right w-num" :class="r.deltaMs == null ? 'w-faint' : (r.deltaMs <= 0 ? 'w-up' : 'w-down')">
                {{ r.deltaMs != null ? formatDelta(r.deltaMs) : '' }}
              </span>
            </div>
            <div v-for="m in (config.subSplits ? r.marks : [])" :key="m.id" class="w-row" :class="[$style.grid, $style.mark, m.totalMs == null && 'w-faint']">
              <span class="w-trunc">{{ m.label }}</span>
              <span />
              <span class="text-right w-num">{{ m.totalMs != null ? formatClock(m.totalMs) : (m.cmpTotalMs != null ? formatClock(m.cmpTotalMs) : '') }}</span>
              <span class="text-right w-num" :class="m.deltaMs == null ? 'w-faint' : (m.deltaMs <= 0 ? 'w-up' : 'w-down')">
                {{ m.deltaMs != null ? formatDelta(m.deltaMs) : '' }}
              </span>
            </div>
          </template>
        </template>

        <template v-else-if="tab === 'timeline' && run">
          <RunReview :run="run" :cmp="rawOf(cmp)" :cmp-label="cmpLabel" :live="recorder.current(run.id)" :leave="leave"
            :now-ms="run.finished ? null : total" :live-rev="recorder.rev.value" :now-area-id="run.finished ? null : run.areaId" />
        </template>

        <template v-else-if="reviewRun">
          <RunReview :run="reviewRun" :cmp="reviewCmp" :cmp-label="reviewCmpLabel" :live="recorder.current(reviewRun.id)" :leave="leave" />
        </template>

        <template v-else>
          <WEmpty v-if="!S.history.length" icon="fas fa-stopwatch">Finished and abandoned runs show here.</WEmpty>
          <template v-else>
            <div class="w-row w-row--head" :class="$style.histGrid">
              <span>Character</span><span class="text-right">Time</span><span class="text-right">Date</span><span />
            </div>
            <!-- Finished runs read as a list of times; quit runs fold below. -->
            <!-- Past runs (pick t5 A): gold PB seal and time, a race flag on the
                 run you race, the act a run was quit in as a chip. Remove is in
                 the hover ⋯ and the row's right-click menu. -->
            <template v-for="part in historyParts" :key="part.key">
              <WFoldHead v-if="part.key === 'quit'" fold="run-timer-quits" :class="$style.quitHead" data-testid="run-timer-quits">Quit early ({{ part.runs.length }})</WFoldHead>
              <template v-if="part.key !== 'quit' || quitsOpen">
                <div v-for="r in part.runs" :key="r.id" class="w-row cursor-pointer" :class="[$style.histGrid, cmp?.id === r.id && $style.now]"
                  data-run-row :title="rowTitle(r)" :data-tip-acts="runRowActs(rowState(r))" @click="openRun(r)" @contextmenu.prevent="openRowMenu(r, $event)">
                  <span class="w-trunc">
                    <template v-if="R.isComplete(r)">{{ r.charName || 'Unknown' }}</template>
                    <template v-else><span class="w-faint">{{ r.charName || 'Unknown' }}</span> <WChip :title="`Quit in ${R.label(r.act)}`">{{ R.label(r.act) }}</WChip></template>
                    <span v-if="r.className && R.isComplete(r)" class="w-faint"> {{ r.className }} {{ r.level ?? '' }}</span>
                    <span v-if="runRowMark(r.id, pb?.id, cmp?.id) === 'pb'" :class="$style.pbSeal" title="Personal best">PB</span>
                    <i v-else-if="runRowMark(r.id, pb?.id, cmp?.id) === 'racing'" :class="$style.raceFlag" class="fas fa-flag-checkered" title="Racing this run" />
                  </span>
                  <span class="text-right w-num" :class="!R.isComplete(r) ? 'w-faint' : pb?.id === r.id && $style.gold" :title="isApprox(r, leave) ? approxTitle : undefined"><span v-if="isApprox(r, leave)" :class="$style.tilde">~</span>{{ formatClock(R.runTotal(shownOf(r)) ?? lastSplit(shownOf(r))) }}</span>
                  <span class="text-right w-num w-dim">{{ formatDate(r.startedAt) }}</span>
                  <button type="button" class="w-icon-btn" :class="$style.rowMore" title="More" :aria-label="`More for ${r.charName || 'this run'}`" aria-haspopup="menu"
                    data-run-more @click.stop="openRowMenu(r, $event)"><i class="fas fa-ellipsis-h text-xs" /></button>
                </div>
              </template>
            </template>
          </template>
        </template>

        <template v-if="reviewRun" #footer>
          <WBackLink to="Runs" @back="reviewId = null" />
          <!-- The same marks as the Past runs rows (one look for PB and racing). -->
          <span v-if="pb?.id === reviewRun.id" class="ml-auto" :class="$style.pbSeal" title="Personal best">PB</span>
          <span v-else-if="cmp?.id === reviewRun.id" class="ml-auto w-dim" title="Racing this run"><i :class="$style.raceFlag" class="fas fa-flag-checkered" /> Racing</span>
          <button v-else-if="R.isComplete(reviewRun)" class="ml-auto w-accent hover:underline" @click="pickCompare(reviewRun)">Race this run</button>
        </template>
        <template v-else #footer>
          <span v-if="pbTotal != null"><i class="fas fa-crown" :class="$style.crown" />PB <span class="w-num" :title="isApprox(pb, leave) ? approxTitle : undefined"><span v-if="isApprox(pb, leave)" :class="$style.tilde">~</span>{{ formatClock(pbTotal) }}</span></span>
          <span v-if="sob != null">Sum of best <span class="w-num">{{ formatClock(sob) }}</span></span>
          <span v-if="S.compareTo != null && cmp && cmp.id !== pb?.id" class="ml-auto">
            <button class="w-accent hover:underline" @click="S.compareTo = null">Race PB instead</button>
          </span>
        </template>
      </WPanel>
    </div>
  </Widget>
</template>

<script lang="ts">
import { widgetRunTimerSpec } from '../widget-specs'
import type { RunTimerWidget } from './run-timer'

export default { widget: widgetRunTimerSpec }
</script>

<script setup lang="ts">
import { inject, computed, shallowRef, onUnmounted, watch } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { AppConfig, beforeQuitSave, saveConfig } from '@/web/Config'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { formatClock } from '../ui/format'
import { useVisibleClock } from '../shared/visible-clock'
import { WPanel, WTabs, WChip, WEmpty, toast } from '../ui'
import WBackLink from '../ui/WBackLink.vue'
import WFoldHead from '../ui/WFoldHead.vue'
import { useFold } from '../ui/fold'
import { historyGroups } from './run-history'
import { useWindowKeys } from '../ui/window-keys'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { dockIconShowing, hideWhilePlaying, tickWhile } from '../dock/dock'
import { inNativeApp } from '../shared/native'
import type { LogEvent } from './log-parse'
import RunReview from './RunReview.vue'
import { openMenu } from '../ui/layer'
import { runRowActs, runRowMark, runRowMenu } from './run-row-menu'
import { GOTO_TARGETS } from '../tab-bar/goto-targets'
import { useGoto } from '../tab-bar/goto'
import { onStepChange } from './step-bus'
import type { StepChange } from './step-bus'
import { deleteTimelines, loadTimeline, rebuildFromLog, timelineMissing, timelineRecorder } from './run-timeline-store'
import { backfillAway } from './run-timeline'
import {
  POE1_TIMELINE, adjustedStore, applyAfk, hasAway, isApprox, leaveOutOf,
  gameRestarted, formatDelta, headlineDelta, migrateRunTimer, parseHotkeyTarget, pauseRun, resumeRun, runElapsed,
  runRules, timerStore, townElapsed
} from './run-timer'
import { CAMPAIGN_TYPE } from './widget'
import type { CampaignWidget } from './widget'
import { isWidgetTypeOn } from '../modules'
import { followChar } from './follow-char'
import { followGameLog } from '../shared/game-log'
import type { LogLine } from '../shared/game-log'
import { fillTool, showNew, keepFilled } from '../shared/fill-defaults'
import type { CampaignRun, RunTimerStore } from './run-timer'

const props = defineProps<{
  config: RunTimerWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (fillTool(props.config, w => {
  w.wmFlags = ['invisible-on-blur']
  w.wmTitle = 'Run timer'
  w.anchor = { pos: 'tc', x: 50, y: 1 }
  w.autoStart = true
  w.charName = ''
  w.expanded = false
  w.compareTo = null
  w.run = null
  w.history = []
})) {
  // Placed by Campaign it's open already: showing it would close Search or
  // Settings opened while it was still loading.
  if (props.config.wmWants === 'show') wm.bringToTop(props.config.wmId)
  else showNew(wm, props.config)
}
keepFilled(() => { migrateRunTimer(props.config) })
hideWhilePlaying(props.config)
if (!props.config.lastLogAt) props.config.lastLogAt = Date.now()
// This start's game: PoE 1 or PoE 2 rules, and that game's runs and PB.
const R = runRules
const firstStore = timerStore(props.config, true)
// Made above, outside the computed; a config swapped since then has its own.
const S = computed(() => timerStore(props.config) ?? firstStore)

// The campaign tracker shows run time in its strip; then this widget only
// shows the splits panel.
const docked = computed(() => {
  const cfg = AppConfig()
  if (!isWidgetTypeOn(cfg, CAMPAIGN_TYPE)) return false
  const campaign = cfg.widgets.find(w => w.wmType === CAMPAIGN_TYPE) as CampaignWidget | undefined
  if (!campaign) return false
  // Past the campaign: nothing from the timer either. While levelling, it shows
  // on its own only where the campaign icon doesn't (hideouts, maps).
  return campaign.state?.asleep === true || dockIconShowing('campaign')
})

// Docked, only the splits can show, so a click that opens the window opens them.
// Shutting them puts the window back as it was: shut when it was opened by hand,
// else open with nothing to see, so its strip is there where the campaign icon
// isn't. A click on its icon, which shuts an open window, opens the splits then.
function pastCampaign () {
  const campaign = AppConfig().widgets.find(w => w.wmType === CAMPAIGN_TYPE) as CampaignWidget | undefined
  return campaign?.state?.asleep === true
}
let byHand = false
let back = false
function onOpen () { if (docked.value && !back) props.config.expanded = true }
if (!inNativeApp()) {
  watch(() => props.config.wmWants, (wants) => {
    if (wants === 'show') {
      if (!back) byHand = docked.value
      back = false
      return
    }
    const { expanded } = props.config
    // Past the campaign no strip is coming back.
    if (!docked.value || (expanded && (byHand || pastCampaign()))) return
    back = true
    props.config.expanded = !expanded
    wm.show(props.config.wmId)
  })
} else {
  // Its clicks come as a change of the settings, or open the page itself, which
  // then still reads where you are in the campaign. A window with nothing to see
  // is shut there, and comes back with its strip.
  const START = 10_000
  const since = Date.now()
  let putAway = false
  const putAwayStrip = () => {
    putAway = true
    props.config.stripWaits = true
    wm.hide(props.config.wmId)
  }
  byHand = props.config.wmWants === 'show' && docked.value && !props.config.stripWaits
  watch(() => props.config.wmWants === 'show', (shown) => {
    if (shown) {
      byHand = docked.value && !props.config.stripWaits
      onOpen()
    } else if (!putAway) {
      const waits = docked.value && !byHand && !pastCampaign()
      props.config.stripWaits = waits
      if (waits) props.config.expanded = false
    }
    putAway = false
  })
  watch(() => props.config.expanded, (expanded) => {
    if (!expanded && docked.value && props.config.wmWants === 'show') putAwayStrip()
  })
  watch(docked, (on, was) => {
    if (!on) {
      if (was && props.config.stripWaits && props.config.wmWants === 'hide') wm.show(props.config.wmId)
      if (was) props.config.stripWaits = false
    } else if (props.config.wmWants === 'show' && !props.config.expanded) {
      if (Date.now() - since < START) onOpen()
      else putAwayStrip()
    }
  }, { immediate: true })
}

const tab = shallowRef<'splits' | 'timeline' | 'history'>('splits')
// Timeline: the run you're on, zone by zone, as it goes.
const tabOptions = computed(() => [
  { value: 'splits', label: 'Splits' },
  ...(S.value.run && R.value.timeline ? [{ value: 'timeline', label: GOTO_TARGETS['woke-run-timer'].timeline }] : []),
  { value: 'history', label: 'Past runs', count: S.value.history.length }
])
// A run cleared while its Timeline was open (ended in its first minute).
watch(() => S.value.run, (r) => {
  if (!r && tab.value === 'timeline') tab.value = 'splits'
})
// The past run whose timeline is open (Past runs tab).
const reviewId = shallowRef<number | null>(null)
const reviewRun = computed(() => tab.value === 'history' && reviewId.value != null && R.value.timeline
  ? S.value.history.find(r => r.id === reviewId.value) ?? null
  : null)
// What's new's Show me: the Timeline of the run you're on, else Past runs.
useGoto(props.config, 'woke-run-timer', {
  // The Campaign card's Splits and Runs buttons.
  splits: () => { props.config.expanded = true; reviewId.value = null; tab.value = 'splits' },
  history: () => { props.config.expanded = true; reviewId.value = null; tab.value = 'history' },
  // The Town and AFK switches sit at the top of Splits, which the line opens.
  spots: { 'leave-out': () => {} },
  timeline: () => {
    props.config.expanded = true
    reviewId.value = null
    tab.value = S.value.run && R.value.timeline ? 'timeline' : 'history'
  }
})
// The run it's compared with: the one you race, else the best other run.
const reviewCmp = computed(() => {
  const r = reviewRun.value
  if (!r) return null
  const others = S.value.history.filter(x => x.id !== r.id)
  const picked = S.value.compareTo != null ? others.find(x => x.id === S.value.compareTo) : undefined
  return picked ?? R.value.personalBest(others)
})
const reviewCmpLabel = computed(() => {
  const c = reviewCmp.value
  if (!c) return ''
  return c.id === pb.value?.id ? 'PB' : (c.charName || formatDate(c.startedAt))
})

// Each run's zones, levels and deaths, saved in a file of its own.
const recorder = timelineRecorder()
// Quitting within the save delay still writes the last steps.
const flushTimeline = () => { recorder.flush() }
beforeQuitSave.add(flushTimeline)
onUnmounted(() => { beforeQuitSave.delete(flushTimeline) })
// Timelines of runs deleted from Past runs (Undo had its chance last session).
const trashStore = S.value
const trash = (trashStore.timelineTrash ?? []).filter(id => id !== trashStore.run?.id && !trashStore.history.some(r => r.id === id))
if (trash.length) {
  deleteTimelines(trash).then(() => {
    trashStore.timelineTrash = (trashStore.timelineTrash ?? []).filter(id => !trash.includes(id))
  })
}

// Campaign card steps. The card and this timer read the same log lines one
// after the other, so a step can arrive before the line that started its
// run: changes wait until this timer has applied the lines it was given.
const stepChanges: StepChange[] = []
let stepFlush = false
// Each widget catches up on the log by itself after a start, so until this
// timer has, its run may still be the one from before the app was closed.
let timerCaughtUp = false
function applyStepChanges () {
  stepFlush = false
  const r = S.value.run
  // No run yet: the line that starts it may still be on its way.
  if (!r || !timerCaughtUp) {
    if (stepChanges.length > 2000) stepChanges.splice(0, stepChanges.length - 2000)
    return
  }
  for (const e of stepChanges.splice(0)) {
    if (r.finished || e.at < r.startedAt - 1000) continue
    // The card follows whoever levels; only this run's character counts.
    if (r.charName && e.charName && r.charName !== e.charName) continue
    if (e.step < e.prev) recorder.routeBack(r.id, e.step)
    for (const d of e.done) recorder.routeStep(r.id, d.index, d.text, runElapsed(r, e.at))
  }
}
onUnmounted(onStepChange((e) => {
  stepChanges.push(e)
  if (!stepFlush) {
    stepFlush = true
    setTimeout(applyStepChanges, 0)
  }
}))

const now = shallowRef(Date.now())
// Ticks only while the widget is on screen.
useVisibleClock(() => props.config, () => { now.value = Date.now() }, 1000)
const cardShown = shallowRef(false)
onUnmounted(tickWhile(() => cardShown.value, () => { now.value = Date.now() }, 1000))

const run = computed(() => S.value.run)
const total = computed(() => run.value ? runElapsed(run.value, now.value) : 0)
const town = computed(() => run.value ? townElapsed(run.value, now.value) : 0)
// The runs as the Splits tab shows them: town or AFK time left out if asked.
const leave = computed(() => leaveOutOf(S.value))
const shown = computed(() => adjustedStore(S.value, now.value))
const shownTotal = computed(() => shown.value.run ? runElapsed(shown.value.run, now.value) : 0)
const shownOf = (r: CampaignRun) => shown.value.history.find(x => x.id === r.id) ?? r
const cmp = computed(() => R.value.comparisonRun(shown.value))
const pb = computed(() => R.value.personalBest(shown.value.history))
const pbTotal = computed(() => pb.value ? R.value.runTotal(pb.value) : null)
const sob = computed(() => R.value.sumOfBestNow(shown.value))
const rows = computed(() => R.value.splitRows(shown.value.run, cmp.value, shown.value.history, now.value))
const cmpApprox = computed(() => isApprox(cmp.value, leave.value))
const approxTitle = 'Timed before town and AFK time were kept: this still has them in'
const heroLabel = computed(() => {
  const { town, afk } = leave.value
  return town && afk ? 'Run time, no town or AFK' : town ? 'Run time out of town' : afk ? 'Run time, not AFK' : 'Run time'
})
function toggleLeave (key: 'skipTown' | 'skipAfk') {
  S.value[key] = !S.value[key]
  saveConfig()
}
const leaveChips = computed(() => [
  {
    key: 'town',
    flag: 'skipTown' as const,
    label: 'Town & hideout',
    counted: !leave.value.town,
    title: leave.value.town ? 'Town and hideout time is left out. Click to count it' : 'Counted. Click to leave town and hideout time out of these times'
  },
  {
    key: 'afk',
    flag: 'skipAfk' as const,
    label: 'AFK',
    counted: !leave.value.afk,
    title: leave.value.afk ? 'AFK time is left out. Click to count it' : 'Counted. Click to leave AFK time out of these times'
  }
])
// A run the switch can't change says so, instead of the click seeming to do nothing.
const leaveNote = computed(() => {
  const o = leave.value
  if (!o.town && !o.afk) return ''
  const runs = [run.value, ...S.value.history].filter((r): r is CampaignRun => r != null)
  if (runs.some(r => !hasAway(r))) return '~ Runs with no timeline (Client.txt no longer has them) keep their whole time.'
  if (runs.some(r => r.awayEstimated)) return '~ Town time for runs rebuilt from Client.txt is an estimate: breaks count where they happened.'
  if (o.afk && runs.some(r => r.afkUnknown)) return '~ AFK time wasn\'t kept before 21 Dec, so older runs (~) still have it in.'
  return ''
})
// The saved run a shown (cut) one stands for: Timeline cuts its own.
const rawOf = (r: CampaignRun | null) => r ? S.value.history.find(x => x.id === r.id) ?? r : null

// Runs timed before town and AFK time were kept: fill them in from each
// run's saved timeline, once, so the switches work on them too.
const filled = new Set<number>()
async function fillAway () {
  const st = S.value
  const rules = R.value.timeline ?? POE1_TIMELINE
  const todo = [...(st.run ? [st.run] : []), ...st.history].filter(r => !filled.has(r.id) && !hasAway(r))
  let changed = false
  const o = leave.value
  for (const r of todo) {
    let tl = recorder.current(r.id) ?? await loadTimeline(r.id)
    // A finished run with no timeline file: rebuilt from Client.txt (and
    // saved), one at a time, only once a switch is in use.
    if (!tl && r.finished && (o.town || o.afk) && await timelineMissing(r.id)) tl = await rebuildFromLog(r, rules)
    // No answer yet (can't read it now): tried again later.
    if (!tl) continue
    filled.add(r.id)
    if (backfillAway(r, tl, rules)) changed = true
  }
  if (changed) { now.value = Date.now(); saveConfig() }
}
let filling = false
async function fillOnce () {
  if (filling) return
  filling = true
  try { await fillAway() } catch {} finally { filling = false }
}
watch(() => [R.value.game, S.value.run?.id, S.value.history.length, tab.value, reviewId.value, leave.value.town, leave.value.afk], () => { fillOnce().catch(() => {}) }, { immediate: true })
const current = computed(() => rows.value.find(r => r.state === 'current'))
const delta = computed(() => headlineDelta(rows.value))
const paused = computed(() => !!run.value && !run.value.finished && run.value.runningSince == null)
// Past runs: finished first as they are, quit runs in their own fold.
const historyParts = computed(() => historyGroups(S.value.history, r => R.value.isComplete(r)))
const quitsOpen = useFold('run-timer-quits', false)
const cap = (t: string) => t ? t[0].toUpperCase() + t.slice(1) : t
const cmpLabel = computed(() => !cmp.value ? 'PB' : cmp.value.id === pb.value?.id ? 'PB' : formatDate(cmp.value.startedAt))

function start () {
  R.value.startRun(S.value, Date.now())
  saveConfig()
}
function togglePause () {
  const r = S.value.run
  if (!r) return
  r.pausedByClose = false
  if (r.runningSince != null) pauseRun(r, Date.now())
  else resumeRun(r, Date.now())
  now.value = Date.now()
  saveConfig()
}
function end () {
  recorder.flush()
  R.value.endRun(S.value, Date.now())
  saveConfig()
}
function pickCompare (r: CampaignRun) {
  if (!R.value.isComplete(r)) return
  S.value.compareTo = r.id === pb.value?.id ? null : r.id
}
// Past runs: open its timeline (or, for a game without timelines, race it).
function openRun (r: CampaignRun) {
  if (R.value.timeline) reviewId.value = r.id
  else pickCompare(r)
}
function rowTitle (r: CampaignRun): string | undefined {
  if (R.value.timeline) return "Open this run's timeline"
  return R.value.isComplete(r) ? 'Race this run' : undefined
}
// Past runs: the hover ⋯ and right-click open the same menu (pick t5 A).
function rowState (r: CampaignRun) {
  return { timeline: !!R.value.timeline, complete: R.value.isComplete(r), racing: cmp.value?.id === r.id }
}
function openRowMenu (r: CampaignRun, e: MouseEvent) {
  const entries = runRowMenu(rowState(r), {
    open: () => { reviewId.value = r.id },
    race: () => { pickCompare(r) },
    remove: () => { removeRun(r.id) }
  })
  const el = e.currentTarget as HTMLElement | null
  if (e.type === 'click' && el) {
    const box = el.getBoundingClientRect()
    openMenu({ x: box.right, y: box.bottom, from: el }, entries)
  } else {
    openMenu(e, entries)
  }
}
const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
const windowKeys = useWindowKeys(() => panel.value?.el, { back: () => { if (tab.value === 'history') reviewId.value = null } })
// No "are you sure": delete now, offer Undo (P9).
function removeRun (id: number) {
  const st = S.value
  const at = st.history.findIndex(r => r.id === id)
  if (at < 0) return
  const run = st.history[at]
  const older = st.history.slice(at + 1).map(r => r.id)
  const compareBefore = st.compareTo
  st.history = st.history.filter(r => r.id !== id)
  st.timelineTrash = [...(st.timelineTrash ?? []), id]
  if (st.compareTo === id) st.compareTo = null
  toast('Run deleted', {
    anchor: panel.value?.el,
    undo: () => {
      // Only this run goes back: another may have been saved since.
      const after = st.history.findIndex(r => older.includes(r.id))
      st.history = after < 0 ? [...st.history, run] : [...st.history.slice(0, after), run, ...st.history.slice(after)]
      if (compareBefore === id && st.compareTo == null) st.compareTo = id
      st.timelineTrash = (st.timelineTrash ?? []).filter(x => x !== id)
    }
  })
}
function lastSplit (r: CampaignRun) {
  return r.splits.length ? r.splits[r.splits.length - 1].totalMs : r.elapsedMs
}
function formatDate (ts: number) {
  return new Date(ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
}

// PoE 2's runs with this widget's settings, for the rules to read and change.
function eventHolder (st: RunTimerStore) {
  return {
    get run () { return st.run },
    set run (v) { st.run = v },
    get history () { return st.history },
    set history (v) { st.history = v },
    get timelineTrash () { return st.timelineTrash },
    set timelineTrash (v) { st.timelineTrash = v },
    autoStart: props.config.autoStart,
    charName: followChar(props.config),
    subSplits: props.config.subSplits
  }
}

// Adds a line to the run's timeline, after the run timer applied it.
function recordLine (ev: LogEvent | null, at: number, prevLevel: number | null) {
  const r = S.value.run
  if (!r || r.finished) return
  const runMs = runElapsed(r, at)
  if (ev?.kind === 'area') recorder.record(r.id, { kind: 'area', areaId: ev.areaId }, runMs, at)
  else if (ev?.kind === 'zone') recorder.record(r.id, { kind: 'zone', name: ev.name }, runMs, at)
  else if (ev?.kind === 'level') {
    // Only the run's own character, and only once per level.
    if (r.charName === ev.charName && r.level === ev.level && prevLevel !== ev.level) {
      recorder.record(r.id, { kind: 'level', level: ev.level }, runMs, at)
    }
  } else if (ev?.kind === 'death' && r.charName && ev.charName === r.charName) {
    recorder.record(r.id, { kind: 'death' }, runMs, at)
  }
}

function applyLines (lines: LogLine[]) {
  setTimeout(applyStepChanges, 0)
  let changed = false
  const st = S.value
  const rules = R.value
  // The rules read the settings (autoStart, charName, subSplits) and change this game's runs.
  const w = rules.game === 'poe1' ? props.config : eventHolder(st)
  let lastAt = st.lastLogAt ?? null
  for (const { ev, at, line } of lines) {
    const prevAt = lastAt
    lastAt = at
    if (ev?.kind === 'opening' && gameRestarted(st, prevAt)) {
      // The timeline's AFK ends with the game too.
      const r = st.run
      if (r) recorder.record(r.id, { kind: 'afk', on: false }, r.elapsedMs, at)
      changed = true
      continue
    }
    // AFK on and off: kept so the Splits tab can leave it out.
    if (ev?.kind === 'afk') {
      if (applyAfk(st, ev.on, at)) changed = true
      const r = st.run
      if (r && !r.finished) recorder.record(r.id, { kind: 'afk', on: ev.on }, runElapsed(r, at), at)
      continue
    }
    const before = st.run
    const prevId = before?.id
    const prevLevel = before?.level ?? null
    const wasOpen = before != null && !before.finished
    if (ev ? rules.applyRunEvent(w, ev, at) : rules.applyBossSpeech(w, line, at)) changed = true
    // A run that just ended (Epilogue, or a new run replacing it) is written now.
    if (wasOpen && (st.run?.id !== prevId || st.run?.finished)) recorder.flush()
    recordLine(ev, at, st.run?.id === prevId ? prevLevel : null)
  }
  if (lines.length) st.lastLogAt = lines[lines.length - 1].at
  if (changed) {
    now.value = Date.now()
    // Log events arrive while the game has focus, when APT doesn't save config.
    saveConfig()
  }
}

// Splits reached while the app was closed, timed by the log's own clock.
followGameLog({
  since: () => S.value.lastLogAt,
  onLines: (lines, live) => {
    applyLines(lines)
    if (live && !timerCaughtUp) { timerCaughtUp = true; applyStepChanges() }
  },
  // The replay and the lines held during it come right after the read.
  onTail: () => {
    setTimeout(() => { timerCaughtUp = true; applyStepChanges() }, 0)
  }
})

const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const parsed = parseHotkeyTarget(e.target)
  if (!parsed || parsed.wmId !== props.config.wmId) return
  if (parsed.action === 'pause') togglePause()
  else props.config.expanded = !props.config.expanded
})

onUnmounted(() => {
  recorder.flush()
  hotkeys.abort()
})

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => run.value
  ? [
      { label: run.value.runningSince != null ? 'Pause run' : 'Resume run', icon: run.value.runningSince != null ? 'fas fa-pause' : 'fas fa-play', action: togglePause },
      { label: 'End run', icon: 'fas fa-flag-checkered', action: end }
    ]
  : [])
</script>

<style module>
.strip {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 5px 12px;
  background: var(--w-panel);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-md);
  box-shadow: var(--w-shadow);
  font-size: var(--w-fs-md);
  white-space: nowrap;
  color: var(--w-fg);
}
.where { font-size: var(--w-fs-lg); max-width: 16rem; }
.sep { width: 1px; align-self: stretch; background: var(--w-line); }
.k {
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  /* No face of its own: the HUD strip is always small caps. */
}
.time { font-size: var(--w-fs-lg); }
.hero {
  display: grid;
  grid-template-columns: 1fr auto;
  align-items: end;
  padding: 8px var(--w-pad);
  border-bottom: 1px solid var(--w-line);
}
.big { font-size: var(--w-fs-xl); font-weight: 500; }
.grid { grid-template-columns: minmax(0, 1fr) 3.6rem 4.4rem 3.6rem; }
.histGrid { grid-template-columns: minmax(0, 1fr) 4.4rem 3.8rem 22px; }
.now { background: var(--w-accent-soft); box-shadow: inset 2px 0 0 var(--w-accent); }
.gold { color: var(--w-warn); }
.mark { min-height: 22px; font-size: var(--w-fs-sm); color: var(--w-dim); }
.mark > span:first-child { padding-left: 14px; }
.pbChip { color: var(--w-warn); margin-left: 4px; }
/* Past runs (pick t5 A). */
.pbSeal { display: inline-flex; align-items: center; margin-left: 4px; padding: 0 5px; font-size: var(--w-fs-xs); line-height: 1.4;
  color: var(--w-warn); border: 1px solid var(--w-frame-hi, var(--w-warn)); border-radius: var(--w-r-sm); }
.raceFlag { margin-left: 4px; font-size: var(--w-fs-xs); color: var(--w-info); }
/* The ⋯ keeps its column: hidden until the row is hovered, so nothing moves. */
.rowMore { visibility: hidden; }
[data-run-row]:hover .rowMore, [data-run-row]:focus-within .rowMore, .rowMore[aria-expanded="true"] { visibility: visible; }
/* A best-ever split. */
.crown { font-size: calc(9px * var(--w-text-scale, 1)); margin-right: 3px; color: var(--w-warn); vertical-align: 1px; }
.leave { display: flex; align-items: center; gap: 5px; padding: 6px var(--w-pad) 0; font-size: var(--w-fs-sm); }
.tilde { margin-right: 2px; color: var(--w-faint); cursor: help; }
.chipOut { text-decoration: line-through; opacity: 0.55; }
.leaveNote { padding: 3px var(--w-pad) 0; font-size: var(--w-fs-xs); color: var(--w-faint); }
.quitHead { padding: 4px var(--w-pad); color: var(--w-dim); }
/* Paused: an amber edge, the clock dimmed, a pause mark. */
.paused { border-color: color-mix(in srgb, var(--w-warn) 55%, var(--w-line)); box-shadow: var(--w-shadow), inset 3px 0 0 var(--w-warn); }
.paused .time { opacity: 0.5; }
.pauseMark { margin-left: 6px; font-size: calc(10px * var(--w-text-scale, 1)); color: var(--w-warn); }
.pausedChip { color: var(--w-warn); gap: 4px; }
.pausedChip i { font-size: calc(9px * var(--w-text-scale, 1)); }
.playChip i { font-size: calc(8px * var(--w-text-scale, 1)); }
</style>
