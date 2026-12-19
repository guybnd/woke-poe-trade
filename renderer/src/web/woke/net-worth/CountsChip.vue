<template>
  <!-- What Per hour counts, as one chip (Guy's pick A, 2026-12-19): the time
       (rate-time.ts, shared by every tool) and Loot / + Inflation (inflation.ts).
       A click or right-click opens both switches in one menu. -->
  <WChip clickable :title="tip" data-counts-chip @click="open" @contextmenu.prevent="open">
    <span class="w-num">{{ timeLabel }} · {{ lootLabel }}</span><i class="fas fa-caret-down" :class="$style.caret" aria-hidden="true" />
  </WChip>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { AppConfig, saveConfig } from '@/web/Config'
import { WChip, openMenu } from '../ui'
import { menuState, refreshMenu, type MenuEntry } from '../ui/layer'
import { ensureWokeConfig } from '../modules'
import { rateTimeOf } from '../shared/rate-time'
import type { RateTime, RateTimeHolder } from '../shared/rate-time'
import { inflationNow } from './inflation-now'

const SYNCED = 'Every per hour in the app uses this.'
const TIMES: Array<{ value: RateTime, label: string, title: string }> = [
  { value: 'play', label: 'Play', title: `Maps and other areas. Hideout, town, AFK and game closed left out.\n${SYNCED}` },
  { value: 'hub', label: '+ Hideout', title: `Hideout and town count too. AFK and game closed left out.\n${SYNCED}` },
  { value: 'all', label: 'All', title: `All time, AFK and game closed included.\n${SYNCED}` }
]
const LOOT = [
  { on: false, label: 'Loot', title: 'Per hour and today count items that came or went.\nPrice moves on what you held are left out' },
  { on: true, label: '+ Inflation', title: 'Per hour and today count price moves on what you held too' }
]

const time = computed(() => rateTimeOf(AppConfig() as unknown as RateTimeHolder))
const inflation = computed(() => inflationNow())
const timeLabel = computed(() => TIMES.find(t => t.value === time.value)?.label ?? 'Play')
const lootLabel = computed(() => inflation.value ? '+ Inflation' : 'Loot')
const tip = computed(() => `Per hour counts: ${TIMES.find(t => t.value === time.value)?.title.split('\n')[0] ?? ''}\n${inflation.value ? LOOT[1].title.split('\n')[0] : LOOT[0].title.split('\n')[0]}.\nClick to change`)

function pickTime (t: RateTime) {
  ensureWokeConfig(AppConfig()).woke.rateTime = t
  saveConfig()
}
function pickInflation (on: boolean) {
  const woke = ensureWokeConfig(AppConfig()).woke
  if (on) woke.inflation = true
  else delete woke.inflation
  saveConfig()
}
// A pick keeps the menu open, redrawn with the new state lit.
function redraw () {
  const m = menuState.value
  if (!m) return
  m.items = entries()
  refreshMenu()
}
function entries (): MenuEntry[] {
  return [
    { separator: true, heading: 'Time counted', headingIcon: 'fas fa-clock' },
    { switch: true, options: TIMES.map(t => ({ label: t.label, title: t.title, on: t.value === time.value, action: () => { pickTime(t.value); redraw() } })) },
    { separator: true, heading: 'Counts', headingIcon: 'fas fa-coins' },
    { switch: true, options: LOOT.map(o => ({ label: o.label, title: o.title, on: o.on === inflation.value, action: () => { pickInflation(o.on); redraw() } })) }
  ]
}
function open (e: MouseEvent) {
  const r = (e.currentTarget as Element).getBoundingClientRect()
  openMenu({ x: r.left, y: r.bottom + 2, from: e.currentTarget as Element }, entries())
}
</script>

<style module>
.caret { margin-left: 4px; font-size: .8em; opacity: .7; }
</style>
