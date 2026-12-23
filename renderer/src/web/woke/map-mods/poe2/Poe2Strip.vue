<template>
  <!-- The Ctrl+D strip on a PoE 2 waystone or tablet (Guy's pick A): the
       verdict, why, the four numbers, and the mods you rated, rateable here. -->
  <div v-if="result" :class="[$style.strip, $style[result.verdict]]" data-testid="poe2-map-strip">
    <div :class="$style.row">
      <span :class="$style.badge">{{ VERDICT_LABEL[result.verdict] }}</span>
      <span class="w-trunc flex-1" :class="$style.headline">{{ poe2Headline(result) }}</span>
      <span v-if="result.numbers" :class="$style.nums">
        <span v-for="k in WAYSTONE_MINS" :key="k" :title="MIN_TITLE[k]" :class="minClass(k)">
          <RewardIcons :rewards="{ [k]: null }" /><span class="w-num">{{ result.numbers[k] }}{{ k === 'revives' ? '' : '%' }}</span>
        </span>
      </span>
      <span v-else-if="result.uses != null" class="w-dim text-xs">{{ result.uses }} {{ result.uses === 1 ? 'use' : 'uses' }} left</span>
    </div>
    <div v-for="(m, i) in rated" :key="`${i}:${m.line}`" :class="$style.mod">
      <WRateChip :rating="m.rating" @rate="rate(m, $event)" />
      <span v-mod-tip="{ head: result.tab === 'waystone' ? 'Waystone mod' : 'Tablet mod', text: m.line, notes: [RATE_TITLE[m.rating]] }" class="flex-1 w-trunc">{{ m.line }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import WRateChip from '../../ui/WRateChip.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import { RATE_TITLE, VERDICT_LABEL } from '../rules'
import type { ModRating } from '../rules'
import { ensureMapModsConfig, findMapModsConfig } from '../check'
import RewardIcons from './RewardIcons.vue'
import { checkPoe2Item, poe2Headline } from './check'
import { loadWaystoneData, poe2State, waystoneData } from './state'
import { familyKey, withRating } from './waystone-rules'
import type { RatedLine, TabletMod, WaystoneFamily } from './waystone-rules'
import { MIN_TITLE, WAYSTONE_MINS } from './waystone-regex'
import type { WaystoneMin } from './waystone-regex'

const props = defineProps<{ item: ParsedItem }>()

loadWaystoneData()
// Set up with its defaults on the first waystone or tablet checked, as PoE 1's strip.
watch(() => props.item, () => { ensureMapModsConfig() }, { immediate: true })
const config = computed(() => findMapModsConfig())
const result = computed(() => {
  const data = waystoneData.value
  const c = config.value
  // Off in Map mods' settings, as PoE 1's strip.
  if (!data || !c || c.stripOnPriceCheck === false) return null
  return checkPoe2Item(props.item.rawText, data, poe2State(c))
})
// Only the mods with a rating: the strip stays short, the card has them all.
const rated = computed(() => (result.value?.mods ?? []).filter(m => m.mod && m.rating !== 'ok'))

function minClass (k: WaystoneMin) {
  const m = result.value?.mins.find(x => x.key === k)
  return [m ? (m.met ? 'w-up' : 'w-down') : '', 'inline-flex items-center gap-1']
}

function rate (m: RatedLine<WaystoneFamily | TabletMod>, next: ModRating) {
  if (!m.mod || !config.value || !result.value) return
  const s = poe2State(config.value)
  const tab = result.value.tab === 'waystone' ? s.waystone : s.tablet
  tab.ratings = withRating(tab.ratings, familyKey(m.mod), next)
}
</script>

<style module>
.strip { display: flex; flex-direction: column; gap: 2px; padding: 4px 6px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); font-size: var(--w-fs-md); }
.row { display: flex; align-items: center; gap: 8px; min-width: 0; }
.badge { flex: none; font-size: var(--w-fs-xs); font-weight: 600; padding: 1px 6px; border-radius: var(--w-r-sm); color: var(--w-accent-fg); background: var(--w-up); }
.skip .badge { background: var(--w-down); }
.careful .badge { background: var(--w-warn); }
.headline { font-size: var(--w-fs-sm); }
.skip .headline { color: var(--w-down); }
.careful .headline { color: var(--w-warn); }
.nums { display: inline-flex; gap: 8px; flex: none; font-size: var(--w-fs-xs); }
.mod { display: flex; align-items: center; gap: 8px; font-size: var(--w-fs-sm); }
</style>
