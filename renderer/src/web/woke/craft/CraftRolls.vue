<template>
  <!-- Divine Orb: each number's place in its range, and what a reroll does to the totals -->
  <table v-if="stats.length" :class="$style.divine" data-craft-divine>
    <thead><tr><th /><th>Now</th><th>Worst</th><th>Typical</th><th>Best</th><th>Upgrade chance <i :class="css.help" title="Chance one Divine raises this above what it is now. Worst and best: every number at its low or high end; typical: the middle of 600 Divines.">?</i></th></tr></thead>
    <tbody>
      <tr v-for="s in stats" :key="s.key">
        <td>{{ s.label }}</td>
        <td class="w-num"><b>{{ fmt(s.key, s.now) }}</b></td>
        <td class="w-num w-down">{{ fmt(s.key, s.worst) }}</td>
        <td class="w-num">{{ fmt(s.key, s.typical) }}</td>
        <td class="w-num w-up">{{ fmt(s.key, s.best) }}</td>
        <td class="w-num" :class="s.beat >= 0.5 ? 'w-up' : s.beat < 0.2 ? 'w-down' : ''">{{ pct(s.beat) }}</td>
      </tr>
    </tbody>
  </table>
  <section :class="[css.group, isShut('rolls') && css.shut]">
    <CraftGroupHead fold="rolls" tone="var(--w-accent)" title="Each number in its range" :count="rolls.length" />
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
  </section>
</template>

<script setup lang="ts">
import CraftGroupHead from './CraftGroupHead.vue'
import CraftText from './CraftText.vue'
import { rollPlace, type RollRow, type StatOutcome } from './divine'
import { isShut } from './folds'
import { pct } from './sim'
import css from './craft-lists.module.css'

defineProps<{ stats: StatOutcome[], rolls: RollRow[] }>()

const fmt = (key: string, v: number) => key.endsWith('dps') ? v.toFixed(1) : String(Math.round(v))
const placeColour = (p: number) => p >= 0.8 ? 'var(--w-up)' : p <= 0.25 ? 'var(--w-down)' : 'var(--w-accent)'
</script>

<style module>
.roll + .roll { border-top: 1px solid rgba(255, 255, 255, 0.05); }
.divine { border-collapse: collapse; font-size: var(--w-fs-md); width: 100%; max-width: 46rem; }
.divine th { text-align: right; font-weight: 400; color: var(--w-text-dim); font-size: var(--w-fs-sm); padding: 0 var(--w-s2); }
.divine td { text-align: right; padding: 1px var(--w-s2); border-top: 1px solid var(--w-border); }
.divine td:first-child, .divine th:first-child { text-align: left; }
.roll { display: grid; grid-template-columns: 4rem minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; font-size: var(--w-fs-md); padding: 4px var(--w-s2); }
.rollBars { display: flex; flex-direction: column; gap: 2px; }
.rollBar { display: grid; grid-template-columns: 7rem 3rem; gap: var(--w-s1); align-items: center; font-size: var(--w-fs-sm); text-align: right; }
.track { position: relative; height: 6px; border-radius: 3px; background: var(--w-well, rgba(255, 255, 255, 0.08)); }
.mark { position: absolute; top: -2px; width: 4px; height: 10px; margin-left: -2px; border-radius: 2px; }
</style>
