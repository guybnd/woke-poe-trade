<template>
  <div
    v-for="(k, i) in shown"
    :key="`${i}:${k.id}`"
    :ref="el => setEl(i, el as HTMLElement | null)"
    :class="$style.kwTip"
    :style="k.style"
    role="tooltip"
    data-keyword-tip
    :data-kw="k.id"
  >
    <header :class="$style.term">{{ k.term }}</header>
    <p v-for="(para, n) in k.paragraphs" :key="n" :class="$style.para"><KwText :text="para" :level="i" /></p>
  </div>
</template>

<script setup lang="ts">
// The keyword tooltips over a pinned tooltip (keyword-stack.ts), each beside
// the word that opened it, as the game shows them. One stays while the pointer
// is on it or on its word; leaving both closes it and those it opened.
import { computed, onMounted, onUnmounted, shallowRef, watch } from 'vue'
import { keywords } from './keywords'
import { closeKeywords, keywordStack } from './keyword-stack'
import KwText from './KwText.vue'

const props = defineProps<{ zoom: number }>()

const els: Array<HTMLElement | null> = []
function setEl (i: number, el: HTMLElement | null) { els[i] = el }

const GAP = 6
const EDGE = 8
// Measured sizes, by level, to keep each on the screen.
const sizes = shallowRef<Array<{ w: number, h: number }>>([])

const shown = computed(() => keywordStack.value.map((k, i) => {
  const e = keywords.value.entry(k.id)
  const r = k.from.getBoundingClientRect()
  const size = sizes.value[i]
  const z = props.zoom
  let left = r.left
  let top = r.bottom + GAP
  if (size) {
    left = Math.max(EDGE, Math.min(left, window.innerWidth - size.w - EDGE))
    if (top + size.h > window.innerHeight - EDGE) top = Math.max(EDGE, r.top - GAP - size.h)
  }
  return {
    id: k.id,
    term: e?.term ?? k.from.textContent ?? '',
    paragraphs: (e?.definition ?? '').split(/\n\s*\n/).map(p => p.replace(/\s*\n\s*/g, ' ').trim()).filter(Boolean),
    style: { zoom: String(z), left: `${left / z}px`, top: `${top / z}px`, visibility: size ? 'visible' as const : 'hidden' as const }
  }
}))

// Measured once drawn: on mount (this mounts with a keyword already open,
// which a watch alone never sees, so it stayed hidden) and after each change.
function measure () {
  sizes.value = keywordStack.value.map((_, i) => {
    const r = els[i]?.getBoundingClientRect()
    return { w: r?.width ?? 0, h: r?.height ?? 0 }
  })
}
onMounted(measure)
watch(keywordStack, measure, { flush: 'post' })

// Close those the pointer has left, after a moment, so crossing the gap
// between a word and its tooltip doesn't close it.
let timer: ReturnType<typeof setTimeout> | undefined
function onMove () {
  clearTimeout(timer)
  if (!keywordStack.value.length) return
  timer = setTimeout(() => {
    const stack = keywordStack.value
    let keep = 0
    for (let i = stack.length - 1; i >= 0; i--) {
      if (els[i]?.matches(':hover') || stack[i].from.matches(':hover')) { keep = i + 1; break }
    }
    closeKeywords(keep)
  }, 250)
}
watch(() => keywordStack.value.length > 0, (on) => {
  if (on) window.addEventListener('mousemove', onMove, true)
  else { window.removeEventListener('mousemove', onMove, true); clearTimeout(timer) }
})
onUnmounted(() => {
  window.removeEventListener('mousemove', onMove, true)
  clearTimeout(timer)
  closeKeywords()
})
</script>

<style module>
.kwTip {
  position: fixed;
  z-index: 1001;
  width: max-content;
  max-width: 360px;
  padding: 6px 12px 8px;
  text-align: left;
  font-family: var(--w-body);
  font-size: var(--w-fs-sm);
  line-height: 1.35;
  color: var(--w-r-normal);
  background: var(--w-tip-bg);
  border: 1px solid rgba(200, 200, 200, 0.35);
  box-shadow: 0 6px 24px rgba(0, 0, 0, 0.7);
}
.term {
  margin-bottom: 4px;
  font-family: var(--w-head);
  font-size: var(--w-fs-md);
  color: #fff;
}
.para { margin: 0; }
.para + .para { margin-top: 6px; }
</style>
