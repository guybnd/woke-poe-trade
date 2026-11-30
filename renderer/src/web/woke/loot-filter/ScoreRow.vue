<template>
  <!-- One mark on the Gear page (Guy's S5, 2026-11-30): its icon, its name, a
       bar from zero (green adds, red takes away), its points to click and
       type, and a pin on hover for marks that can always show. -->
  <div :class="[$style.row, { [$style.moved]: moved }]" :title="title" :data-weight-row="k">
    <i :class="[icon, $style.icon]" :style="{ color }" aria-hidden="true" />
    <span :class="$style.name"><slot>{{ label }}</slot></span>
    <span :class="$style.bar" aria-hidden="true"><i :class="pts < 0 ? $style.down : $style.up" :style="{ width: `${Math.min(50, Math.abs(pts) / 60 * 50)}%` }" /></span>
    <span :class="[$style.pts, pts < 0 ? $style.neg : Math.round(pts) === 0 ? $style.zero : '']"><ClickNum :value="Math.round(pts)" signed :step="1" :label="`Points for ${label}`" @set="n => emit('set', n)" /></span>
    <button v-if="pinnable" type="button" :class="[$style.pin, { [$style.pinned]: pinned }]" :aria-pressed="pinned" :aria-label="`Always show ${label.toLowerCase()}`"
      :title="pinned ? `Always shown (at least Small): ${label}. Click to let the score decide.` : `Always show ${label.toLowerCase()}, whatever its score`" @click="emit('pin')"><i class="fas fa-thumbtack" /></button>
    <span v-else />
  </div>
</template>

<script setup lang="ts">
import ClickNum from './ClickNum.vue'

defineProps<{
  k: string
  label: string
  pts: number
  icon: string
  color: string
  moved?: boolean
  pinnable?: boolean
  pinned?: boolean
  title?: string
}>()
const emit = defineEmits<{ set: [p: number], pin: [] }>()
</script>

<style module>
.row { display: grid; grid-template-columns: 14px minmax(0, 1fr) 52px 34px 12px; gap: 6px; align-items: center; padding: 1px 8px; font-size: var(--w-fs-xs); line-height: 1.55; }
.row:hover { background: var(--w-panel); }
.icon { font-size: calc(11px * var(--w-text-scale, 1)); text-align: center; }
.name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--w-fg); }
.bar { position: relative; height: 5px; background: rgba(0, 0, 0, 0.35); border-radius: 1px; }
.bar::before { content: ''; position: absolute; left: 50%; top: -2px; bottom: -2px; width: 1px; background: var(--w-line); }
.bar > i { position: absolute; top: 0; bottom: 0; }
.up { left: 50%; background: linear-gradient(90deg, #4a7a3a, #8ac070); }
.down { right: 50%; background: linear-gradient(270deg, #7a3a2a, #d07060); }
.pts { text-align: right; color: var(--w-gold-hi, #e6c98a); }
.neg { color: #e09080; }
.zero { color: var(--w-faint); }
.moved .pts { text-shadow: 0 0 6px rgba(230, 201, 138, 0.5); }
.pin { padding: 0; border: 0; background: none; color: transparent; cursor: pointer; font-size: calc(11px * var(--w-text-scale, 1)); }
.row:hover .pin, .pin:focus-visible { color: var(--w-faint); }
.pin:hover { color: var(--w-fg) !important; }
.pin.pinned { color: var(--w-accent, #c8a565); }
</style>
