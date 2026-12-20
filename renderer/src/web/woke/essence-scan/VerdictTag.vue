<template>
  <!-- A monolith's verdict: game icon + coloured word (Guy's pick ess-tags A,
       2026-12-20). A Vaal Orb for Corrupt, the essence art for Open, a tick
       for Done; the price beside it stays the strongest number. -->
  <span :class="[$style.tag, $style[verdict]]" :title="VERDICT_TIP[verdict]" :data-ess-verdict="verdict">
    <WIcon v-if="verdict === 'corrupt'" currency="Vaal Orb" title="" />
    <WIcon v-else-if="verdict === 'open'" mechanic="essence" title="" />
    <i v-else class="fas fa-check" :class="$style.tick" aria-hidden="true" />
    <span>{{ VERDICT_LABEL[verdict] }}</span>
  </span>
</template>

<script setup lang="ts">
import WIcon from '../ui/WIcon.vue'
import type { EssenceVerdict } from './essences'

defineProps<{ verdict: EssenceVerdict }>()

// The word's caps come from the --w-caps-* tokens.
const VERDICT_LABEL: Record<EssenceVerdict, string> = { corrupt: 'Corrupt', open: 'Open', done: 'Done' }
const VERDICT_TIP: Record<EssenceVerdict, string> = {
  corrupt: 'Worth corrupting: it holds an essence you flag',
  open: 'Open it as it is: nothing flagged to corrupt',
  done: 'Already corrupted'
}
</script>

<style module>
.tag {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  min-width: 68px;
  font-family: var(--w-caps-face);
  text-transform: var(--w-caps-case);
  font-size: var(--w-fs-caps);
  font-weight: 600;
  white-space: nowrap;
}
.corrupt { color: var(--ess-flag, var(--w-corrupt)); }
.open { color: var(--w-up); }
.done { color: var(--w-faint); }
.tick { display: inline-grid; place-items: center; width: var(--w-icon-sm); height: var(--w-icon-sm); font-size: calc(var(--w-icon-sm) * 0.7); }
</style>
