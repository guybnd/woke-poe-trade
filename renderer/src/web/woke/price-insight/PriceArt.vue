<template>
  <!-- An item's art on the instant card. In PoE 2 it also marks the currency
       tier (poe2/TierArt.vue, its own chunk: PoE 1 never loads it). -->
  <TierArt v-if="poe2" :src="src" :name="name" :alt="alt" :img-class="imgClass" />
  <span v-else :class="$style.wrap"><img :src="src" :alt="alt" :class="imgClass"></span>
</template>

<script setup lang="ts">
import { defineAsyncComponent } from 'vue'
import { isPoe2Data } from '@/assets/data'

defineProps<{ src: string, name: string, alt?: string, imgClass?: string }>()
const TierArt = defineAsyncComponent(() => import('../poe2/TierArt.vue'))
const poe2 = isPoe2Data()
</script>

<style module>
/* As TierArt's own box, so both games lay out the same. */
.wrap { position: relative; display: inline-flex; flex: none; }
</style>
