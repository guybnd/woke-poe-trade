<template>
  <!-- A gem's level as a bar the mouse wheel moves (item-tip.ts for the
       hover tooltip, TipInline.vue for Ctrl+Space's): the numbers below are
       this level's. -->
  <div :class="$style.bar" data-tip="gem-level">
    <span :class="$style.label">Level </span><span :class="$style.value">{{ level.at }}</span>
    <span :class="$style.track"><span :class="$style.fill" :style="{ width: `${share}%` }" /></span>
    <span :class="$style.hint"><i class="fas fa-mouse" /> {{ level.min }}–{{ level.max }}</span>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ level: { at: number, min: number, max: number } }>()
const share = computed(() => {
  const { at, min, max } = props.level
  return max > min ? Math.round((Math.min(max, Math.max(min, at)) - min) / (max - min) * 100) : 100
})
</script>

<style module>
.bar {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 5px 14px 0;
  white-space: nowrap;
}
.label { color: var(--w-faint); }
.value { color: #fff; min-width: 2ch; text-align: left; }
.track {
  position: relative;
  width: 110px;
  height: 4px;
  background: rgba(var(--tip-rgb, 200, 200, 200), 0.18);
  border-radius: 2px;
  overflow: hidden;
}
.fill {
  position: absolute;
  inset: 0 auto 0 0;
  background: var(--tip, var(--w-gold));
}
.hint { color: var(--w-dim); font-family: var(--w-body); font-size: var(--w-fs-sm); }
</style>
