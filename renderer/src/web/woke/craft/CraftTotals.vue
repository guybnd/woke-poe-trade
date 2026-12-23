<template>
  <!-- Divine Orb: what a reroll does to the item's totals -->
  <table :class="$style.divine" data-craft-divine>
    <thead><tr><th /><th>Now</th><th>Worst</th><th>Typical</th><th>Best</th><th>Upgrade <i :class="css.help" title="Chance one Divine raises this above what it is now. Worst and best: every number at its low or high end; typical: the middle of 600 Divines.">?</i></th></tr></thead>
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
</template>

<script setup lang="ts">
import type { StatOutcome } from './divine'
import { pct } from './sim'
import css from './craft-lists.module.css'

defineProps<{ stats: StatOutcome[] }>()
const fmt = (key: string, v: number) => key.endsWith('dps') ? v.toFixed(1) : String(Math.round(v))
</script>

<style module>
.divine { border-collapse: collapse; font-size: var(--w-fs-md); width: 100%; max-width: 46rem; }
.divine th { text-align: right; font-weight: 400; color: var(--w-text-dim); font-size: var(--w-fs-sm); padding: 0 var(--w-s1); white-space: nowrap; }
.divine td { text-align: right; padding: 1px var(--w-s1); border-top: 1px solid var(--w-border); }
.divine td:first-child, .divine th:first-child { text-align: left; }
</style>
