<template>
  <span :class="$style.lab">Strictness</span>
  <input type="range" min="0" max="6" step="1" :value="dragLvl ?? lvlNow" :class="$style.range" aria-label="Strictness" :aria-valuetext="LEVEL_NAMES[dragLvl ?? lvlNow]" :title="strictLine"
    @input="dragLvl = Number(($event.target as HTMLInputElement).value)"
    @change="setLevel(Number(($event.target as HTMLInputElement).value))">
  <b :class="$style.val" data-currency-strict-level :title="strictLine">{{ LEVEL_NAMES[dragLvl ?? lvlNow] }}</b>
  <WButton v-if="c.mult != null" size="sm" variant="ghost" icon="fas fa-undo" :title="`Back to the filter's strictness, ${LEVEL_NAMES[level]} now`" @click="c.mult = null">Default</WButton>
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
import { LEVEL_NAMES } from './strictness'
import { lineOf } from './weight-settings'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
}>()

const c = computed(() => props.config.presets.currency)
const level = computed(() => levelOf(props.store.doc.value?.strictness ?? null))
const lvlNow = computed(() => shownLevel(c.value, props.store.doc.value?.strictness ?? null))
const dragLvl = ref<number | null>(null)
// The overrides chip (Guy's B2): opens the Loot tab's Always on page, where
// it's offered (not on the Gear tab).
const openAlways = inject<(() => void) | null>('lootOpenAlways', null)
// Leaves out custom steps (the Loot tab's sliders chip counts those): Strictness still moves them.
const mine = computed(() => {
  if (!c.value.on) return 0
  const l = alwaysLists(c.value, props.store.currencyItems.value)
  return mineCount(l) - (l.shown.find(g => g.id === 'ownsteps')?.rows.filter(r => r.mine).length ?? 0)
})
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
  const wasPaused = auto.paused
  if (auto.on) auto.paused = true
  const hadEdits = props.store.userDirty()
  const undo = await props.store.setLevel(n).catch(() => null)
  dragLvl.value = null
  if (undo) toast(`Loot filter: ${LEVEL_NAMES[n]}${levelNote(mine.value, hadEdits)}`, { undo: () => { auto.paused = wasPaused; undo() } })
}
// Said once a run (Guy's B2): what you set by hand stays where it is. And
// a switch saves the file, so unsaved edits went with it: say so.
function levelNote (overrides: number, hadEdits: boolean): string {
  const out: string[] = []
  if (overrides && openAlways && !runNotes.overrides) { runNotes.overrides = true; out.push(`what you set by hand (${overrides}) stays as it is`) }
  if (hadEdits) out.push('your unsaved edits were saved with it')
  return out.length ? `. ${out.join('; ').replace(/^./, x => x.toUpperCase())}.` : ''
}
// The Gear line at that level, in points (×2 = +10).
function gearLine (n: number) {
  const p = Math.round(10 * Math.log2(lineOf(props.config.presets.weights, n)))
  return p > 0 ? `+${p}` : String(p)
}
// What moving it does, as the slider's hover text only (Guy 2026-11-29:
// the line under it was "sloptext").
const strictLine = computed(() => {
  const n = dragLvl.value ?? lvlNow.value
  const p = Math.round(Math.abs(strictMult(n) - 1) * 100)
  // Per slot: one min price a slot (a 2x4 needs 8 of them); steps stay put.
  const at = c.value.line * slotMult(n)
  const slot = `Loot shows from ${Number(at.toPrecision(2))}c a slot`
  return `${c.value.slotV === 1 ? slot : n === 2 ? 'Steps at your prices' : `Steps ${n > 2 ? '+' : '−'}${p}%, every page`}${props.config.presets.weights.on ? `; Gear line ${gearLine(n)}` : ''}`
})
</script>

<style module>
.lab { color: #e2d3ad; font-size: var(--w-fs-sm); }
.range { width: min(22rem, 100%); accent-color: var(--w-accent, #c8a565); }
.ov { font-size: var(--w-fs-xs); padding: 1px 8px; border-radius: 10px; border: 1px solid var(--w-accent, #c8a565); color: var(--w-accent, #c8a565); background: none; cursor: pointer; white-space: nowrap; }
.ov:focus-visible { outline: 2px solid var(--w-accent, #c8a565); outline-offset: 1px; }
.val { font-size: var(--w-fs-sm); color: var(--w-accent, #c8a565); min-width: 6.5em; font-variant-numeric: tabular-nums; }
</style>
