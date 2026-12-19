<template>
  <!-- One footer cue (polish pick A): an icon and a short count, its
       explanation in the hover. Clickable cues show or hide those rows. -->
  <button v-if="clickable" type="button" :class="[$style.cue, $style.click, { [$style.on]: on }]" :aria-pressed="on" :title="tip" data-foot-cue @click="emit('click')">
    <i :class="[icon, $style.icon]" />{{ text }}
  </button>
  <span v-else :class="$style.cue" :title="tip" data-foot-cue><i :class="[icon, $style.icon]" />{{ text }}</span>
</template>

<script setup lang="ts">
defineProps<{ icon: string, text: string, tip?: string, clickable?: boolean, on?: boolean }>()
const emit = defineEmits<{ (e: 'click'): void }>()
</script>

<style module>
.cue { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; color: var(--w-dim); font-size: var(--w-fs-xs); }
.icon { font-size: calc(10px * var(--w-text-scale, 1)); color: var(--w-faint); }
.click { cursor: pointer; text-decoration: underline dotted color-mix(in srgb, var(--w-dim) 60%, transparent); text-underline-offset: 3px; }
.click:hover, .click:focus-visible { color: var(--w-fg); }
.on { color: var(--w-gold); }
.on .icon { color: var(--w-gold); }
</style>
