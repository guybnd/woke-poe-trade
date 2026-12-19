<template>
  <!-- How fresh the numbers are (polish pick A): a dot (green fresh, amber past
       an hour), then the read's age and poe.ninja's: "4m · ninja 12m". -->
  <span :class="$style.age" :title="tip" data-read-age>
    <i :class="[$style.dot, $style[tone]]" data-read-dot :data-tone="tone" /><i class="fas fa-sync-alt" :class="$style.icon" />{{ reading ? 'reading…' : at ? ago(at) : 'not read' }}<template v-if="ninjaAt"> · ninja {{ ago(ninjaAt) }}</template>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { ago, agoPhrase, nowMinute } from '../ui/format'

const props = defineProps<{
  // What was read ("Stash", "Sales", "Listings"), for the hover.
  what: string
  at: number | null | undefined
  ninjaAt?: number | null
  reading?: boolean
  // A sentence the footer used to carry, now in the hover.
  note?: string
}>()
const HOUR = 3_600_000
const tone = computed(() => props.reading ? 'busy' : !props.at || nowMinute.value - props.at > HOUR ? 'old' : 'fresh')
const tip = computed(() => [
  props.reading ? `${props.what}: reading…` : props.at ? `${props.what} read ${agoPhrase(props.at)}` : `${props.what} not read yet`,
  props.ninjaAt ? `poe.ninja prices from ${agoPhrase(props.ninjaAt)}` : 'poe.ninja prices loading',
  ...(props.note ? [props.note] : [])
].join('\n'))
</script>

<style module>
.age { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; color: var(--w-dim); font-size: var(--w-fs-xs); font-family: var(--w-num); }
.icon { font-size: calc(9px * var(--w-text-scale, 1)); color: var(--w-faint); }
.dot { width: 6px; height: 6px; border-radius: 50%; flex: none; }
.fresh { background: var(--w-up); box-shadow: 0 0 4px var(--w-up); }
.old { background: var(--w-warn); box-shadow: 0 0 4px var(--w-warn); }
.busy { background: var(--w-gold); box-shadow: 0 0 4px var(--w-gold); }
</style>
