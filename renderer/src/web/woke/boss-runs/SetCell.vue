<template>
  <!-- A hero number you set (Guy's pick b4): click to type, wheel to step.
       The box takes the number's place, so nothing around it moves. -->
  <input v-if="editing" ref="box" v-model="draft" class="w-input" :class="$style.box" :aria-label="label" data-no-wheel
    @keydown.enter.prevent="commit" @keydown.esc.prevent.stop="editing = false" @blur="commit">
  <WLineNum v-else :label="label" :title="title" :data-tip-acts="acts" @edit="start" @wheel="onWheel"><slot>{{ text }}</slot></WLineNum>
</template>

<script setup lang="ts">
import { nextTick, shallowRef } from 'vue'
import { WLineNum } from '../ui'

const props = defineProps<{
  text: string
  label: string
  title?: string
  // What one wheel notch does, for the tip: "±10 s".
  stepWord: string
}>()
const emit = defineEmits<{
  (e: 'set', text: string): void
  (e: 'step', dir: 1 | -1): void
}>()

const acts = `click:Type|wheel:${props.stepWord}`
const editing = shallowRef(false)
const draft = shallowRef('')
const box = shallowRef<HTMLInputElement | null>(null)

function start () {
  draft.value = props.text
  editing.value = true
  nextTick(() => { box.value?.focus(); box.value?.select() }).catch(() => {})
}
function commit () {
  if (!editing.value) return
  editing.value = false
  const t = draft.value.trim()
  if (t !== '' && t !== props.text) emit('set', t)
}

// A touchpad sends many small deltas: they add up to one notch first.
const NOTCH = 25
let sum = 0
let sumAt = 0
function onWheel (e: WheelEvent) {
  if (e.ctrlKey || e.deltaY === 0) return
  e.preventDefault()
  if (e.timeStamp - sumAt > 400) sum = 0
  sumAt = e.timeStamp
  sum += e.deltaMode === 0 ? e.deltaY : Math.sign(e.deltaY) * NOTCH
  if (Math.abs(sum) < NOTCH) return
  const dir = sum < 0 ? 1 : -1
  sum = 0
  emit('step', dir)
}
</script>

<style module>
.box { width: 5em; height: 1.4em; padding: 0 4px; font: inherit; color: var(--w-fg); background: var(--w-panel-2); border: 1px solid var(--w-accent); border-radius: var(--w-r-sm); outline: none; }
</style>
