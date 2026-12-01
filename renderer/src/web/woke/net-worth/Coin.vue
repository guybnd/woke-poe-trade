<template>
  <img :src="coinSrc(ex ? 'ex' : chaos ? 'chaos' : 'div')" :alt="ex ? 'ex' : chaos ? 'c' : 'd'" :title="title" :class="$style.coin">
</template>

<script setup lang="ts">
import { coinSrc } from '@/web/woke/ui/coins'
// The unit after a number in the Net worth window: the game's divine, chaos
// or (PoE 2's small unit) exalt icon, sized to the text around it (as the
// price check shows prices).
defineProps<{ chaos?: boolean, ex?: boolean, title?: string }>()
</script>

<style module>
.coin { display: inline-block; width: 1.15em; height: 1.15em; object-fit: contain; vertical-align: -0.2em; margin-left: 0.15em; }
</style>
