<template>
  <!-- The Maps tier slider on the Alt+F map card (Guy 2026-11-30): the same
       "Show normal maps from" as Loot › Maps. Tiers under it are greyed, this
       map's tier has a gold ring; a click, or Left / Right, moves it a step. -->
  <div :class="[$style.wrap, { [$style.dead]: disabled }]" data-map-tier-slider>
    <span class="w-dim">From tier</span>
    <span :class="$style.cells" role="slider" tabindex="0" aria-label="Show normal maps from tier" :aria-valuemin="1" :aria-valuemax="17" :aria-valuenow="from"
      :aria-valuetext="from > 16 ? 'none' : `tier ${from}`" :aria-disabled="disabled" @keydown.left.prevent="step(-1)" @keydown.right.prevent="step(1)">
      <button v-for="t in 16" :key="t" type="button" tabindex="-1" :class="[$style.cell, { [$style.off]: t < from, [$style.mine]: t === tier }]" :disabled="disabled"
        :title="disabled ? 'By price estimate: the price decides, not the tier' : t === from ? `Normal maps show from tier ${t}` : `Show normal maps from tier ${t}`" :data-map-tier="t" @click="set(t)">{{ t }}</button>
    </span>
    <b :class="$style.val" data-map-tier-from>{{ from <= 1 ? 'every tier' : from > 16 ? 'none' : `tier ${from}` }}</b>
    <WInfo :text="HELP" />
  </div>
</template>

<script setup lang="ts">
import { WInfo } from '../ui'

const props = defineProps<{
  from: number
  // This map's tier (the gold ring).
  tier: number | null
  // By price estimate: the slider doesn't decide.
  disabled?: boolean
}>()
const emit = defineEmits<{ set: [n: number] }>()
const HELP = `Normal maps from this tier up show; lower ones hide (Loot › Maps).
- Click a tier, or Left / Right, to move it.
- The gold ring is the map you checked.
- A tier set to Always show or Always hide on its own row wins over it.`
function set (n: number) {
  if (props.disabled) return
  const v = Math.min(17, Math.max(1, n))
  if (v !== props.from) emit('set', v)
}
const step = (d: number) => set(props.from + d)
</script>

<style module>
.wrap { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; font-size: var(--w-fs-sm); }
.dead { opacity: .45; }
.cells { display: inline-flex; gap: 2px; outline: none; }
.cells:focus-visible { box-shadow: 0 0 0 2px var(--w-accent, #c8a565); }
.cell { min-width: 20px; height: 20px; padding: 0 2px; border: 1px solid var(--w-line); background: #e8e8e8; color: #111; font-size: var(--w-fs-xs); cursor: pointer; }
.cell:disabled { cursor: default; }
.off { background: #2a2620; color: var(--w-faint); }
.mine { box-shadow: 0 0 0 2px var(--w-gold); z-index: 1; }
.val { color: var(--w-fg); font-weight: 400; }
</style>
