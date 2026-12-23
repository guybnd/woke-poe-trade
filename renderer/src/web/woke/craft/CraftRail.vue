<template>
  <!-- The currencies this item takes -->
  <div :class="$style.rail" data-craft-rail>
    <!-- Grades as the game counts them, I / II / III, in the orb's corner;
         the chips to switch show under the held orb only, and the mouse
         wheel over any orb changes its grade (Guy, 17 Dec). -->
    <div v-for="(o, i) in orbs" :key="o.id" :class="$style.railItem">
      <!-- A thin line where one kind of currency ends (Guy, 19 Dec, pick B). -->
      <span v-if="i && o.group !== orbs[i - 1].group" :class="$style.railGap" data-craft-rail-gap />
      <button
        v-item-tip="{ name: o.name, delay: 500 }"
        data-tip-while-quiet
        :class="[css.orb, { [css.on]: o.on, [$style.off]: !o.usable }]"
        :data-craft-action="o.family"
        @click="emit('pick', o.grade)"
        @wheel.prevent="emit('wheel', o.id, $event)">
        <WIcon :item="o.name" size="lg" fallback="fas fa-coins" title="" />
        <span v-if="o.grades.length > 1" :class="$style.gradeMark" data-craft-grade-mark>{{ o.mark }}</span>
        <span v-if="i < 9" :class="$style.keyMark" :data-craft-key-mark="i + 1">{{ i + 1 }}</span>
      </button>
      <div v-if="o.grades.length > 1 && o.on" :class="$style.grades">
        <button
          v-for="g in o.grades" :key="g.id"
          :class="[$style.grade, { [$style.gradeOn]: held === g.id, [$style.gradeEmpty]: g.empty }]"
          :title="g.empty ? `${g.title}: nothing on this item level fits it` : g.title"
          :data-craft-grade="g.id"
          @click="emit('pick', g.id)">{{ g.short }}</button>
      </div>
    </div>
    <template v-if="essences">
      <span v-if="orbs.length" :class="$style.railGap" data-craft-rail-gap />
      <button
        :class="[css.orb, { [css.on]: essences.on }]"
        :title="essences.open ? 'Essences: under the item. Click to fold them' : 'Essences: click to show them under the item'"
        data-craft-essences
        @click="emit('essences')">
        <WIcon :item="essences.icon" size="lg" fallback="fas fa-flask" title="" />
      </button>
    </template>
  </div>
</template>

<script setup lang="ts">
import { WIcon, vItemTip } from '../ui'
import type { RailOrb } from './rail'
import css from './craft-lists.module.css'

defineProps<{
  orbs: RailOrb[]
  /** The picked currency's id, its grade included. */
  held: string | null
  /** The Essences button; null when none adds to this item. */
  essences: { icon: string, on: boolean, open: boolean } | null
}>()
const emit = defineEmits<{ pick: [string], wheel: [string, WheelEvent], essences: [] }>()
</script>

<style module>
.railGap { display: block; flex: none; align-self: stretch; height: 1px; margin: 3px 6px; background: var(--w-frame, var(--w-border)); }
.keyMark { position: absolute; left: 1px; top: 0; font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); line-height: 1; color: var(--w-text-faint, #6a6256); pointer-events: none; }
.rail { display: flex; flex-direction: column; gap: var(--w-s1); position: sticky; top: 0; }
.railItem { display: flex; flex-direction: column; align-items: center; gap: 2px; }
/* The grade as a small framed numeral, I / II / III (Guy, 17 Dec, pick A). */
.gradeMark { position: absolute; right: 1px; bottom: 1px; min-width: 13px; padding: 1px 2px; text-align: center; font-family: var(--w-head); font-size: calc(11px * var(--w-text-scale, 1)); font-weight: 700; line-height: 1; color: var(--w-gold-hi, #ffe2a0); background: rgba(10, 8, 5, 0.88); border: 1px solid var(--w-frame, #6b5a3a); border-radius: 2px; pointer-events: none; }
.grades { display: flex; gap: 1px; }
.grade { min-width: 14px; padding: 0 2px; height: 16px; font-family: var(--w-head); font-size: var(--w-fs-xs); line-height: 1; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: 2px; color: var(--w-text-dim); }
.gradeEmpty { opacity: 0.35; text-decoration: line-through; }
.gradeOn { border-color: var(--w-accent); color: var(--w-text); background: var(--w-chip-on, rgba(255, 255, 255, 0.08)); }
.off { opacity: 0.35; }
</style>
