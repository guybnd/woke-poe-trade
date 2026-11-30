<template>
  <!-- PoE 2's currency tier on an item's art (currency-tier.ts): II or III, bottom right.
       Goes inside a box with position: relative around the art. -->
  <span v-if="tier" :class="$style.mark" data-testid="poe2-tier-mark">{{ TIER_MARK[tier] }}</span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { currencyTier, TIER_MARK } from './currency-tier'

const props = defineProps<{ name: string | null | undefined }>()
const tier = computed(() => props.name ? currencyTier(props.name) : null)
</script>

<style module>
/* As the game draws it on the item in your stash (Guy's screenshot,
   2026-11-30): light grey numerals with a black edge, like a stack's count. */
.mark {
  position: absolute; right: -0.1em; bottom: -0.15em;
  font: 700 max(calc(11px * var(--w-text-scale, 1)), 0.6em)/1 Arial, sans-serif; letter-spacing: 0.02em;
  color: #dedede; text-shadow: 0 0 1px #000, 1px 1px 1px #000, -1px -1px 1px #000, 1px -1px 1px #000, -1px 1px 1px #000;
  pointer-events: none;
}
</style>
