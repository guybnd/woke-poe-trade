<template>
  <!-- A Thread type's art in its mechanic's colour edge (thread-art.ts). -->
  <span :class="[$style.art, small ? $style.small : undefined]" :style="{ '--edge': art.edge }">
    <WIcon :mechanic="art.mechanic" :item="art.item" :fallback="art.fa" :title="`${type} Thread`" />
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon } from '../ui'
import { threadArt } from './thread-art'

const props = defineProps<{ type: string, small?: boolean }>()
const art = computed(() => threadArt(props.type))
</script>

<style module>
.art {
  flex: none;
  display: inline-grid;
  place-items: center;
  width: 26px;
  height: 26px;
  border: 1px solid var(--edge);
  border-radius: var(--w-r-sm);
  background: var(--w-panel-solid-base);
  box-shadow: 0 0 6px -1px var(--edge);
}
.small {
  width: auto;
  height: auto;
  border: 0;
  background: none;
  box-shadow: none;
}
/* The list row's art, a size under the icon default (WIcon sets its own inline size). */
.small > * { width: 16px !important; height: 16px !important; }
</style>
