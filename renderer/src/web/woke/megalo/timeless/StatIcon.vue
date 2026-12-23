<template>
  <img v-if="src && broken !== src" :src="src" alt="" class="w-game-icon" :class="$style.icon" :style="colour ? { '--c': colour } : undefined" data-qa="timeless-icon" @error="broken = src">
  <i v-else-if="colour" :class="$style.dot" :style="{ '--c': colour }" aria-hidden="true" />
</template>

<script setup lang="ts">
import { ref } from 'vue'

// A stat's picture, ringed in the colour its passives are circled in. Without
// a picture (newer data can name one this version doesn't have) the colour
// alone, as a dot.
defineProps<{ src: string | undefined, colour?: string }>()
const broken = ref<string>()
</script>

<style module>
.icon { display: inline-block; flex: none; width: 1.35em; height: 1.35em; border-radius: 50%; box-shadow: 0 0 0 1.5px var(--c, #8a6d3e); vertical-align: -0.3em; }
.dot { display: inline-block; flex: none; width: 0.65em; height: 0.65em; border-radius: 50%; background: var(--c); }
</style>
