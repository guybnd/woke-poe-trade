<template>
  <!-- Where Expedition Solver reads the Combinations panel: a box over the
       game you move and size onto the panel (RuneTracker's setup step). -->
  <div :class="$style.layer" data-testid="runeshape-area-setup" @mousedown.self.prevent>
    <div :class="$style.box" :style="boxStyle" data-testid="runeshape-area-box" @mousedown.prevent="start($event, 'move')">
      <span v-for="h in HANDLES" :key="h" :class="[$style.handle, $style[h]]" :data-handle="h" @mousedown.stop.prevent="start($event, h)" />
    </div>
    <div :class="$style.bar" :style="barStyle">
      <span :class="$style.tip">Drag over the Combinations panel</span>
      <WButton size="sm" variant="primary" data-testid="runeshape-area-save" @click="emit('save', round(box))">Save</WButton>
      <WButton size="sm" title="The built-in place for your resolution" @click="emit('auto')">Automatic</WButton>
      <WButton size="sm" @click="emit('cancel')">Cancel</WButton>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted, reactive } from 'vue'
import { WButton } from '../ui'

interface Frac { x: number, y: number, width: number, height: number }
type Handle = 'n' | 's' | 'e' | 'w' | 'ne' | 'nw' | 'se' | 'sw'
const HANDLES: Handle[] = ['n', 's', 'e', 'w', 'ne', 'nw', 'se', 'sw']
// Smallest box: a few rows of runes.
const MIN = 0.04

const props = defineProps<{ initial: Frac }>()
const emit = defineEmits<{ save: [Frac], auto: [], cancel: [] }>()

const box = reactive<Frac>({ ...props.initial })
const pct = (v: number) => `${(v * 100).toFixed(3)}%`
const boxStyle = computed(() => ({ left: pct(box.x), top: pct(box.y), width: pct(box.width), height: pct(box.height) }))
// Under the box, or above it when the box reaches the bottom.
const barStyle = computed(() => box.y + box.height > 0.85
  ? { left: pct(box.x), bottom: pct(1 - box.y + 0.01) }
  : { left: pct(box.x), top: pct(box.y + box.height + 0.01) })

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))
const round = (f: Frac): Frac => ({ x: +f.x.toFixed(4), y: +f.y.toFixed(4), width: +f.width.toFixed(4), height: +f.height.toFixed(4) })

let drag: { mode: Handle | 'move', x: number, y: number, from: Frac } | null = null

function start (e: MouseEvent, mode: Handle | 'move') {
  drag = { mode, x: e.clientX, y: e.clientY, from: { ...box } }
  window.addEventListener('mousemove', move)
  window.addEventListener('mouseup', end)
}

function move (e: MouseEvent) {
  if (!drag) return
  const dx = (e.clientX - drag.x) / window.innerWidth
  const dy = (e.clientY - drag.y) / window.innerHeight
  const f = drag.from
  if (drag.mode === 'move') {
    box.x = clamp(f.x + dx, 0, 1 - f.width)
    box.y = clamp(f.y + dy, 0, 1 - f.height)
    return
  }
  let { x, y, width, height } = f
  if (drag.mode.includes('w')) { const nx = clamp(f.x + dx, 0, f.x + f.width - MIN); width = f.width + (f.x - nx); x = nx }
  if (drag.mode.includes('e')) width = clamp(f.width + dx, MIN, 1 - f.x)
  if (drag.mode.includes('n')) { const ny = clamp(f.y + dy, 0, f.y + f.height - MIN); height = f.height + (f.y - ny); y = ny }
  if (drag.mode.includes('s')) height = clamp(f.height + dy, MIN, 1 - f.y)
  Object.assign(box, { x, y, width, height })
}

function end () {
  drag = null
  window.removeEventListener('mousemove', move)
  window.removeEventListener('mouseup', end)
}

onUnmounted(end)
</script>

<style module>
.layer { position: fixed; inset: 0; z-index: 10000; pointer-events: auto; }
.box {
  position: absolute; box-sizing: border-box; cursor: move;
  border: 2px solid #ffe2a0; border-radius: 2px;
  /* Everything outside the box dims, so the panel under it stands out. */
  box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.45), 0 0 10px 2px rgba(255, 226, 160, 0.45);
}
.handle { position: absolute; width: 12px; height: 12px; background: #ffe2a0; border: 1px solid #0a0806; border-radius: 2px; }
.n { top: -7px; left: calc(50% - 6px); cursor: ns-resize; }
.s { bottom: -7px; left: calc(50% - 6px); cursor: ns-resize; }
.e { right: -7px; top: calc(50% - 6px); cursor: ew-resize; }
.w { left: -7px; top: calc(50% - 6px); cursor: ew-resize; }
.ne { top: -7px; right: -7px; cursor: nesw-resize; }
.sw { bottom: -7px; left: -7px; cursor: nesw-resize; }
.nw { top: -7px; left: -7px; cursor: nwse-resize; }
.se { bottom: -7px; right: -7px; cursor: nwse-resize; }
.bar {
  position: absolute; display: flex; align-items: center; gap: 6px; max-width: 34rem;
  padding: 6px 8px; border-radius: var(--w-r-md);
  background: var(--w-panel); border: 1px solid var(--w-line-strong); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-sm); color: var(--w-fg);
}
.tip { flex: 1; min-width: 0; }
</style>
