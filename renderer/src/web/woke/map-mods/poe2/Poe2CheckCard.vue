<template>
  <!-- PoE 2's Alt+M card (Guy's pick A): PoE 1's map check card with a
       waystone's four numbers in place of the juice score. -->
  <WPanel :title="result.name" size-key="verdict" :hotkey="config.hotkey" width="26rem" max-height="80vh" data-testid="poe2-check-card">
    <template #actions>
      <span class="w-dim text-xs whitespace-nowrap pr-2">{{ result.base !== result.name ? result.base : '' }}</span>
    </template>
    <div :class="[$style.verdict, $style[result.verdict]]">
      <div :class="$style.badge">{{ VERDICT_LABEL[result.verdict] }}</div>
      <div class="flex flex-col min-w-0">
        <span :class="$style.headline">{{ poe2Headline(result) }}</span>
        <span v-if="result.uses != null" class="w-dim text-xs">{{ result.uses }} {{ result.uses === 1 ? 'use' : 'uses' }} left</span>
      </div>
    </div>
    <div v-if="result.numbers" :class="$style.numbers" data-testid="poe2-check-numbers">
      <div v-for="k in WAYSTONE_MINS" :key="k" :class="$style.number" :title="numberTitle(k)">
        <span class="w-num" :class="[$style.value, minOf(k) ? (minOf(k)!.met ? 'w-up' : 'w-down') : '']">{{ k === 'revives' ? '' : '+' }}{{ result.numbers[k] }}{{ k === 'revives' ? '' : '%' }}</span>
        <span class="w-dim text-xs"><RewardIcons :rewards="{ [k]: null }" /> {{ MIN_WORD[k] }}</span>
      </div>
    </div>
    <div v-if="result.mins.length" class="px-3 py-1 text-xs flex gap-2">
      <span class="w-dim flex-1">Your minimums</span>
      <span class="w-num" :class="metAll ? 'w-up' : 'w-down'">{{ metCount }} of {{ result.mins.length }} met</span>
    </div>
    <div class="w-group-label">Mods</div>
    <div v-if="!result.mods.length" class="w-dim px-3 pb-2">No mods</div>
    <div v-for="(m, i) in result.mods" :key="`${i}:${m.line}`" :class="[$style.mod, { 'w-dim': m.rating === 'ok' }]" data-verdict-mod>
      <WRateChip v-if="m.mod" :rating="m.rating" @rate="rate(m, $event)" />
      <span v-else :class="$style.gap" />
      <span v-mod-tip="tipOf(m)" class="flex-1 text-left">{{ m.line }}<span v-if="!m.mod" class="w-faint"> (not recognised)</span></span>
      <RewardIcons v-if="m.mod && 'rewards' in m.mod" :rewards="m.mod.rewards" />
    </div>
  </WPanel>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WPanel } from '../../ui'
import WRateChip from '../../ui/WRateChip.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { RATE_TITLE, VERDICT_LABEL } from '../rules'
import type { ModRating } from '../rules'
import type { MapModsWidget } from '../widget'
import RewardIcons from './RewardIcons.vue'
import { poe2Headline } from './check'
import type { Poe2CheckResult } from './check'
import { poe2State } from './state'
import { familyKey } from './waystone-rules'
import type { RatedLine, TabletMod, WaystoneFamily } from './waystone-rules'
import { MIN_TITLE, MIN_WORD, WAYSTONE_MINS } from './waystone-regex'
import type { WaystoneMin } from './waystone-regex'

const props = defineProps<{ result: Poe2CheckResult, config: MapModsWidget }>()
const emit = defineEmits<{ (e: 'rated'): void }>()

const metCount = computed(() => props.result.mins.filter(m => m.met).length)
const metAll = computed(() => metCount.value === props.result.mins.length)
const minOf = (k: WaystoneMin) => props.result.mins.find(m => m.key === k)

function numberTitle (k: WaystoneMin): string {
  const m = minOf(k)
  return m ? `${MIN_TITLE[k]}: you want ${m.need}${k === 'revives' ? '' : '%'}` : MIN_WORD[k]
}

function tipOf (m: RatedLine<WaystoneFamily | TabletMod>): ModLine {
  if (!m.mod) return { head: 'Mod', text: m.line, notes: ['Not a mod this list knows, so it has no rating'] }
  return { head: props.result.tab === 'waystone' ? 'Waystone mod' : 'Tablet mod', text: m.line, notes: [RATE_TITLE[m.rating]] }
}

function rate (m: RatedLine<WaystoneFamily | TabletMod>, next: ModRating) {
  if (!m.mod) return
  const s = poe2State(props.config)
  const tab = props.result.tab === 'waystone' ? s.waystone : s.tablet
  const ratings = { ...tab.ratings }
  if (next === 'ok') delete ratings[familyKey(m.mod)]
  else ratings[familyKey(m.mod)] = next
  tab.ratings = ratings
  emit('rated')
}
</script>

<style module>
.gap { flex: none; width: 3.4em; }
.verdict { display: flex; align-items: center; gap: 12px; padding: 10px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.badge {
  flex: none; min-width: 44px; height: 44px; padding: 0 8px; border-radius: var(--w-r-md);
  display: flex; align-items: center; justify-content: center; font-weight: 600; font-size: var(--w-fs-md); color: var(--w-accent-fg);
}
.headline { font-weight: 600; }
.skip { background: color-mix(in srgb, var(--w-down) 12%, transparent); }
.skip .badge { background: var(--w-down); }
.skip .headline { color: var(--w-down); }
.careful { background: color-mix(in srgb, var(--w-warn) 10%, transparent); }
.careful .badge { background: var(--w-warn); }
.careful .headline { color: var(--w-warn); }
.run { background: color-mix(in srgb, var(--w-up) 10%, transparent); }
.run .badge { background: var(--w-up); }
.run .headline { color: var(--w-up); }
.numbers { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 4px; padding: 8px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.number { display: flex; flex-direction: column; align-items: center; padding: 4px 6px; border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.value { font-size: var(--w-fs-lg); font-weight: 600; }
.mod { display: flex; align-items: center; gap: 8px; padding: 3px var(--w-pad); font-size: var(--w-fs-md); border-bottom: 1px solid var(--w-line-soft); }
</style>
