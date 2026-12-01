<template>
  <!-- A rank's mark on Base ranks: exotic stars, numbered hexagons, a dashed
       hexagon for no rank, a cross for Never, a figure for the build. -->
  <svg class="w-rank-glyph" viewBox="0 0 16 16" aria-hidden="true">
    <polygon v-if="glyph === 'star'" points="8,1 10,6 15,6.2 11,9.6 12.4,15 8,11.8 3.6,15 5,9.6 1,6.2 6,6" :fill="colour" />
    <polygon v-else-if="glyph === 'star2'" points="8,1.8 9.8,6.4 14.4,6.6 10.8,9.7 12,14.3 8,11.4 4,14.3 5.2,9.7 1.6,6.6 6.2,6.4" fill="none" :stroke="colour" stroke-width="1.4" />
    <template v-else-if="glyph.startsWith('hex')">
      <polygon points="8,1 14.5,4.7 14.5,11.3 8,15 1.5,11.3 1.5,4.7" :fill="colour" />
      <text x="8" y="11.3" text-anchor="middle" font-size="9.5" font-weight="700" fill="#1a1208">{{ glyph.slice(3) }}</text>
    </template>
    <polygon v-else-if="glyph === 'dash'" points="8,1.5 14,5 14,11 8,14.5 2,11 2,5" fill="none" :stroke="colour" stroke-width="1.2" stroke-dasharray="2 1.6" />
    <path v-else-if="glyph === 'cross'" d="M3.5 3.5l9 9M12.5 3.5l-9 9" :stroke="colour" stroke-width="2" stroke-linecap="round" />
    <template v-else>
      <circle cx="8" cy="4" r="2.4" :fill="colour" />
      <path d="M3.5 15l1.2-6.5h6.6L12.5 15M8 8.5V15" :stroke="colour" stroke-width="1.6" fill="none" stroke-linecap="round" />
    </template>
  </svg>
</template>

<script setup lang="ts">
defineProps<{ glyph: string, colour: string }>()
</script>

<style>
.w-rank-glyph { width: 14px; height: 14px; flex: none; }
</style>
