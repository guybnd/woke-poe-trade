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
    :data-kw-held="k.held || undefined"
    :data-tip-game="poe2 ? 'poe2' : 'poe1'"
    @mousedown="press($event, i)"
  >
    <button v-if="k.held" type="button" :class="$style.close" title="Close" aria-label="Close" data-tip-close @click="closeKeywords(i)">×</button>
    <header :class="[$style.term, { [$style.art]: !!head }]" :style="head">{{ k.term }}</header>
    <div :class="$style.body">
      <p v-for="(para, n) in k.paragraphs" :key="n" :class="$style.para"><KwText :text="para" :level="i" :self="k.id" /></p>
    </div>
    <footer v-if="!k.held" :class="$style.hint"><kbd>Alt</kbd> + click: keep open</footer>
  </div>
</template>

<script setup lang="ts">
// The keyword tooltips over a pinned tooltip (keyword-stack.ts), each above
// the word that opened it, in the game's tooltip art. One shows while the
// pointer is on it or on its word; leaving both (or the window) closes it and
// those it opened, unless Alt+click kept it. Only a kept
// one's words open more, so a tooltip opening under the pointer never chains
// into the next.
import { computed, onMounted, onUnmounted, shallowRef, watch } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { keywords } from './keywords'
import { closeKeywords, closeUnheld, holdKeyword, keywordStack, placeHeld } from './keyword-stack'
import { altHeld } from './tooltip'
import { headerArt } from './tip-art'
import KwText from './KwText.vue'
import './tip-tones.css'

const props = defineProps<{ zoom: number }>()

const paragraphsOf = (text?: string) => (text ?? '').split(/\n\s*\n/).map(p => p.replace(/\s*\n\s*/g, ' ').trim()).filter(Boolean)

const poe2 = isPoe2Data()
const head = headerArt('normal', false, { poe2 })

// Alt+click on it keeps it open.
function press (e: MouseEvent, level: number) {
  if (!e.altKey) return
  e.preventDefault()
  holdKeyword(level)
}

const els: Array<HTMLElement | null> = []
function setEl (i: number, el: HTMLElement | null) { els[i] = el }

const GAP = 6
const EDGE = 8
// Measured sizes, by level, to keep each on the screen.
const sizes = shallowRef<Array<{ w: number, h: number }>>([])

const shown = computed(() => keywordStack.value.map((k, i) => {
  const e = keywords.value.entry(k.id)
  // A kept one stays where it was drawn, its word perhaps gone.
  if (k.pos) {
    return {
      id: k.id,
      held: true,
      term: e?.term ?? k.id,
      paragraphs: paragraphsOf(e?.definition),
      style: { zoom: String(k.pos.zoom), left: `${k.pos.left / k.pos.zoom}px`, top: `${k.pos.top / k.pos.zoom}px`, visibility: 'visible' as const }
    }
  }
  const r = k.from.getBoundingClientRect()
  const size = sizes.value[i]
  const z = props.zoom
  let left = r.left
  let top = r.bottom + GAP
  if (size) {
    left = Math.max(EDGE, Math.min(left, window.innerWidth - size.w - EDGE))
    // Above the word, as the game puts it, so it never lands under the pointer;
    // below only when there's no room above.
    top = r.top - GAP - size.h >= EDGE ? r.top - GAP - size.h : Math.min(r.bottom + GAP, window.innerHeight - size.h - EDGE)
  }
  return {
    id: k.id,
    held: !!k.held,
    term: e?.term ?? k.from.textContent ?? '',
    paragraphs: paragraphsOf(e?.definition),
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
  // A newly kept one: remember where it is, so it stays there.
  keywordStack.value.forEach((k, i) => {
    const r = els[i]?.getBoundingClientRect()
    if (k.held && !k.pos && r) placeHeld(i, { left: r.left, top: r.top, zoom: props.zoom })
  })
}
// Alt let go: all but the kept ones close, as the game's inspect.
watch(altHeld, (on) => { if (!on) closeUnheld() })
onMounted(measure)
watch(keywordStack, measure, { flush: 'post' })

// The open ones not kept and not under the pointer close at once, as the
// game's do: the top kept one, or the top one the pointer is on (its word, the
// tooltip, or the strip between them, so moving up into it keeps it), and those
// under it stay.
const inside = (r: DOMRect, x: number, y: number) => x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
function closeLeft (x: number, y: number) {
  const stack = keywordStack.value
  let keep = 0
  for (let i = stack.length - 1; i >= 0; i--) {
    if (stack[i].held) { keep = i + 1; break }
    const tipBox = els[i]?.getBoundingClientRect()
    const word = stack[i].from.isConnected ? stack[i].from.getBoundingClientRect() : null
    if (!word || !tipBox) continue
    // The gap between the word and its tooltip (above it, or below when there was no room).
    const above = tipBox.bottom <= word.top
    const gapTop = above ? tipBox.bottom : word.bottom
    const gapBottom = above ? word.top : tipBox.top
    const inGap = x >= word.left && x <= word.right && y >= gapTop - 1 && y <= gapBottom + 1
    if (inside(word, x, y) || inside(tipBox, x, y) || inGap) { keep = i + 1; break }
  }
  closeKeywords(keep)
}
function onMove (e: MouseEvent) {
  if (keywordStack.value.length) closeLeft(e.clientX, e.clientY)
}
// Leaving the window (into the game) sends no more moves: close them then.
function onOut (e: MouseEvent) {
  if (e.relatedTarget == null) closeLeft(-1, -1)
}
function onBlur () { closeUnheld() }
function listen (on: boolean) {
  if (on) {
    window.addEventListener('mousemove', onMove, true)
    document.addEventListener('mouseout', onOut, true)
    window.addEventListener('blur', onBlur)
  } else {
    window.removeEventListener('mousemove', onMove, true)
    document.removeEventListener('mouseout', onOut, true)
    window.removeEventListener('blur', onBlur)
  }
}
watch(() => keywordStack.value.length > 0, listen, { immediate: true })
onUnmounted(() => {
  listen(false)
})
</script>

<style module>
.kwTip {
  position: fixed;
  z-index: 1001;
  width: max-content;
  max-width: 432px;
  min-width: 200px;
  text-align: center;
  font-family: var(--w-head);
  font-size: var(--w-fs-lg);
  line-height: 1.35;
  color: var(--tt-text, var(--w-r-normal));
  background: var(--w-tip-bg);
  border: 1px solid rgba(200, 200, 200, 0.35);
  box-shadow: 0 6px 24px rgba(0, 0, 0, 0.7);
}
.term {
  padding: 5px 24px;
  font-size: var(--w-fs-xl);
  color: #fff;
  border-bottom: 1px solid rgba(200, 200, 200, 0.35);
}
/* The game's normal tooltip bar: ends fixed, the middle repeats. */
.art {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 34px;
  padding: 2px 34px;
  background-position: left center, right center, center;
  background-size: auto 100%;
  background-repeat: no-repeat, no-repeat, repeat-x;
  border-bottom: 0;
}
/* Closes a kept tooltip: a small round button in its top right corner. */
.close {
  position: absolute;
  top: 4px;
  right: 4px;
  z-index: 2;
  display: grid;
  place-items: center;
  width: 20px;
  height: 20px;
  padding: 0;
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  line-height: 1;
  color: #d8cfc0;
  cursor: pointer;
  background: #1a1612;
  border: 1px solid rgba(200, 200, 200, 0.55);
  border-radius: 50%;
}
.close:hover { color: #fff; background: #3a2c18; }
.body { padding: 6px 14px 8px; }
.para { margin: 0; }
.para + .para { margin-top: 6px; }
.hint { padding: 0 14px 6px; font-size: var(--w-fs-sm); color: var(--tt-faint, var(--w-faint)); }
.hint kbd { padding: 0 4px; border: 1px solid rgba(255, 255, 255, 0.25); border-radius: 2px; font-family: inherit; }
</style>
