<template>
  <!-- The Ctrl+D strip on a PoE 2 Logbook or Saga (0.5), in the waystone
       strip's place: what it does, then the remnant mods you marked in Map
       mods, rateable here. A Logbook has no mods of its own to check. -->
  <div v-if="show" :class="$style.strip" data-testid="poe2-expedition-strip">
    <div :class="$style.row">
      <span :class="$style.badge">{{ kind === 'saga' ? 'Saga' : 'Logbook' }}</span>
      <span class="w-trunc flex-1" :class="$style.headline">{{ headline }}</span>
    </div>
    <template v-if="rated.length">
      <div class="w-dim text-xs">Remnants to watch for:</div>
      <div v-for="r in rated" :key="remnantKey(r.mod)" :class="$style.mod">
        <WRateChip :rating="r.rating" @rate="rate(r.mod, $event)" />
        <span v-mod-tip="{ head: r.mod.kind === 'S' ? 'Remnant upside' : 'Remnant downside', text: r.mod.lines, notes: [RATE_TITLE[r.rating]] }" class="flex-1 w-trunc">{{ r.mod.lines.join(', ') }}</span>
      </div>
    </template>
    <div v-else-if="data" class="w-dim text-xs">Mark the remnant mods your build can't take in Map mods, Expedition tab, and they show here.</div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { ParsedItem } from '@/parser'
import WRateChip from '../../ui/WRateChip.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import { RATE_TITLE } from '../rules'
import type { ModRating } from '../rules'
import { findMapModsConfig } from '../check'
import { expeditionData, expeditionItemKind, loadExpeditionData, ratedRemnants, remnantKey, sagaLine } from './expedition'
import type { RemnantMod } from './expedition'
import { poe2State } from './state'
import { withRating } from './waystone-rules'

// always: the Alt+M card, which shows it whatever the strip setting.
const props = defineProps<{ item: ParsedItem, always?: boolean }>()

loadExpeditionData()
const data = expeditionData
const config = computed(() => findMapModsConfig())
const kind = computed(() => expeditionItemKind(props.item.info.refName))
// Off in Map mods' settings, as the waystone strip.
const show = computed(() => kind.value != null && config.value != null && (props.always || config.value.stripOnPriceCheck !== false))
const headline = computed(() => kind.value === 'saga'
  ? (sagaLine(props.item.info.refName) ?? 'Changes your next Logbook reveal')
  : 'Reveals an Ocean Biome with at least one Grand Expedition')
const rated = computed(() => {
  const c = config.value
  if (!data.value || !c) return []
  // Bad and Care only: a Want is a reason to go, not a warning.
  return ratedRemnants(data.value, poe2State(c).expedition.ratings).filter(r => r.rating !== 'good')
})

function rate (m: RemnantMod, next: ModRating) {
  const c = config.value
  if (!c) return
  const s = poe2State(c)
  s.expedition.ratings = withRating(s.expedition.ratings, remnantKey(m), next)
}
</script>

<style module>
.strip { display: flex; flex-direction: column; gap: 2px; padding: 4px 6px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); font-size: var(--w-fs-md); }
.row { display: flex; align-items: center; gap: 8px; min-width: 0; }
.badge { flex: none; font-size: var(--w-fs-xs); font-weight: 600; padding: 1px 6px; border-radius: var(--w-r-sm); color: var(--w-accent-fg); background: var(--w-accent); }
.headline { font-size: var(--w-fs-sm); }
.mod { display: flex; align-items: center; gap: 8px; font-size: var(--w-fs-sm); }
</style>
