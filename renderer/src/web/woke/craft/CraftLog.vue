<template>
  <!-- Every press so far, folded (Guy, 17 Dec, pick B): a click goes back to it.
       Its heading is the last press (Guy, 19 Dec, pick A): one box, not a
       "Last" line over a log of the same presses. -->
  <div :class="$style.log" data-craft-log>
    <div :class="$style.logHead" data-craft-fold data-craft-log-fold @click="flip('log')">
      <WFoldCaret :open="!isShut('log')" />
      <span v-if="pos > 0" :class="$style.lastPress" data-craft-last>
        <WIcon v-if="steps[pos].used" :item="steps[pos].used!" size="sm" fallback="fas fa-circle" title="" /><i v-else class="fas fa-pen" />
        <span class="w-trunc"><CraftText :text="steps[pos].note" /></span>
        <i v-if="steps[pos].odds" :class="css.help" :title="steps[pos].odds" @click.stop>?</i>
      </span>
      <b v-else>Craft log</b>
      <span class="grow" />
      <span class="w-dim" :class="[css.small, $style.spent]" data-craft-spent>{{ steps.length - 1 }} step{{ steps.length === 2 ? '' : 's' }}<template v-if="spent.count"> · <WPrice :chaos="spent.chaos" /></template></span>
    </div>
    <template v-if="!isShut('log')">
      <button
        v-for="(s, i) in steps" :key="i"
        :class="[$style.logRow, { [$style.logOn]: i === pos, [css.stepAfter]: i > pos }]"
        data-craft-log-row
        @click="emit('go', i)">
        <WIcon v-if="s.used" :item="s.used" size="sm" fallback="fas fa-circle" title="" /><i v-else :class="i ? 'fas fa-pen' : 'fas fa-flag'" />
        <span class="grow min-w-0"><CraftText :text="i ? s.note : 'Your item'" /></span>
        <WPrice v-if="s.used" :chaos="s.uses ? recipeCost(s.uses, price) : price(s.used)" :unit="!s.uses && s.used === 'Divine Orb' ? 'chaos' : 'auto'" />
      </button>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { recipeCost } from '../search/lookups/anoint-list'
import { WIcon, WPrice } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import CraftText from './CraftText.vue'
import { flip, isShut } from './folds'
import type { Step } from './sim'
import css from './craft-lists.module.css'

const props = defineProps<{ steps: Step[], pos: number, price: (name: string) => number | null }>()
const emit = defineEmits<{ go: [number] }>()

const spent = computed(() => {
  // An anoint's three oils count one by one.
  const used = props.steps.slice(1, props.pos + 1).flatMap(s => s.uses ?? (s.used ? [s.used] : []))
  return { count: used.length, chaos: used.reduce<number | null>((n, u) => { const p = props.price(u); return p == null ? n : (n ?? 0) + p }, null) }
})
</script>

<style module>
.log { border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.25); display: flex; flex-direction: column; }
.logHead { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) var(--w-s2); cursor: pointer; font-family: var(--w-head); font-size: var(--w-fs-md); color: var(--w-gold, #d9b25a); }
/* One line however long the last press is, so the essences under it stay put. */
.logHead { min-height: 28px; }
.spent { flex: none; white-space: nowrap; }
.logRow { display: flex; align-items: center; gap: var(--w-s2); padding: 2px var(--w-s2); font-size: var(--w-fs-sm); text-align: left; border-top: 1px solid rgba(255, 255, 255, 0.04); }
.logRow:hover { background: rgba(255, 255, 255, 0.04); }
.logOn { background: rgba(226, 187, 94, 0.1); }
.lastPress { display: flex; align-items: center; gap: var(--w-s1); min-width: 0; font-size: var(--w-fs-md); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
