<template>
  <!-- The Alt+F card's "By strictness" grid: one row per tier (PoE 1) or
       for the item (PoE 2), a dot per strictness level. -->
  <table :class="$style.grid" data-level-grid>
    <thead>
      <tr>
        <th />
        <th v-for="(s, l) in LEVEL_SHORT" :key="s" :class="{ [$style.now]: l === level }" :title="LEVEL_NAMES[l]">{{ s }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in rows" :key="r.key" :class="{ [$style.gridCur]: r.current }">
        <td>{{ r.label }}<span v-if="r.current" class="w-accent"> ◂</span></td>
        <td v-for="(st, l) in r.states" :key="l" :class="{ [$style.now]: l === level }" :title="r.titles?.[l] ?? `${LEVEL_NAMES[l]}: ${st === 'shows' ? 'shows' : st === 'hidden' ? 'hidden' : 'rule off'}`"
          :data-level-state="st">
          <span :class="[$style.dot, st === 'hidden' && $style.dotHidden, st === 'off' && $style.dotOff]" />
        </td>
      </tr>
    </tbody>
  </table>
</template>

<script setup lang="ts">
import { LEVEL_NAMES, LEVEL_SHORT } from './strictness'
import type { LevelGridRow } from './item-panel'

defineProps<{
  rows: LevelGridRow[]
  // The strictness in use (its column is marked).
  level: number | null
}>()
</script>

<style module>
.grid {
  border-collapse: collapse;
  font-size: var(--w-fs-xs);
}
.grid th {
  font-weight: normal;
  font-family: var(--w-mono);
  color: var(--w-faint);
  padding: 1px 0;
}
.grid td {
  text-align: center;
  padding: 3px 0;
  border-top: 1px solid var(--w-line-soft);
}
.grid td:first-child {
  text-align: left;
  padding-right: 6px;
  white-space: nowrap;
  color: var(--w-fg);
}
.grid .now {
  background: var(--w-accent-soft);
  color: var(--w-accent);
}
.gridCur td {
  background: var(--w-panel-2);
}
.dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--w-up);
}
.dotHidden {
  background: transparent;
  border: 1px solid var(--w-faint);
}
.dotOff {
  width: 8px;
  height: 1px;
  border-radius: 0;
  background: var(--w-faint);
}
</style>
