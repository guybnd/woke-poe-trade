<template>
  <!-- An item's art with its PoE 2 currency tier marked (currency-tier.ts). -->
  <span :class="$style.wrap"><img :src="src" :alt="alt" :class="imgClass"><span v-if="tier" :class="$style.mark" :title="`Tier ${tier}`" data-testid="poe2-tier-mark">{{ TIER_MARK[tier] }}</span></span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { currencyTier, TIER_MARK } from './currency-tier'

const props = defineProps<{ src: string, name: string, alt?: string, imgClass?: string }>()
const tier = computed(() => currencyTier(props.name))
</script>

<style module>
.wrap { position: relative; display: inline-flex; flex: none; }
/* Bottom right, where the game draws a stack's count: gold numerals with a dark edge. */
.mark {
  position: absolute; right: -0.15em; bottom: -0.2em;
  font: 700 max(11px, 0.62em)/1 var(--w-head); letter-spacing: -0.02em;
  color: #e3b95a; text-shadow: 0 0 2px #000, 0 0 2px #000, 0 0 1px #000;
  pointer-events: none;
}
</style>
