<template>
  <!-- Stretched to its box by the browser, so nothing is measured or redrawn when the window changes. -->
  <svg :class="$style.line" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true" data-testid="week-line">
    <path :class="$style.area" :d="`${path} L100,100 L0,100 Z`" />
    <path :class="$style.stroke" :d="path" />
  </svg>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { smoothPath } from './week-line'

const props = defineProps<{ points: number[], min: number, max: number }>()
const path = computed(() => smoothPath(props.points, props.min, props.max))
</script>

<style lang="postcss" module>
.line { display: block; width: 100%; height: 100%; overflow: visible; }
.area { fill: #7fb2e5; opacity: 0.12; }
.stroke { fill: none; stroke: #7fb2e5; stroke-width: 1.5; vector-effect: non-scaling-stroke; }
</style>
