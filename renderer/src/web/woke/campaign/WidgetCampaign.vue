<template>
  <Widget :config="config" move-handles="none" :inline-edit="false" :readonly="true">
    <!-- The tracker is only this icon and its card, with the overlay open too. -->
    <DockItem :menu="dockMenu" ref="dockRef" id="campaign" title="Campaign" :show="dockShow"
      :badge="dockBadge" :tone="dockTone" :progress="actStep ? actStep.done / actStep.total : null" :readouts="readouts" :steady="steadyStep"
      pinnable card-width="24rem" :wheel="wheelMove" @open-change="cardShown = $event">
      <template #card>
        <div :class="$style.body">
          <div class="flex items-baseline gap-2">
            <span class="w-head-font w-accent w-trunc" :title="s.charName ? `Following ${s.charName}'s level-ups` : undefined">{{ s.zone || 'Waiting for a zone change' }}</span>
            <span v-if="s.level != null" class="ml-auto w-num whitespace-nowrap" :title="xpTitle">Lv {{ s.level }}
              <span v-if="xp" class="w-chip" :class="$style.xpChip" :data-band="xp.band"><i :class="$style.xpDot" />{{ xpChip }}</span></span>
          </div>
          <!-- The wheel over the steps moves them, the same as over the icon. -->
          <div v-if="current" :class="$style.steps" data-native-wheel @wheel="cardWheel">
            <div :class="$style.actHead"><span>{{ game?.actLabel(current.act) }}</span><span v-if="actStep" class="w-num">{{ actStep.done }} of {{ actStep.total }}</span></div>
            <div v-if="actStep" :class="$style.prog"><i :style="{ width: `${actStep.done / actStep.total * 100}%` }" /></div>
            <div :class="$style.rail">
            <div v-for="d in done" :key="d.step.index" class="flex gap-1.5" :class="$style.done">
              <span :class="$style.mk"><i class="fas fa-check" :class="$style.tick" /></span>
              <span class="min-w-0 w-trunc" :class="$style.doneText"><RouteParts :parts="d.step.parts" /></span>
              <span v-if="d.took != null" class="ml-auto w-num whitespace-nowrap" title="How long this step took">{{ formatClock(d.took) }}</span>
            </div>
            <div v-for="(st, i) in shown" :key="st.index" :class="i === 0 ? $style.now : $style.next">
              <div class="flex gap-1.5">
                <span :class="$style.mk"><i :class="i === 0 ? $style.diamond : $style.ring" /></span>
                <span class="min-w-0"><RouteParts :parts="st.parts" :crafts="i === 0 ? nowCrafts : st.crafts" /></span>
                <span v-if="st.recommendedLevel != null" class="ml-auto w-num whitespace-nowrap" :class="[$style.lvl, lowFor(st) ? 'w-down' : 'w-faint']"
                  :title="lowFor(st) ? `Recommended level ${st.recommendedLevel}: you are under it` : `Recommended level ${st.recommendedLevel}`">lv {{ st.recommendedLevel }}</span>
              </div>
              <div v-for="(sub, j) in (i === 0 ? st.subs : [])" :key="j" :class="$style.sub" class="w-dim"><RouteParts :parts="sub" /></div>
            </div>
            </div>
          </div>
          <!-- PoE 2's route is still loading: grey rows in the steps' place. -->
          <div v-else-if="routeLoad === 'loading'" :class="$style.steps" data-testid="campaign-route-loading">
            <div :class="$style.actHead"><span>&nbsp;</span></div>
            <div :class="$style.prog" />
            <WSkeleton :rows="3" :value="false" />
          </div>
          <WBanner v-else-if="routeLoad === 'error'" :class="$style.banner" data-testid="campaign-route-error">
            <span :title="routeError">Couldn't load the PoE 2 route</span>
            <template #actions><button class="w-btn" @click="loadRoute"><i class="fas fa-redo text-xs" /> Try again</button></template>
          </WBanner>
          <div v-else class="w-dim">Route finished.</div>
          <div v-if="note" :class="$style.callout" class="whitespace-pre-wrap">{{ note }}</div>
          <!-- 3.30 Wickerman module: the Viscera this zone's boss drops (remove with the league). -->
          <CampaignViscera v-if="wickermanOn" :zone="s.zone" :act="areaAct" />
          <!-- The Run timer strip's look: same labels, order and colours. The line
               opens Splits; Splits and Runs open their tabs. -->
          <div v-if="timer" class="flex items-center gap-1.5" :class="[$style.build, $style.runLine]" data-testid="campaign-run-line">
            <button type="button" class="flex items-center gap-1.5 min-w-0" :class="$style.runOpen" title="Open your splits" @click="openRuns('splits')">
              <span :class="$style.k">Run</span><span class="w-num">{{ formatClock(timer.total) }}</span>
              <template v-if="timer.act"><span :class="$style.k" style="margin-left: 6px;">Act</span><span class="w-num">{{ formatClock(timer.act) }}</span></template>
            </button>
            <span v-if="timer.delta != null" class="w-chip w-num ml-auto" :class="timer.delta <= 0 ? 'w-up' : 'w-down'"
              :title="timer.approx ? 'Timed before town and AFK time were kept, so this still has some of them in' : undefined"><span v-if="timer.approx" class="w-faint">~</span>{{ formatDelta(timer.delta) }}</span>
            <span v-if="timer.paused" class="w-chip" :class="[$style.pausedChip, timer.delta == null && 'ml-auto']" title="Paused"><i class="fas fa-pause" /></span>
            <button type="button" class="w-icon-btn" :class="[$style.textBtn, timer.delta == null && !timer.paused && 'ml-auto']" data-run-open="splits"
              title="Splits: each act against your best run" @click="openRuns('splits')"><i class="fas fa-stopwatch text-xs" /> Splits</button>
            <button type="button" class="w-icon-btn" :class="$style.textBtn" data-run-open="history" title="Past runs" @click="openRuns('history')">
              <i class="fas fa-list text-xs" /> Runs<span v-if="timer.runs" class="w-faint w-num">{{ timer.runs }}</span></button>
          </div>
          <!-- No run going: your best and past runs stay one click away. -->
          <div v-else-if="idle" class="flex items-center gap-1.5" :class="[$style.build, $style.runLine]" data-testid="campaign-run-idle">
            <template v-if="idle.runs">
              <span :class="$style.k">No run going</span>
              <template v-if="idle.pb != null">
                <span class="w-faint">Best</span><span class="w-num w-dim" :title="idle.approx ? 'Timed before town and AFK time were kept: this still has them in' : undefined"><span v-if="idle.approx" class="w-faint">~</span>{{ formatClock(idle.pb) }}</span>
              </template>
            </template>
            <template v-else>
              <span :class="$style.k">No run yet</span>
              <span class="w-faint w-trunc">Starts in {{ idle.startZone }}</span>
            </template>
            <button type="button" class="w-icon-btn ml-auto" :class="$style.textBtn" data-run-open="history" title="Past runs" @click="openRuns('history')">
              <i class="fas fa-list text-xs" /> Runs<span v-if="idle.runs" class="w-faint w-num">{{ idle.runs }}</span></button>
          </div>
          <!-- Pinned by a click with the overlay open: the card grows to hold the
               step buttons and the full build. -->
          <CampaignBuild v-if="gameId === 'poe1'" :config="config" :tickable="expanded" :show-tree="expanded" :max-links="expanded ? 2 : 1" />
          <div v-if="expanded" class="flex flex-wrap items-center gap-1" :class="$style.build">
            <button class="w-btn" :class="$style.arrowBtn" title="Step back" aria-label="Step back" @click="move(-1)"><i class="fas fa-chevron-left text-xs" /></button>
            <button class="w-btn" :class="$style.arrowBtn" title="Step done" aria-label="Step done" @click="move(1)"><i class="fas fa-chevron-right text-xs" /></button>
            <button v-if="otherChar" class="w-icon-btn ml-auto" :class="$style.textBtn"
              :title="`Follow ${otherChar.charName} (${otherChar.className}, level ${otherChar.level}) instead`" @click="follow(otherChar)">
              <i class="fas fa-exchange-alt text-xs" /> {{ otherChar.charName }}
            </button>
          </div>
          <!-- What the wheel and step keys do, with the keys you set. -->
          <div v-if="expanded" :class="$style.keys" class="w-faint" data-testid="campaign-keys">
            <span><span :class="$style.glyph" v-html="MOUSE_GLYPHS.wheel" /> Step</span>
            <span v-if="config.hotkeyPrev || config.hotkeyNext"><WKbd v-if="config.hotkeyPrev" :keys="config.hotkeyPrev" /> <WKbd v-if="config.hotkeyNext" :keys="config.hotkeyNext" /> Step</span>
            <span><span :class="$style.glyph" v-html="MOUSE_GLYPHS.click" /> Unpin</span>
            <button v-if="!config.hotkeyPrev && !config.hotkeyNext" class="w-kbd" :class="$style.setKeys" title="Set step keys in Settings" @click="openSettings">Set keys</button>
          </div>
        </div>
      </template>
    </DockItem>
  </Widget>
</template>

<script lang="ts">
import { widgetCampaignSpec } from '../widget-specs'

export default { widget: widgetCampaignSpec }
</script>

<script setup lang="ts">
import { inject, computed, defineAsyncComponent, reactive, shallowRef, watch, onUnmounted } from 'vue'
import { Host, MainProcess } from '@/web/background/IPC'
import { AppConfig, saveConfig } from '@/web/Config'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { formatClock } from '../ui/format'
import RouteParts from './RouteParts.vue'
import { craftChip } from './recipes'
import { xpChipText } from './xp-chip'
import WSkeleton from '../ui/WSkeleton.vue'
import WBanner from '../ui/WBanner.vue'
import WKbd from '../ui/WKbd.vue'
import { MOUSE_GLYPHS } from '../ui/mouse-glyph'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { hideWhilePlaying, showWithOverlay, tickWhile } from '../dock/dock'
import { wheelStep } from '../dock/wheel'
import { clientLogMissing, reportProblem } from '../dock/health'
import { pinnedReadouts, pinnedStep, pinsTick } from './pins'
import { isTrialFinished } from './log-parse'
import { bossKilled } from './boss-lines'
import CampaignBuild from './CampaignBuild.vue'
import { isModuleOn } from '../modules'
import type { LogEvent } from './log-parse'
import { emitStepChange } from './step-bus'
import type { StepChange } from './step-bus'
import { addQuestPoints, emptyState, markStepStart, migrateCampaign, migrateFoldedCrafts, newCampaignWidget, parseHotkeyTarget, saveCharacter, shouldSwitch, stepTook, switchCharacter } from './widget'
import type { CampaignWidget } from './widget'
import { actProgress, advanceOnEnter, advanceOnKill, enterListedZone, nextTownTrip, stepAfterTrip, skipTicked, advanceOnTrial, areaHint, behind, stepFromOld, zoneCrafts, nextFightZone, resyncTo, stepInLateActs, stepNear, upcoming, xpState } from './route-parse'
import { DEFAULT_ROUTE_OPTIONS } from './route-parse'
import type { Route, RouteStep } from './route-parse'
import { POE1_CAMPAIGN, loadCampaignGame, progressFor } from './campaign-game'
import type { CampaignGame } from './campaign-game'
import { activeGame, gameProfile } from '../game'
import { followChar, setFollowChar } from './follow-char'
import { configTaken } from '../shared/apply-config'
import { fillDefaults } from '../shared/fill-defaults'
import { followGameLog } from '../shared/game-log'
import type { LogLine } from '../shared/game-log'
import {
  RUN_TIMER_TYPE, adjustedStore, formatDelta, headlineDelta, isApprox, leaveOutOf, runElapsed, runRules, timerStore
} from './run-timer'
import { requestGoto } from '../tab-bar/goto'
import type { RunTimerWidget } from './run-timer'
import { isWidgetTypeOn } from '../modules'

const props = defineProps<{
  config: CampaignWidget
}>()

const wm = inject<WidgetManager>('wm')!

const isNew = props.config.wmFlags[0] === 'uninitialized'
// One saved without some of its fields is filled in too, also when another
// page's save brings that in.
const fill = () => {
  fillDefaults(props.config, newCampaignWidget)
  migrateCampaign(props.config)
}
fill()
if (isNew) wm.show(props.config.wmId)
watch(configTaken, fill, { flush: 'sync' })
hideWhilePlaying(props.config)
placeRunTimer()
// Nothing to open from the tab bar: the icon is the whole tracker.
if (!props.config.wmFlags.includes('menu::skip')) props.config.wmFlags = [...props.config.wmFlags, 'menu::skip']

// ---- game ----

// The game this start is for, fixed until a restart. PoE 1's progress lives
// on the widget as it always has; PoE 2's in its own part (progressFor).
const gameId = activeGame.value
// Read through props.config each time: Settings swaps in a new config object.
const freshProgress = () => ({ step: 0, state: emptyState(), route: { ...DEFAULT_ROUTE_OPTIONS }, craftsFolded: true })
const P = () => progressFor(props.config, gameId, freshProgress)
// PoE 2's route loads as its own chunk: until it's in, no route and no log.
const game = shallowRef<CampaignGame | null>(gameId === 'poe1' ? POE1_CAMPAIGN : null)
// PoE 2's route chunk: loading, failed (Try again loads it again) or in.
const routeLoad = shallowRef<'loading' | 'error' | 'ok'>(game.value ? 'ok' : 'loading')
const routeError = shallowRef('')
function loadRoute () {
  routeLoad.value = 'loading'
  loadCampaignGame(gameId)
    .then(g => { game.value = g; routeLoad.value = 'ok'; startLog() })
    .catch(e => {
      console.warn('[campaign] could not load the PoE 2 route', e)
      routeError.value = String((e as Error)?.message ?? e)
      routeLoad.value = 'error'
    })
}
const actOf = (areaId: string) => game.value?.actOf(areaId) ?? null
const isTown = (areaId: string) => game.value?.isTown(areaId) ?? false
const areaName = (areaId: string) => game.value?.areaName(areaId) ?? areaId
const EMPTY_ROUTE: Route = { steps: [], actStarts: new Map(), folded: [] }

const s = computed(() => P().state)

// ---- route ----

const route = computed(() => game.value?.route(P().route) ?? EMPTY_ROUTE)
if (gameId === 'poe1') migrateFoldedCrafts(props.config, old => stepFromOld(route.value, old))
// Options changed: the step list is different, so find our place again.
watch(() => `${P().route.leagueStart}|${P().route.library}|${P().route.bandit}`, () => {
  // Saved characters' step times are numbered for the old route too. Their
  // step stays: their own area isn't known (the log names no character).
  for (const c of Object.values(P().chars ?? {})) { c.state.stepStarts = {}; c.state.listDone = []; c.state.townTrip = undefined }
  // The last-level-up snapshot is in old step numbers: no rollback from it.
  lastOwn.charName = ''
  // Asleep, or somewhere the route never goes (a map, a hideout): keep the place.
  if (P().state.asleep || !P().state.areaId) return
  // Step numbers mean other steps now, so their times are gone.
  P().state.stepStarts = {}
  P().state.listDone = []
  P().state.townTrip = undefined
  const step = resyncTo(route.value, P().state.areaId)
  if (step > 0) P().step = step
  remember()
})

// PoE 2's Acts 5 and 6 came on the route, or their guide did: places saved
// past Act 4 are numbered for the old one.
watch(() => game.value?.lateActs?.(), (now) => {
  const p = P()
  if (now == null || now === (p.lateActs ?? '')) return
  p.lateActs = now
  // Ticks are step numbers of the list that was: gone with it, every character's.
  for (const c of [p, ...Object.values(p.chars ?? {})]) { c.state.listDone = []; c.state.townTrip = undefined }
  if (!now) return
  for (const c of [p, ...Object.values(p.chars ?? {})]) {
    const step = stepInLateActs(route.value, c.step, c.state.areaId, game.value?.actOf(c.state.areaId))
    if (step === c.step) continue
    c.step = step
    c.state.stepStarts = {}
  }
  lastOwn.charName = ''
}, { immediate: true })

// A new edition of PoE 2's guide has other step numbers: each character's place
// is found again by the zone they were last in.
watch(() => game.value?.edition?.(), (now) => {
  const p = P()
  if (!now || now === p.edition) return
  p.edition = now
  for (const c of [p, ...Object.values(p.chars ?? {})]) {
    if (!c.step || !c.state.areaId) continue
    const step = stepNear(route.value, c.step, c.state.areaId)
    if (step === c.step) continue
    c.step = step
    c.state.stepStarts = {}
  }
  lastOwn.charName = ''
}, { immediate: true })

const current = computed<RouteStep | undefined>(() => route.value.steps[P().step])
// Ticked zones count only while the route has listed acts.
const ticked = computed(() => (game.value?.listedActs?.().length ? s.value.listDone ?? [] : []))
const shown = computed(() => upcoming(route.value, P().step, Math.max(1, props.config.cardSteps), ticked.value))
// The current step's chip: recipes of the zone you're in, and its own.
const nowCrafts = computed(() => {
  const own = current.value?.crafts ?? []
  return [...new Set([...zoneCrafts(route.value, P().step), ...own])]
})
const craftTail = computed(() => (nowCrafts.value.length ? ` ${craftChip(nowCrafts.value)}` : ''))
const actStep = computed(() => actProgress(route.value, P().step))
// Finished steps above the current one, with how long each took.
const done = computed(() => {
  const starts = s.value.stepStarts ?? {}
  return behind(route.value, P().step, Math.min(5, Math.max(0, Math.floor(props.config.cardBehind || 0))))
    .map(step => ({ step, took: stepTook(starts, step.index) }))
})

function setStep (step: number, at: number) {
  const prev = P().step
  if (step !== prev) {
    // Steps passed going forward are done now (a jump passes several at once).
    const steps = route.value.steps
    const done: StepChange['done'] = []
    for (let i = prev; i < step && i - prev < 50; i++) {
      if (steps[i]) done.push({ index: i, text: steps[i].parts.map(p => p.text).join('').replace(/\s+/g, ' ').trim() })
    }
    emitStepChange({ step, prev, at, charName: P().state.charName, done })
  }
  P().step = step
  P().state.stepStarts = markStepStart(P().state.stepStarts ?? {}, step, at)
}

function move (by: number) {
  // PoE 2's route not loaded (yet): an empty route would reset the step to 0.
  if (!game.value) return
  let step = Math.min(route.value.steps.length, Math.max(0, P().step + by))
  // Forward past zones already ticked out of order (PoE 2's plain lists).
  if (by > 0 && ticked.value.length) {
    const past = skipTicked(step, ticked.value)
    step = Math.min(route.value.steps.length, past.step)
    P().state.listDone = past.done
  }
  if (step !== P().step) {
    setStep(step, Date.now())
    // Moved by hand: a portal back no longer undoes a town visit.
    P().state.townTrip = undefined
    setTimeout(peekStep, 0)
  }
  saveConfig()
}

// Mouse wheel over the icon or the card's steps: down is done, up is back.
// Asleep (past the campaign) the route stays put, like the step hotkeys.
function wheelMove (dir: 1 | -1) {
  if (!P().state.asleep) move(dir)
}
// A card taller than its frame scrolls instead, so its lower part stays reachable.
function cardWheel (e: WheelEvent) {
  if (P().state.asleep || canScroll(e.currentTarget as HTMLElement)) return
  e.preventDefault()
  const dir = wheelStep(e)
  if (dir) wheelMove(dir)
}
function canScroll (el: HTMLElement | null): boolean {
  for (let p = el?.parentElement; p; p = p.parentElement) {
    const y = getComputedStyle(p).overflowY
    if ((y === 'auto' || y === 'scroll') && p.scrollHeight > p.clientHeight + 1) return true
  }
  return false
}

// A step changed: the icon grows into the next step for a moment.
function stepChanged (step: number, at: number) {
  setStep(step, at)
  if (caughtUp) setTimeout(peekStep, 0)
}

// The run line's buttons: the Run timer's panel on Splits or Past runs. It
// opens where the card may be, so a pinned card lets go.
function openRuns (target: 'splits' | 'history') {
  const w = timerWidget.value
  if (!w) return
  w.expanded = true
  requestGoto(w.wmId, target)
  if (expanded.value) dockRef.value?.togglePin()
  showWithOverlay(wm, w.wmId)
}

function openSettings () {
  const settings = wm.widgets.value.find(w => w.wmType === 'settings')
  if (!settings) return
  // A click on a card doesn't open the overlay, and settings need it.
  Host.sendEvent({ name: 'OVERLAY->MAIN::woke-open-overlay', payload: undefined })
  wm.setFlag(settings.wmId, 'settings::page=Campaign & run timer', true)
  wm.show(settings.wmId)
}

function lowFor (st: RouteStep) {
  return s.value.level != null && st.recommendedLevel != null && s.value.level < st.recommendedLevel
}

function actShort (act: number) {
  return game.value?.actShort(act) ?? ''
}

// The zone you stand in and the step you're on can be in different acts (the
// route goes back to towns), so everything about progress reads the step.
const areaAct = computed(() => actOf(s.value.areaId))
const CampaignViscera = defineAsyncComponent(() => import('../wickerman/CampaignViscera.vue'))
const wickermanOn = computed(() => isModuleOn(AppConfig(), 'wickerman'))
const dockBadge = computed(() => {
  const act = current.value?.act ?? (areaAct.value === 11 ? 11 : null)
  return act != null ? actShort(act) : null
})

// ---- XP band ----

// In town there's nothing to kill: measure against the next zone on the route.
// Past the campaign (asleep), the route says nothing about where you're headed.
const townNext = computed(() => isTown(s.value.areaId) && !s.value.asleep ? nextFightZone(route.value, P().step, game.value!.data) : null)
const xpAreaLevel = computed(() => isTown(s.value.areaId) ? (townNext.value?.level ?? null) : s.value.areaLevel)
// PoE 2 has its own pill (no published XP penalty).
const levelPill = computed(() => (game.value?.levelPill && s.value.level != null && xpAreaLevel.value != null && actOf(s.value.areaId) != null)
  ? game.value.levelPill(s.value.level, xpAreaLevel.value, townNext.value?.areaId ?? s.value.areaId, townNext.value != null)
  : null)
// PoE 1's XP penalty band.
const xpPenalty = computed(() => (!game.value?.levelPill && s.value.level != null && xpAreaLevel.value != null && actOf(s.value.areaId) != null)
  ? xpState(s.value.level, xpAreaLevel.value)
  : null)
// The pill beside your level: band and gap, whichever game.
const xp = computed(() => levelPill.value ?? xpPenalty.value)
// The square chip's words; the full sentence is the hover.
const xpChip = computed(() => {
  if (levelPill.value) return levelPill.value.chip
  return xpPenalty.value ? xpChipText(xpPenalty.value) : ''
})
const xpTitle = computed(() => {
  if (levelPill.value) return levelPill.value.title
  const x = xpPenalty.value
  if (!x) return ''
  const where = x.diff > 0 ? 'over-levelled for' : x.diff < 0 ? 'under-levelled for' : 'level with'
  const area = townNext.value ? `the next zone, ${areaName(townNext.value.areaId)}` : 'this area'
  return `You are ${where} ${area} (area level ${xpAreaLevel.value}). No XP penalty within ±${x.safeRange} levels.` +
    (x.band === 'penalty' ? ` You get ${Math.round(x.multiplier * 100)}% XP ${townNext.value ? 'there' : 'here'}.` : '')
})

// ---- personal notes (optional) ----

const note = computed(() => {
  const zone = s.value.zone.toLowerCase()
  const parts: string[] = []
  if (zone) {
    for (const n of props.config.zoneNotes) {
      if (n.zone.trim().toLowerCase() === zone && n.text.trim()) parts.push(n.text)
    }
  }
  if (s.value.act != null) {
    const a = (props.config.actNotes[gameId === 'poe2' ? `poe2-${s.value.act}` : String(s.value.act)] ?? '').trim()
    if (a) parts.push(a)
  }
  return parts.join('\n\n')
})

// ---- run timer (shown in this strip when the timer widget is placed) ----

const now = shallowRef(Date.now())
const cardShown = shallowRef(false)

// The run timer lives in this card (its time, and Splits): put it in place
// the first time the campaign tracker runs. Only once, so a timer taken off
// the screen stays off.
function placeRunTimer () {
  if (props.config.timerPlaced) return
  props.config.timerPlaced = true
  const cfg = AppConfig()
  if (!isWidgetTypeOn(cfg, RUN_TIMER_TYPE) || cfg.widgets.some(w => w.wmType === RUN_TIMER_TYPE)) return
  cfg.widgets.push({
    wmId: Math.max(0, ...cfg.widgets.map(w => w.wmId)) + 1,
    wmType: RUN_TIMER_TYPE,
    wmTitle: '',
    wmWants: 'show',
    wmZorder: null,
    wmFlags: ['uninitialized']
  })
  saveConfig()
}

const timerWidget = computed(() => {
  const cfg = AppConfig()
  if (!isWidgetTypeOn(cfg, RUN_TIMER_TYPE)) return undefined
  return cfg.widgets.find(w => w.wmType === RUN_TIMER_TYPE && w.wmWants === 'show') as RunTimerWidget | undefined
})
// This game's runs (PoE 2 keeps its own), with town or AFK time left out
// when the Splits tab says so.
const timerRuns = computed(() => {
  const tw = timerWidget.value
  const w = tw ? timerStore(tw) : null
  return w ? { raw: w, shown: adjustedStore(w, now.value) } : null
})
const timer = computed(() => {
  const t = timerRuns.value
  const raw = t?.raw.run
  const run = t?.shown.run
  if (!t || !run || !raw) return null
  const rows = runRules.value.splitRows(run, runRules.value.comparisonRun(t.shown), t.shown.history, now.value)
  return {
    total: runElapsed(run, now.value),
    delta: headlineDelta(rows),
    act: rows.find(r => r.state === 'current')?.segmentMs ?? null,
    paused: !raw.finished && raw.runningSince == null,
    runs: t.raw.history.length,
    // The run or the one it races still has time in that was to be left out.
    approx: isApprox(raw, leaveOutOf(t.raw)) || isApprox(runRules.value.comparisonRun(t.shown), leaveOutOf(t.raw))
  }
})
const idle = computed(() => {
  const t = timerRuns.value
  if (!t || t.raw.run) return null
  const pb = runRules.value.personalBest(t.shown.history)
  return {
    pb: pb ? runRules.value.runTotal(pb) : null,
    approx: isApprox(pb, leaveOutOf(t.raw)),
    runs: t.raw.history.length,
    startZone: runRules.value.startZone.replace(/^the /, 'The ')
  }
})

// ---- dock icon ----

// Campaign areas and towns only, while the route is awake and has steps left
// (the Epilogue still shows it, finished). Maps, hideouts and the lab hide it.
const dockShow = computed(() => !s.value.asleep && (
  (areaAct.value != null && (current.value != null || areaAct.value === 11)) ||
  // PoE 2's route still loading or failed, last seen in a campaign zone: the
  // icon stays, with grey rows or Try again. Maps and hideouts don't.
  (routeLoad.value !== 'ok' && /^[GP]\d/i.test(s.value.areaId ?? ''))))
// Ticks only while the card is open, or the icon shows a pinned time.
onUnmounted(tickWhile(() => cardShown.value || (dockShow.value && pinsTick(props.config.pins)), () => { now.value = Date.now() }, 1000))
const dockTone = computed(() => {
  const d = timer.value?.delta
  return d == null ? 'accent' : d <= 0 ? 'up' : 'down'
})
const dockRef = shallowRef<InstanceType<typeof DockItem> | null>(null)
const expanded = computed(() => dockRef.value?.clickPinned ?? false)

const readouts = computed(() => {
  const tw = timerWidget.value
  const w = timerRuns.value?.shown ?? null
  const run = w?.run ?? null
  return pinnedReadouts({
    pins: props.config.pins,
    run,
    // No run yet can also mean the timer widget hasn't filled itself in.
    cmp: w && run ? runRules.value.comparisonRun(w) : null,
    bosses: tw?.subSplits !== false,
    now: now.value,
    delta: timer.value?.delta ?? null,
    approx: timer.value?.approx ?? false,
    actMs: timer.value?.act ?? null,
    level: s.value.level,
    xp: xp.value,
    step: null
  })
})

// The pinned step and its hint: a steady line in the message shelf. Its close
// button hides it for this run, or for good (Guy's note on pick 2).
// With no run going it's the character, or this session before one is known.
const SESSION_KEY = `session:${Date.now()}`
const runGoing = computed(() => { const run = timerRuns.value?.shown?.run; return run && !run.finished ? run : null })
const runKey = computed(() => runGoing.value ? `run:${runGoing.value.id}` : s.value.charName ? `char:${s.value.charName}` : SESSION_KEY)
const steadyStep = computed(() => {
  if (props.config.stepHiddenFor === runKey.value) return null
  const step = pinnedStep({
    pins: props.config.pins,
    step: current.value ? current.value.parts.map(p => p.text).join('') + craftTail.value : null,
    hint: current.value ? areaHint(current.value) : null
  })
  if (!step) return null
  return {
    ...step,
    menu: [
      { label: runGoing.value ? 'This run' : s.value.charName ? 'This character' : 'For now', icon: 'fas fa-stopwatch', action: () => { props.config.stepHiddenFor = runKey.value; saveConfig() } },
      { label: 'Always', icon: 'fas fa-eye-slash', action: () => { props.config.pins = props.config.pins.filter(p => p !== 'step' && p !== 'hint'); saveConfig() } }
    ]
  }
})

function peekStep () {
  const step = current.value
  // The step is on screen already.
  if (!step || !s.value.zone || steadyStep.value) return
  dockRef.value?.peek(`Next: ${step.parts.map(p => p.text).join('')}`)
}

// ---- Client.txt ----

function apply (ev: LogEvent, at: number): boolean {
  const state = P().state
  if (ev.kind === 'area') {
    const g = game.value!
    if (g.areaId) ev = { ...ev, areaId: g.areaId(ev.areaId) }
    const from = state.areaId
    state.areaId = ev.areaId
    state.areaLevel = ev.areaLevel
    const act = actOf(ev.areaId)
    if (act != null) state.act = act
    // A new character: back to the start of the route, and follow whoever
    // levels next (unless a name is set in the settings).
    // Twilight Strand: whatever came before was another character's steps.
    if (ev.areaId === g.firstArea && P().step > 3) {
      // The character before keeps its route, step times and gems for when it's back.
      saveCharacter(P())
      streak = 0
    }
    if (ev.areaId === g.firstArea) {
      state.stepStarts = {}
      state.listDone = []
      state.townTrip = undefined
      // A character's start: its quest points are counted from here.
      if (state.questPoints == null) state.questPoints = 0
    }
    if (ev.areaId === g.firstArea && P().step > 3) {
      P().step = 0
      state.charName = ''
      state.className = ''
      state.level = null
      state.gemsGot = []
      state.questPoints = 0
    }
    state.asleep = g.asleepAfter(state.asleep ?? false, ev.areaId)
    // A character past the campaign doesn't walk the route by using towns.
    if (!state.asleep) {
      // PoE 2's plain zone lists tick only the zone entered.
      const listed = enterListedZone(route.value, P().step, ev.areaId, g.data, g.listedActs?.() ?? [], state.listDone ?? [])
      if (listed) state.listDone = listed.done
      // The zone you were already in (a death, a logout and back): no progress.
      const entered = from === ev.areaId ? P().step : listed ? listed.step : advanceOnEnter(route.value, P().step, ev.areaId, g.data)
      const moved = { prev: P().step, step: entered, from, to: ev.areaId }
      // Back into the zone a town visit came from: the visit wasn't the zone done.
      const step = stepAfterTrip(moved, state.townTrip)
      state.townTrip = nextTownTrip(moved, state.townTrip, g.data, id => actOf(id) != null)
      if (step !== P().step) stepChanged(step, at)
    } else {
      state.townTrip = undefined
    }
  } else if (ev.kind === 'zone') {
    state.zone = ev.name
  } else if (ev.kind === 'level') {
    // Party members' level-ups are logged too. Follow the character named
    // in the settings, or else the first one seen, the way the run timer does.
    const pinned = followChar(props.config).trim()
    const wanted = pinned || state.charName
    if (wanted && wanted !== ev.charName) {
      others.set(ev.charName, { charName: ev.charName, className: ev.className, level: ev.level })
      lastOther.value = ev.charName
      streak = streakName === ev.charName ? streak + 1 : 1
      streakName = ev.charName
      // Each character keeps its own route: switch to the one you're playing.
      if (!pinned && shouldSwitch(state.charName, ev.charName, streak, followedLevelAt, at)) {
        // The zones walked since the followed character last levelled were the
        // other one's: give the followed one back its place from then.
        if (lastOwn.charName === state.charName) {
          P().step = lastOwn.step
          state.stepStarts = lastOwn.stepStarts
          state.listDone = lastOwn.listDone
          state.townTrip = undefined
        }
        takeOver(ev, at)
        return true
      }
      return false
    }
    streak = 0
    followedLevelAt = at
    // The followed name changed (a pin moved in Settings, or the first level-up
    // after a new character's Strand): take that character's own route out.
    if (ev.charName !== state.charName && (state.charName || P().chars?.[ev.charName])) {
      takeOver(ev, at)
      return true
    }
    others.delete(ev.charName)
    state.charName = ev.charName
    state.className = ev.className
    state.level = ev.level
    remember()
  } else return false
  return true
}

// Izaro's trial-finished line ticks off the trial step, in campaign zones
// only (the lab's own trials say the same lines).
function applyTrialDone (at: number): boolean {
  const state = P().state
  if (state.asleep || actOf(state.areaId) == null) return false
  const step = advanceOnTrial(route.value, P().step, state.areaId)
  if (step === P().step) return false
  stepChanged(step, at)
  return true
}

// A boss's dead line (Sin naming the god, say) ticks off that kill step,
// in campaign zones only.
function applyBossDone (line: string, at: number): boolean {
  const state = P().state
  if (state.asleep || actOf(state.areaId) == null) return false
  const kill = bossKilled(line, state.areaId)
  if (kill == null) return false
  const step = advanceOnKill(route.value, P().step, state.areaId, kill)
  if (step === P().step) return false
  stepChanged(step, at)
  return true
}

// Level-ups in a row by one other character, and when the followed one last
// levelled (log time; see shouldSwitch).
let streak = 0
let streakName = ''
// From the last saved line: a restart mid-session isn't taken for a quiet spell.
let followedLevelAt = P().state.updatedAt || 0

// The followed character's place at its last level-up: surely its own.
let lastOwn = { charName: '', step: 0, stepStarts: {} as Record<string, number>, listDone: [] as number[] }
function remember () {
  const st = P().state
  lastOwn = { charName: st.charName, step: P().step, stepStarts: { ...(st.stepStarts ?? {}) }, listDone: [...(st.listDone ?? [])] }
}
remember()

function takeOver (c: SeenChar, at: number) {
  const before = P().state
  if (before.charName) others.set(before.charName, { charName: before.charName, className: before.className, level: before.level ?? 0 })
  others.delete(c.charName)
  switchCharacter(P(), c, resyncTo(route.value, before.areaId))
  lastOther.value = others.size ? [...others.keys()].pop()! : ''
  streak = 0
  followedLevelAt = at
  remember()
}

// Other characters seen levelling (party members), for the one-click switch.
interface SeenChar { charName: string, className: string, level: number }
const others = reactive(new Map<string, SeenChar>())
const lastOther = shallowRef('')
const otherChar = computed(() => (lastOther.value ? others.get(lastOther.value) : undefined))

function follow (c: SeenChar) {
  const state = P().state
  if (state.charName) {
    others.set(state.charName, { charName: state.charName, className: state.className, level: state.level ?? 0 })
  }
  // A name set in the settings is a pin; move the pin to the new character.
  if (followChar(props.config).trim()) setFollowChar(props.config, c.charName)
  takeOver(c, Date.now())
  lastOther.value = others.size ? [...others.keys()].pop()! : ''
  saveConfig()
}

// PoE 2's "You have received 2 Passive Skill Points." is the followed
// character's (Weapon Set points are a separate line and don't count).
function applyQuestPoints (line: string): boolean {
  return gameId === 'poe2' && addQuestPoints(P().state, line)
}

// Replayed lines from the start-up read don't peek the next step.
let caughtUp = false

function applyLines (lines: LogLine[]) {
  let changed = false
  let at = 0
  for (const { line, ev, at: lineAt } of lines) {
    if (ev ? apply(ev, lineAt) : (isTrialFinished(line) ? applyTrialDone(lineAt) : (applyQuestPoints(line) || applyBossDone(line, lineAt)))) { changed = true; at = lineAt }
  }
  if (changed) {
    now.value = Date.now()
    P().state.updatedAt = at
    // Log events arrive while the game has focus, when APT doesn't save config.
    saveConfig()
  }
}

// Catch up on what happened while the app was closed, then go live.
function startLog () {
  followGameLog({
    since: () => P().state.updatedAt,
    onLines: (lines, live) => { caughtUp = live; applyLines(lines) },
    onTail: (tail) => {
      reportProblem('client-log', tail.path == null ? clientLogMissing(gameProfile()) : null)
    }
  })
}
if (game.value) startLog()
else loadRoute()

const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const parsed = parseHotkeyTarget(e.target)
  if (!parsed || parsed.wmId !== props.config.wmId) return
  if (parsed.action === 'card') dockRef.value?.togglePin()
  else if (!P().state.asleep) move(parsed.action === 'next' ? 1 : -1)
  saveConfig()
})

onUnmounted(() => {
  hotkeys.abort()
})

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  { label: 'Next step', icon: 'fas fa-step-forward', action: () => { move(1) } },
  { label: 'Previous step', icon: 'fas fa-step-backward', action: () => { move(-1) } },
  ...(timerWidget.value
    ? [{
        label: 'Splits and past runs',
        icon: 'far fa-clock',
        action: () => {
          const w = timerWidget.value
          if (!w) return
          w.expanded = true
          showWithOverlay(wm, w.wmId)
        }
      }]
    : []),
  { label: 'Choose what stays on screen', icon: 'fas fa-thumbtack', action: openSettings }
])
</script>

<style module>
/* The XP chip: the app's square chip with a dot in the band's colour. */
.xpChip { --band: var(--w-up); display: inline-flex; align-items: center; gap: 4px; margin-left: 2px; font-family: var(--w-num); color: var(--w-fg); cursor: help; }
.xpChip[data-band="edge"] { --band: var(--w-warn); }
.xpChip[data-band="penalty"] { --band: var(--w-down); color: var(--w-down); }
.xpDot { width: 6px; height: 6px; border-radius: 50%; background: var(--band); flex: none; }
/* The steps as a path: a thin line joins the markers. */
.rail { position: relative; display: flex; flex-direction: column; gap: 3px; }
.rail::before { content: ''; position: absolute; left: 4.5px; top: 8px; bottom: 8px; width: 1px; background: var(--w-line); }
.mk { position: relative; z-index: 1; flex: none; width: 10px; height: 1.4em; display: inline-flex; align-items: center; justify-content: center; }
.tick { font-size: calc(9px * var(--w-text-scale, 1)); color: var(--w-accent); background: var(--w-panel); }
.diamond { width: 7px; height: 7px; transform: rotate(45deg); background: var(--w-accent); box-shadow: 0 0 5px var(--w-accent); }
.ring { width: 7px; height: 7px; border-radius: 50%; border: 1px solid var(--w-faint); background: var(--w-panel); }
.lvl { font-size: var(--w-fs-sm); padding-left: 6px; }
.banner { margin: 4px calc(-1 * var(--w-pad)) 0; }
.k {
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
}
.runLine { white-space: nowrap; }
.runOpen { background: none; border: 0; padding: 0; color: inherit; font: inherit; cursor: pointer; }
.runOpen:hover :global(.w-num) { color: var(--w-accent); }
.pausedChip { color: var(--w-warn); }
.pausedChip i { font-size: calc(9px * var(--w-text-scale, 1)); }
.arrowBtn { width: calc(24px * var(--w-text-scale, 1)); padding: 0; justify-content: center; }
.keys { display: flex; align-items: center; gap: 10px; font-size: var(--w-fs-xs); white-space: nowrap; }
.glyph { display: inline-flex; vertical-align: -2px; }
.setKeys { margin-left: auto; cursor: pointer; }
.actHead {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  margin-top: 4px;
  font-size: var(--w-fs-caps);
  letter-spacing: 0.06em;
  text-transform: var(--w-caps-case);
  color: var(--w-dim);
  font-family: var(--w-caps-face);
}
.prog {
  height: 4px;
  margin-bottom: 3px;
  border-radius: var(--w-r-sm);
  background: var(--w-line);
  overflow: hidden;
}
.prog i { display: block; height: 100%; background: var(--w-accent); }
.textBtn { display: inline-flex; align-items: center; width: auto; padding: 0 6px; gap: 4px; white-space: nowrap; font-size: var(--w-fs-sm); }
.body {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 6px var(--w-pad) 8px;
}
.steps {
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.now {
  margin: 0 calc(-1 * var(--w-pad));
  padding: 3px var(--w-pad);
  background: var(--w-accent-soft);
  box-shadow: inset 2px 0 0 var(--w-accent);
}
.next { color: var(--w-dim); }
.done { color: var(--w-faint); font-size: var(--w-fs-sm); }
.doneText { text-decoration: line-through; text-decoration-color: color-mix(in srgb, var(--w-faint) 55%, transparent); }
.sub { padding-left: 16px; font-size: var(--w-fs-sm); }
.callout {
  margin-top: 4px;
  padding: 4px 8px;
  background: var(--w-accent-soft);
  border-left: 2px solid var(--w-accent);
  border-radius: var(--w-r-sm);
}
.build {
  margin-top: 4px;
  border-top: 1px solid var(--w-line);
  padding-top: 4px;
}
</style>
