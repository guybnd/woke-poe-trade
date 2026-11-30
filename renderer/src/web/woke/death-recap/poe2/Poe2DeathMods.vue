<template>
  <!-- PoE 2: rated with Map mods' waystone ratings; the chip rates the family there. -->
  <div v-for="(mod, i) in rated" :key="`${i}:${mod.text}`"
    :class="[$style.mod, { 'w-dim': mod.rating === 'ok' }]" data-death-mod>
    <WRateChip v-if="mod.key" :rating="mod.rating" :clickable="!!config" @rate="rate(mod, $event)" />
    <span v-else :class="$style.gap" />
    <span v-mod-tip="{ head: 'Waystone mod', text: mod.text, notes: [mod.key ? RATE_TITLE[mod.rating] : 'Not a mod this list knows, so it has no rating'] }" class="flex-1 text-left">
      <span style="white-space: pre-line;">{{ mod.text }}</span><span v-if="!mod.key" class="w-faint"> (not recognised)</span>
    </span>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import WRateChip from '../../ui/WRateChip.vue'
import { findMapModsConfig } from '../../map-mods/check'
import { RATE_TITLE } from '../../map-mods/rules'
import type { ModRating } from '../../map-mods/rules'
import { loadWaystoneData, poe2State, waystoneData } from '../../map-mods/poe2/state'
import { defaultWaystoneRatings, withRating } from '../../map-mods/poe2/waystone-rules'
import type { RunRecord } from '../death-log'
import { rateDeathMods } from './ratings'
import type { RatedDeathMod } from './ratings'

const props = defineProps<{ run: RunRecord }>()

loadWaystoneData()
const config = computed(() => findMapModsConfig())
const rated = computed(() => {
  const c = config.value
  // Read only here: poe2State fills in missing settings, which a computed mustn't write.
  const ratings = c ? (c.poe2?.waystone?.ratings ?? defaultWaystoneRatings()) : {}
  return rateDeathMods(props.run.mods ?? [], props.run.unknown ?? [], waystoneData.value, ratings)
})

function rate (mod: RatedDeathMod, next: ModRating) {
  if (!mod.key || !config.value) return
  const s = poe2State(config.value)
  s.waystone.ratings = withRating(s.waystone.ratings, mod.key, next)
}
</script>

<style module>
.gap { flex: none; width: 3.4em; }
.mod {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  width: 100%;
  padding: 3px var(--w-pad);
  text-align: left;
}
</style>
