<template>
  <!-- Where Expedition Solver reads the Combinations panel: drag the box onto
       the panel, its corner to size it (RuneTracker's setup step). -->
  <div :class="$style.layer" data-testid="runeshape-area-setup" @mousedown.self.prevent>
    <div :class="$style.box" :style="at(box.x, box.y, box.w, box.h)" data-testid="runeshape-area-box" @mousedown.prevent="start($event, false)">
      <span :class="$style.handle" @mousedown.stop.prevent="start($event, true)" />
    </div>
    <div :class="$style.bar" :style="at(box.x, Math.min(box.y + box.h + 0.01, 0.92))">
      <span :class="$style.tip">Drag over the Combinations panel</span>
      <WButton size="sm" variant="primary" data-testid="runeshape-area-save" @click="save">Save</WButton>
      <WButton size="sm" title="The built-in place for your resolution" @click="emit('auto')">Automatic</WButton>
      <WButton size="sm" @click="emit('cancel')">Cancel</WButton>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onUnmounted, reactive } from 'vue'
import { WButton } from '../ui'

interface Frac { x: number, y: number, width: number, height: number }
const props = defineProps<{ initial: Frac }>()
const emit = defineEmits<{ save: [Frac], auto: [], cancel: [] }>()

const i = props.initial
const box = reactive({ x: i.x, y: i.y, w: i.width, h: i.height })
const p = (v: number) => `${(v * 100).toFixed(3)}%`
const at = (x: number, y: number, w?: number, h?: number) => ({ left: p(x), top: p(y), width: w && p(w), height: h && p(h) })
const r4 = (v: number) => +v.toFixed(4)
const save = () => emit('save', { x: r4(box.x), y: r4(box.y), width: r4(box.w), height: r4(box.h) })

let drag: { size: boolean, x: number, y: number, from: typeof box } | null = null
function start (e: MouseEvent, size: boolean) {
  drag = { size, x: e.clientX, y: e.clientY, from: { ...box } }
  addEventListener('mousemove', move)
  addEventListener('mouseup', end)
  // Losing focus mid-drag can swallow the mouseup.
  addEventListener('blur', end)
}
function move (e: MouseEvent) {
  if (!drag) return
  const f = drag.from
  const dx = (e.clientX - drag.x) / innerWidth
  const dy = (e.clientY - drag.y) / innerHeight
  // Smallest box: a few rows of runes.
  if (drag.size) Object.assign(box, { w: Math.min(1 - f.x, Math.max(0.04, f.w + dx)), h: Math.min(1 - f.y, Math.max(0.04, f.h + dy)) })
  else Object.assign(box, { x: Math.min(1 - f.w, Math.max(0, f.x + dx)), y: Math.min(1 - f.h, Math.max(0, f.y + dy)) })
}
function end () {
  drag = null
  removeEventListener('mousemove', move)
  removeEventListener('mouseup', end)
  removeEventListener('blur', end)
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
.handle { position: absolute; right: -7px; bottom: -7px; width: 14px; height: 14px; cursor: nwse-resize; background: #ffe2a0; border: 1px solid #0a0806; border-radius: 2px; }
.bar {
  position: absolute; display: flex; align-items: center; gap: 6px; max-width: 34rem;
  padding: 6px 8px; border-radius: var(--w-r-md);
  background: var(--w-panel); border: 1px solid var(--w-line-strong); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-sm); color: var(--w-fg);
}
.tip { flex: 1; min-width: 0; }
</style>
