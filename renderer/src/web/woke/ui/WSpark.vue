<template>
  <svg v-if="pts" :width="width" :height="height" :viewBox="`0 0 ${width} ${height}`" :class="$style.spark" aria-hidden="true">
    <polygon :points="`${pad},${height} ${pts} ${width - pad},${height}`" :fill="color" opacity="0.12" />
    <polyline :points="pts" fill="none" :stroke="color" stroke-width="1.3" stroke-linejoin="round" />
    <circle :cx="last[0]" :cy="last[1]" r="1.8" :fill="color" />
    <g v-for="m in markXs" :key="m.at" data-patch-mark :data-patch="m.label">
      <line :x1="m.x" :x2="m.x" y1="0" :y2="height" :class="m.seen ? $style.markSeen : $style.mark" />
      <line :x1="m.x" :x2="m.x" y1="0" :y2="height" :class="$style.hit" data-tip-now><title>{{ m.title }}</title></line>
    </g>
  </svg>
  <span v-else :style="{ width: width + 'px' }" />
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { sparkCoords, sparkMarks } from './spark-geo'

const props = withDefaults(defineProps<{
  values: number[]
  width?: number
  height?: number
  // When each value was (ms, one per value): points and `marks` go by time.
  times?: number[] | null
  // Thin lines at these times (game patches); hover shows `title`. Drawn
  // only with `times`.
  marks?: ReadonlyArray<{ at: number, label: string, title: string, seen?: boolean }>
}>(), { width: 62, height: 18, times: null, marks: () => [] })

const pad = 2
const coords = computed(() => sparkCoords(props.values, props.times, props.width, props.height, pad))
const pts = computed(() => coords.value.map(p => p.map(n => n.toFixed(1)).join(',')).join(' '))
const last = computed(() => coords.value[coords.value.length - 1] ?? [0, 0])
const markXs = computed(() => sparkMarks(props.values, props.times, props.marks, props.width, pad)
  .map(m => ({ ...m, x: m.x.toFixed(1) })))
const color = computed(() => {
  const v = props.values
  return v.length < 2 || v[v.length - 1] >= v[0] ? 'var(--w-up)' : 'var(--w-down)'
})
</script>

<style module>
.spark { display: block; flex: none; }
/* Patch marks: the price chart's light blue dashed line (pick A), no label at this size. */
.mark, .markSeen { stroke: #7fb5d6; stroke-width: 1; stroke-dasharray: 3 3; opacity: 0.75; pointer-events: none; }
.markSeen { opacity: 0.5; }
.hit { stroke: transparent; stroke-width: 5; }
</style>
