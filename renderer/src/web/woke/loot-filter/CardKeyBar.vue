<template>
  <!-- The Alt+F card's step: what the filter picks, Hide, and the steps on
       their number keys (card-keys.ts). -->
  <div :class="$style.keys" role="toolbar" aria-label="Its step">
    <button type="button" class="w-focusable" :class="[$style.key, { [$style.on]: auto.on }]" :aria-pressed="auto.on" :title="auto.title" data-card-auto @click="auto.run()">
      <i class="fas fa-undo" :class="$style.back" aria-hidden="true" />
      <span>{{ auto.label }}</span>
    </button>
    <button v-for="k in [hide, ...keys]" :key="k.key" type="button" class="w-focusable" :class="[$style.key, { [$style.off]: k.disabled, [$style.on]: k.on }]"
      :disabled="k.disabled" :aria-pressed="k.on" :title="k.title" :aria-label="`${k.key} ${k.label}`" :data-card-key="k.key" @click="k.run()">
      <span :class="$style.cap" :style="focused ? '' : 'opacity: .55'">{{ k.key }}</span>
      <span><i v-if="k.css" :class="$style.dot" :style="{ background: k.css }" aria-hidden="true" />{{ k.label }}</span>
    </button>
  </div>
</template>

<script setup lang="ts">
import type { CardStep } from './item-card'

defineProps<{
  keys: CardStep[]
  hide: CardStep
  auto: { label: string, on: boolean, title: string, run: () => void }
  // The overlay has focus: the keys work (dimmed caps when not).
  focused: boolean
}>()
</script>

<style module>
.keys { display: flex; gap: 4px; }
.key {
  flex: 1 1 0;
  min-width: 0;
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
.key:hover:not(:disabled) { border-color: var(--w-accent); }
.on { border-color: var(--w-accent); background: var(--w-accent-soft); }
.off { opacity: 0.4; cursor: default; }
.dot { display: inline-block; width: 7px; height: 7px; margin-right: 4px; border-radius: 50%; }
.cap {
  font-family: var(--w-mono);
  font-weight: 600;
  font-size: var(--w-fs-xs);
  padding: 0 5px;
  border: 1px solid var(--w-line-strong);
  border-bottom-width: 2px;
  border-radius: var(--w-r-sm);
}
.back { line-height: 1.6; color: var(--w-dim); }
</style>
