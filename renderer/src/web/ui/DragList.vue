<template>
  <div ref="root" @pointerdown="lift">
    <div v-for="item of modelValue" :key="item.id" data-drag-row :class="$style.row">
      <slot name="item" :element="item" />
    </div>
    <slot name="footer" />
  </div>
</template>

<script setup lang="ts" generic="T extends { id: number }">
// A list put in order by dragging its rows, by the part of a row marked
// data-qa="drag-handle". The rows stay where they are in the page until the
// drop: the lifted one follows the pointer and the others move aside.
import { onBeforeUnmount, ref } from 'vue'
import { followPointer } from '@/web/woke/ui/pointer-drag'
import { landingAt, makeRoom, moved } from './drag-order'

const props = defineProps<{
  modelValue: T[]
  // Rows side by side, not one under the other.
  sideways?: boolean
}>()
const emit = defineEmits<{ 'update:modelValue': [list: T[]] }>()

// How near the edge of its scrolling box the pointer scrolls it, and how fast.
const SCROLL_NEAR = 40
const SCROLL_STEP = 10

const root = ref<HTMLElement>()
let drop: (() => void) | undefined
let gone = false
onBeforeUnmount(() => { gone = true; drop?.() })

function scrollerOf (el: HTMLElement): HTMLElement | null {
  for (let at = el.parentElement; at; at = at.parentElement) {
    if (/auto|scroll/.test(getComputedStyle(at).overflowY) && at.scrollHeight > at.clientHeight) return at
  }
  return null
}

function lift (e: PointerEvent) {
  const box = root.value
  if (!box || drop || e.button !== 0 || !(e.target as Element).closest('[data-qa=drag-handle]')) return
  const rows = [...box.children].filter((el): el is HTMLElement => el instanceof HTMLElement && el.dataset.dragRow != null)
  const from = rows.findIndex(row => row.contains(e.target as Element))
  if (from < 0) return
  // No text selection while dragging.
  e.preventDefault()

  const ids = props.modelValue.map(item => item.id)
  const zoom = (box as HTMLElement & { currentCSSZoom?: number }).currentCSSZoom || 1
  const spans = rows.map(row => {
    const r = row.getBoundingClientRect()
    return props.sideways ? { start: r.left, end: r.right } : { start: r.top, end: r.bottom }
  })
  const scroller = props.sideways ? null : scrollerOf(box)
  const scrolledAt = scroller?.scrollTop ?? 0
  const pressedAt = props.sideways ? e.clientX : e.clientY
  let pointer = pressedAt
  let to = from
  let frame = 0

  const shift = (row: HTMLElement, px: number) => {
    row.style.transform = px ? `translate${props.sideways ? 'X' : 'Y'}(${px / zoom}px)` : ''
  }
  function draw () {
    // What scrolled by under the pointer counts as moved over.
    const by = pointer - pressedAt + ((scroller?.scrollTop ?? 0) - scrolledAt) * zoom
    to = landingAt(spans, from, by)
    const aside = makeRoom(spans, from, to)
    rows.forEach((row, i) => { shift(row, i === from ? by : aside[i]) })
  }
  function scroll () {
    frame = requestAnimationFrame(scroll)
    const r = scroller!.getBoundingClientRect()
    const step = pointer < r.top + SCROLL_NEAR ? -SCROLL_STEP : pointer > r.bottom - SCROLL_NEAR ? SCROLL_STEP : 0
    const before = scroller!.scrollTop
    if (step) scroller!.scrollTop += step
    if (scroller!.scrollTop !== before) draw()
  }

  rows[from].dataset.lifted = ''
  box.dataset.dragging = ''
  if (scroller) frame = requestAnimationFrame(scroll)
  drop = followPointer((ev) => {
    pointer = props.sideways ? ev.clientX : ev.clientY
    draw()
  }, () => {
    drop = undefined
    cancelAnimationFrame(frame)
    delete rows[from].dataset.lifted
    delete box.dataset.dragging
    for (const row of rows) row.style.transform = ''
    // A list that changed under the drag keeps its own order.
    const same = props.modelValue.length === ids.length && props.modelValue.every((item, i) => item.id === ids[i])
    if (!gone && same && to !== from) emit('update:modelValue', moved(props.modelValue, from, to))
  })
}
</script>

<style module>
[data-dragging] > .row:not([data-lifted]) { transition: transform 200ms; }
.row[data-lifted] { position: relative; z-index: 1; opacity: 0.8; }
</style>
