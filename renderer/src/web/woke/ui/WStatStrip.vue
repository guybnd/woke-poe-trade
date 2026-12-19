<template>
  <!-- A row of labelled numbers (round-2 polish, 19 Dec): small caption over
       each value, one cell can be `big`. Replaces sentence summaries. -->
  <div :class="$style.strip" data-stat-strip>
    <div v-for="c in cells" :key="c.label" :class="[$style.cell, c.big && $style.big]" :title="c.title" :data-stat="c.label">
      <span :class="$style.label">{{ c.label }}</span>
      <span :class="[$style.value, c.tone && $style[c.tone]]"><slot :name="c.slot || c.label" :cell="c">{{ c.value }}</slot></span>
    </div>
  </div>
</template>

<script setup lang="ts">
export interface StatCell {
  label: string
  value?: string
  big?: boolean
  tone?: 'up' | 'down' | 'gold' | 'dim'
  title?: string
  // Slot name for a custom value (WPrice, an icon); defaults to the label.
  slot?: string
}
defineProps<{ cells: StatCell[] }>()
</script>

<style module>
.strip { display: flex; align-items: stretch; gap: 1px; background: var(--w-line-soft); border: 1px solid var(--w-line-soft); border-radius: var(--w-r-sm); overflow: hidden; }
.cell { flex: 1 1 0; min-width: 0; display: flex; flex-direction: column; gap: 1px; padding: 4px 8px; background: var(--w-panel-2); }
.big { flex-grow: 1.6; }
.label { font-size: var(--w-fs-xs); color: var(--w-faint); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.value { display: inline-flex; align-items: center; gap: 4px; font-family: var(--w-num); font-size: var(--w-fs-md); color: var(--w-fg); white-space: nowrap; font-variant-numeric: tabular-nums; }
.big .value { font-size: var(--w-fs-lg); }
.up { color: var(--w-up); }
.down { color: var(--w-down); }
.gold { color: var(--w-gold); }
.dim { color: var(--w-dim); }
</style>
