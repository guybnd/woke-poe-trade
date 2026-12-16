<template>
  <template v-for="(p, i) in pieces" :key="i">
    <span
      v-if="p.kw"
      :class="$style.kw"
      data-keyword
      :data-kw="p.kw"
      @mouseenter="enter($event, p.kw)"
    >{{ p.text }}</span>
    <template v-else>{{ p.text }}</template>
  </template>
</template>

<script setup lang="ts">
// A tooltip line with the game's keywords underlined (keywords.ts). While the
// tooltip is pinned (Alt), or drawn in a panel (live), hovering one opens its
// keyword tooltip.
import { computed } from 'vue'
import { keywords } from './keywords'
import { openKeyword } from './keyword-stack'
import { tipPinned } from './tooltip'

const props = defineProps<{
  text: string
  // The tooltip it's in: -1 the item's own, n the keyword tooltip at level n.
  level?: number
  // Opens on hover without Alt: drawn in a panel that takes the mouse (TipInline.vue).
  live?: boolean
}>()

const pieces = computed(() => keywords.value.split(props.text))

function enter (e: MouseEvent, id: string) {
  // Unpinned, the hover tooltip takes no mouse. A keyword tooltip's own words
  // (level 0 and up) are always live.
  if (!tipPinned.value && !props.live && (props.level ?? -1) < 0) return
  openKeyword((props.level ?? -1) + 1, id, e.currentTarget as HTMLElement)
}
</script>

<style module>
.kw {
  text-decoration: underline;
  text-decoration-thickness: 1px;
  text-underline-offset: 2px;
  text-decoration-color: color-mix(in srgb, currentColor 70%, transparent);
}
</style>
