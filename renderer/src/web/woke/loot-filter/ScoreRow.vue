<template>
  <!-- One mark on the Gear page (Guy's S5, 2026-11-30): its icon, its name, a
       bar from zero (green adds, red takes away), its points to click and
       type, and a pin on hover for marks that can always show. -->
  <div :class="[$style.row, { [$style.moved]: moved, [$style.isOff]: off }]" :title="title" :data-weight-row="k" :data-weight-off="off ? '' : undefined">
    <button type="button" :class="$style.toggle" role="switch" :aria-checked="!off" :aria-label="`${label}: ${off ? 'off' : 'on'}`"
      :title="off ? `${label}: off. It counts as nothing${mark ? ' and has no rules' : ''}. Click to turn it on.` : `${label}: click to turn it off`" @click="emit('toggle')">
      <!-- On hover the icon turns into a tick box (Guy 2026-12-01), so turning a row off is plain to see. -->
      <span :class="$style.face">
        <WIcon v-if="art && !off" :item="art.startsWith('/') ? undefined : art" :src="art.startsWith('/') ? art : undefined" :fallback="icon" size="sm" :title="label" />
        <i v-else :class="off ? 'fas fa-eye-slash' : icon" :style="{ color: off ? undefined : color }" aria-hidden="true" />
      </span>
      <i :class="[$style.box, off ? 'far fa-square' : 'fas fa-square-check']" aria-hidden="true" />
    </button>
    <span :class="$style.name"><slot>{{ label }}</slot></span>
    <span v-if="hand && !off" :class="$style.hand" data-hand-step>By hand: {{ hand }}<button type="button" :aria-label="`Clear the step set by hand for ${label}`" title="Set by hand. Click to go back to its points" @click="emit('clearHand')"><i class="fas fa-times" /></button></span>
    <template v-else>
      <span :class="$style.bar" aria-hidden="true"><i v-if="!off" :class="pts < 0 ? $style.down : $style.up" :style="{ width: `${Math.min(50, Math.abs(pts) / 60 * 50)}%` }" /></span>
      <span v-if="off" :class="[$style.pts, $style.zero]">off</span>
      <span v-else :class="[$style.pts, pts < 0 ? $style.neg : Math.round(pts) === 0 ? $style.zero : '']"><ClickNum :value="Math.round(pts)" signed :clearable="clearable" :step="1" :label="`Points for ${label}`" @set="n => emit('set', n)" @clear="emit('clear')" /></span>
    </template>
    <button v-if="pinnable && !off" type="button" :class="[$style.pin, { [$style.pinned]: pinned }]" :aria-pressed="pinned" :aria-label="`Always show ${label.toLowerCase()}`"
      :title="pinned ? `Always shown (at least Small): ${label}. Click to let the score decide.` : `Always show ${label.toLowerCase()}, whatever its score`" @click="emit('pin')"><i class="fas fa-thumbtack" /></button>
    <span v-else />
  </div>
</template>

<script setup lang="ts">
import ClickNum from './ClickNum.vue'
import { WIcon } from '../ui'

defineProps<{
  k: string
  label: string
  pts: number
  icon: string
  // Game art for the row: an item or currency name, or a bundled image path (/images/...); the icon stands in when there is none.
  art?: string
  color: string
  moved?: boolean
  pinnable?: boolean
  pinned?: boolean
  title?: string
  off?: boolean
  // A mark: off drops its rules (else it counts as nothing).
  mark?: boolean
  // An ordered row: an emptied box takes the step before.
  clearable?: boolean
  // The step it was given by hand, which decides instead of its points.
  hand?: string
}>()
const emit = defineEmits<{ set: [p: number], pin: [], toggle: [], clear: [], clearHand: [] }>()
</script>

<style module>
.row { display: grid; grid-template-columns: 14px minmax(0, 1fr) 52px 34px 12px; gap: 6px; align-items: center; padding: 1px 8px; font-size: var(--w-fs-xs); line-height: 1.55; }
.row:hover { background: var(--w-panel); }
/* Icon and tick box share one cell and swap by visibility: a display (or
   opacity 0/1) swap made the page re-pack its card columns on every hover,
   ~16 ms each way (Gear page lag, 2026-12-01). The filter is always on for
   the same reason: adding one on hover did it too. */
.toggle { display: grid; place-items: center; padding: 0; border: 0; background: none; cursor: pointer; font-size: calc(11px * var(--w-text-scale, 1)); text-align: center; color: var(--w-faint); filter: brightness(1); }
.toggle:hover, .toggle:focus-visible { filter: brightness(1.4); outline: none; }
.face, .box { grid-area: 1 / 1; }
.box { visibility: hidden; color: var(--w-accent, #c8a565); }
.row:hover .box, .toggle:focus-visible .box { visibility: visible; }
.row:hover .face, .toggle:focus-visible .face { visibility: hidden; }
.face { display: inline-flex; justify-content: center; }
.isOff { opacity: 0.5; }
.isOff .name { text-decoration: line-through; }
.name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--w-fg); }
.bar { position: relative; height: 5px; background: rgba(0, 0, 0, 0.35); border-radius: 1px; }
.bar::before { content: ''; position: absolute; left: 50%; top: -2px; bottom: -2px; width: 1px; background: var(--w-line); }
.bar > i { position: absolute; top: 0; bottom: 0; }
.up { left: 50%; background: linear-gradient(90deg, #4a7a3a, #8ac070); }
.down { right: 50%; background: linear-gradient(270deg, #7a3a2a, #d07060); }
.pts { text-align: right; color: var(--w-gold-hi, #e6c98a); }
.hand { grid-column: 3 / 5; justify-self: end; white-space: nowrap; color: var(--w-gold-hi, #e6c98a); }
.hand button { margin-left: 4px; padding: 0; border: 0; background: none; color: var(--w-faint); cursor: pointer; }
.hand button:hover, .hand button:focus-visible { color: var(--w-fg); }
.neg { color: #e09080; }
.zero { color: var(--w-faint); }
.moved .pts { text-shadow: 0 0 6px rgba(230, 201, 138, 0.5); }
.pin { padding: 0; border: 0; background: none; color: transparent; cursor: pointer; font-size: calc(11px * var(--w-text-scale, 1)); }
.row:hover .pin, .pin:focus-visible { color: var(--w-faint); }
.pin:hover { color: var(--w-fg) !important; }
.pin.pinned { color: var(--w-accent, #c8a565); }
</style>
