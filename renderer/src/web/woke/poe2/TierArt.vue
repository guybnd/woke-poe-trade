<template>
  <!-- An item's art with its PoE 2 currency tier marked (currency-tier.ts). -->
  <span :class="$style.wrap"><img :src="src" :alt="alt" :class="imgClass"><TierMark :name="name" /></span>
</template>

<script setup lang="ts">
import TierMark from './TierMark.vue'

defineProps<{ src: string, name: string, alt?: string, imgClass?: string }>()
</script>

<style module>
.wrap { position: relative; display: inline-flex; flex: none; }
</style>
