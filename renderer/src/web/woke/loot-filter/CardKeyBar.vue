<template>
  <!-- An Alt+F card's quick fixes 1-5 (card-keys.ts), PoE 1's and PoE 2's. -->
  <div :class="$style.keys" role="toolbar" aria-label="Quick fixes">
    <button v-for="q in keys" :key="q.key" type="button" class="w-focusable" :class="[$style.key, { [$style.keyOff]: q.disabled }]"
      :disabled="q.disabled" :title="q.title" :aria-label="`${q.key} ${q.label}`" :data-card-key="q.key" @click="q.run()">
      <span :class="$style.cap" :style="focused ? '' : 'opacity: .55'">{{ q.key }}</span>
      <span v-if="!q.disabled || !q.arrow">{{ q.label }}</span>
      <i v-else :class="q.arrow" aria-hidden="true" />
    </button>
  </div>
</template>

<script setup lang="ts">
import type { CardKey } from './card-keys'

defineProps<{
  keys: CardKey[]
  // The overlay has focus: the keys work (dimmed caps when not).
  focused: boolean
}>()
</script>

<style module>
.keys {
  display: flex;
  gap: 4px;
}
/* A key that can't act now shrinks to its cap and an arrow (Guy's D, 2026-12-16). */
.keys > .key { flex: 1 1 0; min-width: 0; }
.keys > .keyOff { flex: 0 0 3rem; }
.key {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding: 4px 2px;
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  background: var(--w-panel-2);
  color: var(--w-fg);
  font-size: var(--w-fs-xs);
  cursor: pointer;
}
.key:hover:not(:disabled) {
  border-color: var(--w-accent);
}
.keyOff {
  opacity: 0.4;
  cursor: default;
}
.cap {
  font-family: var(--w-mono);
  font-weight: 600;
  font-size: var(--w-fs-xs);
  padding: 0 5px;
  border: 1px solid var(--w-line-strong);
  border-bottom-width: 2px;
  border-radius: var(--w-r-sm);
}
</style>
