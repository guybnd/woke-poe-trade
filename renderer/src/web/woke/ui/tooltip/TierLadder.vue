<template>
  <div :class="[$style.ladder, { [$style.weighted]: weighted }]" class="w-num" data-mod-ladder>
    <template v-for="s in steps" :key="s.tier">
      <span :class="tone(s)">{{ s.label ?? `T${s.tier}` }}</span>
      <span :class="tone(s)">{{ s.text ?? (s.min === s.max ? s.min : `${s.min}–${s.max}`) }}</span>
      <span :class="tone(s)">{{ s.level != null ? `ilvl ${s.level}` : '' }}</span>
      <span v-if="weighted" :class="tone(s)">{{ s.weight ? `weight ${s.weight}` : '' }}</span>
    </template>
  </div>
</template>

<script setup lang="ts">
// A mod's tiers, best first: tier, values, the item level it needs and, where
// known, its spawn weight. The price check's mod tooltip (GameTooltip.vue) and
// Ctrl+Space's base cards (an affix row opened) both draw it.
import { computed, useCssModule } from 'vue'
import type { LadderRow } from './tooltip'

const props = defineProps<{ steps: LadderRow[], mine?: number, itemLevel?: number }>()
const weighted = computed(() => props.steps.some(s => s.weight))
// The row's own tier lit; tiers above the item's level faint.
const $style = useCssModule()
function tone (s: LadderRow) {
  if (props.mine && s.tier === props.mine) return $style.mine
  return props.itemLevel != null && s.level != null && s.level > props.itemLevel ? $style.faint : $style.other
}
</script>

<style module>
.ladder { display: grid; grid-template-columns: auto 1fr auto; gap: 1px 12px; text-align: left; font-family: var(--w-body); font-size: var(--w-fs-sm); }
.weighted { grid-template-columns: auto 1fr auto auto; }
.other { color: var(--w-faint); }
.mine { color: #fff; }
.faint { color: var(--w-faint); opacity: .6; }
</style>
