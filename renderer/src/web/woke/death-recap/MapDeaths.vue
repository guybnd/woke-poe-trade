<template>
  <!-- Under a row of Map history: each death there, then the map's mods. -->
  <div :class="$style.box" data-map-deaths>
    <div v-for="d in deaths" :key="d.id" :class="$style.death" class="w-num" data-map-death>
      <i class="fas fa-skull w-down" :class="$style.skull" aria-hidden="true" />
      <span class="font-semibold">{{ ordinal(d.nth) }} death</span>
      <span class="w-dim">{{ formatTimeOfDay(d.at) }}</span>
      <span>{{ shortTime(d.sinceEnterMs) }} {{ d.returned ? 'after coming back' : 'after entering' }}</span>
      <span v-if="d.voice" title="The last one to speak before you died">{{ d.voice.name }}, {{ shortTime(d.voice.msBefore) }} before</span>
      <span v-if="d.character !== char" class="w-dim">{{ d.character }}</span>
    </div>
    <DeathMods v-if="inMap" :run="run" />
  </div>
</template>

<script setup lang="ts">
import { formatTimeOfDay } from '../ui/format'
import DeathMods from './DeathMods.vue'
import { ordinal, shortTime } from './death-log'
import type { DeathRecord, RunRecord } from './death-log'

defineProps<{
  deaths: readonly DeathRecord[]
  // The map's mods, when they're known.
  run: RunRecord | null
  // The game has no mods to show for an area that isn't a map.
  inMap: boolean
  // Whose row it is: only another character's death is named.
  char: string | null
}>()
</script>

<style module>
.box { padding: 4px 0 8px; background: var(--w-panel-2); }
.death { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 10px; padding: 3px var(--w-pad); }
.skull { font-size: 0.8em; }
</style>
