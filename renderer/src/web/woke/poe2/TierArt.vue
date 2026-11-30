<template>
  <!-- An item's art with its PoE 2 currency tier marked (currency-tier.ts). -->
  <span :class="$style.wrap"><img :src="src" :alt="alt" :class="imgClass"><span v-if="tier" :class="$style.mark" data-testid="poe2-tier-mark">{{ TIER_MARK[tier] }}</span></span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { currencyTier, TIER_MARK } from './currency-tier'

const props = defineProps<{ src: string, name: string, alt?: string, imgClass?: string }>()
const tier = computed(() => currencyTier(props.name))
</script>

<style module>
.wrap { position: relative; display: inline-flex; flex: none; }
/* Bottom right, as the game draws it on the item in your stash (Guy's screenshot,
   2026-11-30): light grey numerals with a black edge, like a stack's count. */
.mark {
  position: absolute; right: -0.1em; bottom: -0.15em;
  font: 700 max(calc(11px * var(--w-text-scale, 1)), 0.6em)/1 Arial, sans-serif; letter-spacing: 0.02em;
  color: #dedede; text-shadow: 0 0 1px #000, 1px 1px 1px #000, -1px -1px 1px #000, 1px -1px 1px #000, -1px 1px 1px #000;
  pointer-events: none;
}
</style>
