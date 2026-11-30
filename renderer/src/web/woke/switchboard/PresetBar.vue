<template>
  <div :class="$style.bar">
    <span class="w-group-label" :class="$style.label">Start from</span>
    <div class="w-plates" :class="$style.seg" role="radiogroup" aria-label="Preset">
      <button v-for="p in presets" :key="p.id" type="button" role="radio"
        :aria-checked="active === p.id" :class="{ [$style.on]: active === p.id }"
        @click="pick(p)">{{ p.label }}</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { MODULES, PRESETS, applyPreset } from '../modules'
import type { Preset, WokeModulesConfig } from '../modules'
import { activeGame } from '../game'
import { toolGames } from '../game-profile'

const props = defineProps<{ config: { woke: WokeModulesConfig, widgets: Array<{ wmType: string }> } }>()

// This start's game's presets (Preset.games).
const presets = computed(() => PRESETS.filter(p => toolGames(p).includes(activeGame.value)))

// The preset whose module set matches the current switches, if any.
const active = computed(() => {
  const on = MODULES.filter(m => m.group !== 'apt' && !props.config.woke.off.includes(m.id)).map(m => m.id).sort().join()
  return presets.value.find(p => {
    const want = (p.on === 'all' ? MODULES.filter(m => m.group !== 'apt').map(m => m.id) : [...p.on]).sort().join()
    return want === on
  })?.id
})

function pick (p: Preset) { applyPreset(props.config, p) }
</script>

<style module>
.bar { display: flex; flex-direction: column; gap: 6px; padding: 10px var(--w-pad); }
.label { padding: 0; }
.seg {
  display: inline-flex;
  flex-wrap: wrap;
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  overflow: hidden;
  width: fit-content;
}
.seg button { background: none; border: 0; font: inherit; font-size: var(--w-fs-md); color: var(--w-dim); padding: 3px 10px; }
.seg button + button { border-left: 1px solid var(--w-line-soft); }
.seg button:hover { color: var(--w-fg); }
.seg button.on { background: var(--w-accent-soft); color: var(--w-accent); }
</style>
