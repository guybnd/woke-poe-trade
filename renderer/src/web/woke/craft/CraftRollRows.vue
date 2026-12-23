<template>
  <!-- Each number's place in its range -->
  <div>
    <div v-for="r in rolls" :key="r.key" :class="$style.roll" data-craft-roll>
      <span v-if="r.unique" />
      <span v-else :class="[css.badge, css.chip]" :style="{ '--tone': r.gen === 'prefix' ? '#c9a45a' : '#7fb0c9' }">{{ r.gen === 'prefix' ? 'P' : 'S' }}{{ r.tier ? ` T${r.tier}` : '' }}</span>
      <span :class="css.rowText"><CraftText :text="r.text" /></span>
      <span :class="$style.rollBars">
        <span v-for="(v, j) in r.values" :key="j" :class="$style.rollBar">
          <span :class="$style.track"><span :class="$style.mark" :style="{ left: `${rollPlace(v) * 100}%`, background: placeColour(rollPlace(v)) }" /></span>
          <span class="w-num">{{ v.now }}</span>
        </span>
      </span>
    </div>
    <div v-if="!rolls.length" class="w-dim" :class="css.small">No numbers a Divine Orb can change.</div>
  </div>
</template>

<script setup lang="ts">
import CraftText from './CraftText.vue'
import { rollPlace, type RollRow } from './divine'
import css from './craft-lists.module.css'

defineProps<{ rolls: RollRow[] }>()
const placeColour = (p: number) => p >= 0.8 ? 'var(--w-up)' : p <= 0.25 ? 'var(--w-down)' : 'var(--w-accent)'
</script>

<style module>
.roll + .roll { border-top: 1px solid rgba(255, 255, 255, 0.05); }
.roll { display: grid; grid-template-columns: 3.4rem minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; font-size: var(--w-fs-md); padding: 4px var(--w-s1); }
.rollBars { display: flex; flex-direction: column; gap: 2px; }
.rollBar { display: grid; grid-template-columns: 6rem 2.6rem; gap: var(--w-s1); align-items: center; font-size: var(--w-fs-sm); text-align: right; }
.track { position: relative; height: 6px; border-radius: 3px; background: var(--w-well, rgba(255, 255, 255, 0.08)); }
.mark { position: absolute; top: -2px; width: 4px; height: 10px; margin-left: -2px; border-radius: 2px; }
</style>
