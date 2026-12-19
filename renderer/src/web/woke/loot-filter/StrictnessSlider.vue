<template>
  <span :class="$style.lab">Strictness</span>
  <!-- Seven named notches (Guy's pick A, 2026-12-19, WOKEPOET-1093): the
       range input sits on top, see-through, so a click on a notch, a drag,
       the keys and the tests all work as on a plain slider. The current
       notch reads the level's full name; League start dims the capped ones. -->
  <span :class="$style.ladder" :style="{ '--n': LEVEL_NAMES.length - 1 }" data-strict-ladder>
    <span v-for="(nm, i) in LEVEL_NAMES" :key="nm" :class="[$style.notch, { [$style.past]: i < shownLvl, [$style.cur]: i === shownLvl, [$style.capped]: start && i > start.cap }]" :style="{ '--i': i }" aria-hidden="true">
      <i />
      <b v-if="i === shownLvl" :class="$style.val" data-currency-strict-level :title="strictLine">{{ nm }}</b>
      <em v-else><span v-if="start && i > start.cap" class="fas fa-lock" />{{ SHORT_LEVELS[i] }}</em>
    </span>
    <input type="range" min="0" max="6" step="1" :value="shownLvl" :class="$style.range" aria-label="Strictness" :aria-valuetext="LEVEL_NAMES[shownLvl]" :title="strictLine"
      @input="dragLvl = Number(($event.target as HTMLInputElement).value)"
      @change="setLevel(Number(($event.target as HTMLInputElement).value))">
  </span>
  <!-- The tuning (Guy's picks, 2026-12-02): Standard (about NeverSink's levels, the default) or Woke tuned (Guy's). -->
  <span v-if="tune" :class="$style.tune" role="group" aria-label="Tuning" data-filter-tuning>
    <button v-for="t in TUNING_IDS" :key="t" type="button" :class="[$style.tuneBtn, (c.tuning ?? DEFAULT_TUNING) === t && $style.tuneOn]" :aria-pressed="(c.tuning ?? DEFAULT_TUNING) === t" :title="TUNING_TIPS[t]" @click="setTuningPick(t)">{{ TUNING_NAMES[t] }}</button>
  </span>
  <WButton v-if="c.mult != null" size="sm" variant="ghost" icon="fas fa-undo" :title="`Back to the filter's strictness, ${LEVEL_NAMES[level]} now`" @click="c.mult = null">Default</WButton>
  <!-- League start mode (Guy's pick A, 2026-12-01): days left; hover says what it does, click turns it off for this league. -->
  <button v-if="start" type="button" :class="$style.start" data-league-start :aria-label="`League start mode, ${startLeft} ${startLeft === 1 ? 'day' : 'days'} left. Turn off for this league`" :title="startTip" @click="startOff"><i class="fas fa-flag" aria-hidden="true" /> League start · {{ startLeft }}d</button>
  <StrictnessMenu :store="store" :config="config" />
  <!-- An icon and a number (Guy 2026-11-30). Custom steps have their own chip beside it: Strictness still moves those. -->
  <button v-if="mine && openAlways" type="button" :class="$style.ov" :aria-label="`${mine} set by hand`" :title="`Set by hand: ${mine} ${mine === 1 ? 'row or section' : 'rows and sections'} Strictness doesn't move (a step, Always or hidden). Click to list them`" data-loot-overrides @click="openAlways()"><i class="fas fa-user" aria-hidden="true" /> {{ mine }}</button>
</template>

<script setup lang="ts">
// The one Strictness control (Guy's H1, 2026-11-28), on the Loot tab's All
// loot card and the Gear tab's Score (Guy's A, 2026-11-29): one value, so
// it moves Loot's step prices and the Gear line together. With the filter's
// level ours to set it sets that level (the Maps ladder and the in-game
// hotkeys step the same one); on a filter file's own level it sets a
// multiplier the Gear line follows too (store.lineLevel).
import { computed, inject, ref } from 'vue'
import { WButton, toast } from '../ui'
import { alwaysLists, mineCount } from './always-on'
import { runNotes } from './run-notes'
import StrictnessMenu from './StrictnessMenu.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { levelsOn } from './widget'
import { levelOf, shownLevel, slotMult, strictMult } from './currency-weights'
import { lootPriceText } from './loot-game'
import { LEVEL_NAMES } from './strictness'
import { startDaysLeft } from './league-start'
import { lineOf } from './weight-settings'
import { DEFAULT_TUNING, TUNING_IDS, TUNING_NAMES } from './tuning'
import type { TuningId } from './tuning'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // The tuning switch: on the Loot tab's All loot card; the Gear and Flasks
  // tabs' rows are too narrow for it (layout audit).
  tune?: boolean
}>()

const c = computed(() => props.config.presets.currency)
const level = computed(() => levelOf(props.store.doc.value?.strictness ?? null))
const lvlNow = computed(() => shownLevel(c.value, props.store.doc.value?.strictness ?? null))
const dragLvl = ref<number | null>(null)
const shownLvl = computed(() => dragLvl.value ?? lvlNow.value)
// The notches' short names; the current one shows LEVEL_NAMES' full name.
const SHORT_LEVELS = ['Soft', 'Regular', 'Semi', 'Strict', 'Very', 'Uber', 'Uber+'] as const
// The overrides chip (Guy's B2): opens the Loot tab's Always on page, where
// it's offered (not on the Gear tab).
const openAlways = inject<(() => void) | null>('lootOpenAlways', null)
// Leaves out custom steps (the Loot tab's sliders chip counts those): Strictness still moves them.
const mine = computed(() => {
  if (!c.value.on) return 0
  const l = alwaysLists(c.value, props.store.currencyItems.value)
  return mineCount(l) - (l.shown.find(g => g.id === 'ownsteps')?.rows.filter(r => r.mine).length ?? 0)
})
// League start mode (league-start.ts): on in a new league's first days.
const start = computed(() => props.store.leagueStart.value)
const startLeft = computed(() => start.value ? startDaysLeft(start.value) : 0)
const startTip = computed(() => start.value
  ? `League start: all currency and fragments show, Strictness at most ${LEVEL_NAMES[start.value.cap]}, until prices settle. Click to turn off for this league`
  : '')
function startOff () {
  props.store.leagueStartOff()
  toast('League start mode off for this league: Strictness and the Currency page are back to your settings.')
}
async function setLevel (n: number) {
  const ns = props.config.neversink
  if (!levelsOn(props.config)) {
    dragLvl.value = null
    c.value.mult = n === level.value ? null : strictMult(n)
    return
  }
  c.value.mult = null
  if (n === ns.level) { dragLvl.value = null; return }
  const auto = props.config.strictAuto
  if (auto.on) auto.paused = true
  // Not saved (Guy 2026-11-30): the editor shows the new level and stays
  // open; its Unsaved bar has Save + reload and Discard.
  const undo = await props.store.setLevel(n, { hold: true }).catch(() => null)
  dragLvl.value = null
  if (!undo) return
  // Said once a run (Guy's B2): what you set by hand stays where it is.
  if (mine.value && openAlways && !runNotes.overrides) {
    runNotes.overrides = true
    toast(`Loot filter: ${LEVEL_NAMES[n]}. What you set by hand (${mine.value}) stays as it is.`)
  }
}
const TUNING_TIPS: Record<TuningId, string> = {
  std: 'Standard: each Strictness level shows about what NeverSink\'s filter does',
  woke: 'Woke tuned: currency stays through Strict (PoE 2: from 0.2 ex); cheap cards, cheap uniques and plain rares go from Strict; campaign gear goes sooner'
}
// Unset is the default (Standard), so a saved profile stays small.
function setTuningPick (t: TuningId) {
  if (t === DEFAULT_TUNING) delete c.value.tuning
  else c.value.tuning = t
}
// The Gear line at that level, in points (×2 = +10).
function gearLine (n: number) {
  const p = Math.round(10 * Math.log2(lineOf(props.config.presets.weights, n)))
  return p > 0 ? `+${p}` : String(p)
}
// What moving it does, as the slider's hover text only (Guy 2026-11-29:
// the line under it was "sloptext").
const strictLine = computed(() => {
  // League start mode: the filter uses no stricter than its cap.
  const n = Math.min(dragLvl.value ?? lvlNow.value, start.value?.cap ?? 6)
  const p = Math.round(Math.abs(strictMult(n) - 1) * 100)
  // Per slot: one min price a slot (a 2x4 needs 8 of them); steps stay put.
  const at = c.value.line * slotMult(n)
  const slot = `Loot shows from ${lootPriceText(at)} a slot`
  return `${c.value.slotV === 1 ? slot : n === 2 ? 'Steps at your prices' : `Steps ${n > 2 ? '+' : '−'}${p}%, every page`}${props.config.presets.weights.on ? `; Gear line ${gearLine(n)}` : ''}`
})
</script>

<style module>
.lab { color: #e2d3ad; font-size: var(--w-fs-sm); }
.ladder { --w: 3.4rem; position: relative; display: inline-flex; flex: none; width: calc(var(--w) * 7); height: 2.15rem; }
.ladder::before { content: ''; position: absolute; left: calc(var(--w) / 2); right: calc(var(--w) / 2); top: 7px; height: 2px; background: #3a2e1f; }
.ladder:focus-within::before { background: #6b5530; }
.notch { position: absolute; top: 0; left: calc(var(--w) * var(--i)); width: var(--w); display: grid; justify-items: center; gap: 3px; pointer-events: none; }
.notch i { width: 9px; height: 9px; margin-top: 3px; transform: rotate(45deg); background: #241c12; border: 1px solid #6b5a40; position: relative; }
.past i { background: #8a6a3a; border-color: var(--w-accent, #c8a565); }
.cur i { width: 12px; height: 12px; margin-top: 1.5px; background: #ffd27a; border-color: #fff2c8; box-shadow: 0 0 6px var(--w-accent, #c8a565); }
.notch em { font-style: normal; font-family: var(--w-label); font-size: var(--w-fs-xs); color: var(--w-faint, #6b5a40); white-space: nowrap; display: inline-flex; align-items: center; gap: 3px; }
.notch em :global(.fa-lock) { font-size: 0.75em; }
.capped i, .capped em { opacity: .5; }
/* The real slider, see-through over the notches: one thumb a notch wide, so
   its stops land on the notches. */
.range { position: absolute; inset: 0 0 auto 0; width: 100%; height: 1.2rem; margin: 0; opacity: 0; cursor: pointer; -webkit-appearance: none; appearance: none; }
.range::-webkit-slider-thumb { -webkit-appearance: none; width: var(--w); height: 1.2rem; }
.ov { font-size: var(--w-fs-xs); padding: 1px 8px; border-radius: 10px; border: 1px solid var(--w-accent, #c8a565); color: var(--w-accent, #c8a565); background: none; cursor: pointer; white-space: nowrap; }
.ov:focus-visible { outline: 2px solid var(--w-accent, #c8a565); outline-offset: 1px; }
.start { font-size: var(--w-fs-xs); padding: 1px 8px; border-radius: 10px; border: 1px solid #6fbf7a; color: #8fd49a; background: none; cursor: pointer; white-space: nowrap; }
.start:focus-visible { outline: 2px solid #6fbf7a; outline-offset: 1px; }
.tune { display: inline-flex; flex: none; border: 1px solid var(--w-border, #4a3c26); border-radius: 10px; overflow: hidden; }
.tuneBtn { font-size: var(--w-fs-xs); padding: 1px 8px; border: 0; background: none; color: #a8987a; cursor: pointer; white-space: nowrap; }
.tuneBtn + .tuneBtn { border-left: 1px solid var(--w-border, #4a3c26); }
.tuneOn { background: rgba(200, 165, 101, 0.18); color: var(--w-accent, #c8a565); }
.tuneBtn:focus-visible { outline: 2px solid var(--w-accent, #c8a565); outline-offset: -2px; }
.val { font-family: var(--w-label); font-size: var(--w-fs-sm); font-weight: 400; color: var(--w-accent, #c8a565); white-space: nowrap; line-height: 1.1; pointer-events: auto; }
</style>
