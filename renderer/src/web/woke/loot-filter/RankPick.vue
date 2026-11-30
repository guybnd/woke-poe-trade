<template>
  <!-- A test drop's base rank (Guy's pick A, 2026-11-29): the chip only opens
       a menu; nothing changes until a rank is picked. Was click to lower and
       right-click to raise, which moved ranks by accident. -->
  <span :class="$style.wrap" @click.stop @contextmenu.stop @keydown.stop>
    <button ref="btn" type="button" :class="[$style.chip, cls, { [$style.own]: was }]" :title="title" aria-haspopup="menu" :aria-expanded="open"
      :aria-label="title" data-rank-pick @click="toggle">
      {{ RANK_TEXT[rank] }}<i class="fas fa-caret-down" :class="$style.car" aria-hidden="true" />
    </button>
    <Teleport to="body">
      <div v-if="open" ref="pop" data-w-popup :class="$style.pop" :style="popStyle" role="menu" :aria-label="`Base rank for ${name}`" data-rank-pick-menu @click.stop @keydown.esc.stop="close(true)">
        <div :class="$style.head"><i class="fas fa-shield-halved" aria-hidden="true" /> Base rank</div>
        <button v-for="k in RANK_KEYS" :key="k" type="button" role="menuitemradio" :aria-checked="k === rank" :class="$style.opt" @click="pick(k)">
          <i :class="[RANK_ICON[k], $style.ico, $style[sign(k)]]" aria-hidden="true" />
          <b :class="$style[sign(k)]">{{ RANK_TEXT[k] }}</b>
          <span :class="$style.lbl">{{ WEIGHT_LABEL[k] }}</span>
          <span :class="$style.pts">{{ pointsText(points(mult[k])) }}</span>
          <i :class="['fas fa-check', $style.tick, { [$style.hid]: k !== rank }]" aria-hidden="true" />
        </button>
        <template v-if="was">
          <div :class="$style.sep" />
          <button type="button" role="menuitem" :class="$style.opt" data-rank-pick-reset @click="pick(null)">
            <i :class="['fas fa-rotate-left', $style.ico, $style.zero]" aria-hidden="true" />
            <b :class="$style.zero">{{ RANK_TEXT[was] }}</b>
            <span :class="$style.lbl">Filter's rank</span>
          </button>
        </template>
      </div>
    </Teleport>
  </span>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { RANK_KEYS, WEIGHT_LABEL } from './weights'
import type { RankKey, WeightKey } from './weights'
import { points, pointsText } from './weight-samples'
import { tipZoom } from '../ui/popup-zoom'
import { closeOnHide } from './close-on-hide'

const props = defineProps<{
  // The base's name, its rank now and, when you changed it, the filter's.
  name: string
  rank: RankKey
  was?: RankKey
  mult: Record<WeightKey, number>
}>()
// null: back to the filter's rank.
const emit = defineEmits<{ pick: [rank: RankKey | null] }>()

const RANK_TEXT: Record<RankKey, string> = { x1: 'X1', x2: 'X2', r1: 'R1', r2: 'R2', r3: 'R3', r0: 'R–', rj: 'R✕' }
const RANK_ICON: Record<RankKey, string> = {
  x1: 'fas fa-gem',
  x2: 'far fa-gem',
  r1: 'fas fa-dice-one',
  r2: 'fas fa-dice-two',
  r3: 'fas fa-dice-three',
  r0: 'fas fa-circle-minus',
  rj: 'fas fa-eye-slash'
}
const sign = (k: RankKey) => props.mult[k] > 1 ? 'plus' : props.mult[k] < 1 ? 'minus' : 'zero'
const cls = computed(() => sign(props.rank))
const title = computed(() => {
  const own = props.was ? ` (yours; the filter says ${WEIGHT_LABEL[props.was]})` : ''
  return `${props.name}: ${WEIGHT_LABEL[props.rank]}${own}. Click to pick a rank.`
})

const open = ref(false)
const btn = ref<HTMLElement | null>(null)
const pop = ref<HTMLElement | null>(null)
const popStyle = ref<Record<string, string>>({})

// Under the chip (above when there's no room), as big as the window the chip
// is in (popup-zoom.ts); with CSS zoom, left and top are in zoomed units.
const W = 230
function place () {
  const r = btn.value?.getBoundingClientRect()
  if (!r) return
  const z = btn.value ? tipZoom(btn.value) : 1
  const w = W * z
  const h = pop.value?.getBoundingClientRect().height ?? 240 * z
  const left = Math.max(4, Math.min(r.left, window.innerWidth - w - 4))
  const below = r.bottom + 4 + h <= window.innerHeight - 4 || r.top - 4 - h < 4
  const top = below ? Math.min(r.bottom + 4, Math.max(4, window.innerHeight - 4 - h)) : r.top - 4 - h
  popStyle.value = { zoom: String(z), left: `${left / z}px`, top: `${top / z}px`, width: `${W}px` }
}
function onDoc (e: MouseEvent) {
  const t = e.target as Node
  if (pop.value?.contains(t) || btn.value?.contains(t)) return
  close(false)
}
function onKey (e: KeyboardEvent) { if (e.key === 'Escape') close(true) }
function onScroll (e: Event) {
  if (!pop.value?.contains(e.target as Node)) close(false)
}
// Closed when the overlay hides or its window does (close-on-hide.ts).
let stopHide: (() => void) | null = null
async function toggle () {
  if (open.value) { close(false); return }
  open.value = true
  popStyle.value = { width: `${W}px`, left: '0', top: '0', visibility: 'hidden', zoom: String(btn.value ? tipZoom(btn.value) : 1) }
  await nextTick()
  if (!open.value) return
  place()
  document.addEventListener('mousedown', onDoc, true)
  stopHide = closeOnHide(() => close(false), () => btn.value)
  document.addEventListener('keydown', onKey, true)
  window.addEventListener('scroll', onScroll, true)
  ;(pop.value?.querySelector('[aria-checked="true"]') as HTMLElement | null)?.focus()
}
function close (focus: boolean) {
  if (!open.value) return
  open.value = false
  document.removeEventListener('mousedown', onDoc, true)
  stopHide?.()
  stopHide = null
  document.removeEventListener('keydown', onKey, true)
  window.removeEventListener('scroll', onScroll, true)
  if (focus) btn.value?.focus()
}
function pick (k: RankKey | null) {
  if (k !== props.rank || k == null) emit('pick', k)
  close(true)
}
onBeforeUnmount(() => close(false))
</script>

<style module>
.wrap { display: inline-flex; flex: none; }
.chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 2px;
  min-width: 28px;
  padding: 0 3px 0 4px;
  border: 0;
  border-radius: var(--w-r-sm);
  background: rgba(0, 0, 0, 0.6);
  color: var(--w-fg);
  font-family: inherit;
  font-size: var(--w-fs-xs);
  line-height: calc(13px * var(--w-text-scale, 1));
  font-variant-numeric: tabular-nums;
  cursor: pointer;
}
.chip:hover, .chip[aria-expanded='true'] { outline: 1px solid var(--w-accent); }
.car { font-size: 0.8em; opacity: 0.6; }
.own { box-shadow: inset 0 -2px 0 var(--w-accent); }
.plus { color: #8fd18a; }
.minus { color: #e08a8a; }
.zero { color: var(--w-dim); }
.pop { position: fixed; z-index: 1000; background: var(--w-bevel); border: 1px solid var(--w-frame); border-radius: var(--w-r-sm); box-shadow: 0 0 0 1px #000, 0 8px 22px rgba(0, 0, 0, 0.7); font-size: var(--w-fs-sm); color: var(--w-fg); padding-bottom: 3px; }
.head { font-family: var(--w-label); color: var(--w-gold); padding: 4px 10px; border-bottom: 1px solid var(--w-line); font-size: var(--w-fs-md); margin-bottom: 3px; }
.head i { font-size: var(--w-fs-xs); opacity: 0.8; }
.opt { display: grid; grid-template-columns: 16px 24px 1fr auto 12px; gap: 6px; align-items: center; width: 100%; padding: 3px 10px; border: none; background: none; color: var(--w-fg); text-align: left; cursor: pointer; font-size: var(--w-fs-sm); }
.opt:hover, .opt:focus-visible { background: var(--w-panel-2); outline: none; }
.opt[aria-checked='true'] { background: var(--w-panel-2); }
.opt b { font-weight: 600; font-size: var(--w-fs-xs); }
.ico { text-align: center; font-size: var(--w-fs-sm); }
.lbl { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.pts { color: var(--w-dim); font-size: var(--w-fs-xs); font-variant-numeric: tabular-nums; }
.tick { color: var(--w-gold-hi); font-size: var(--w-fs-xs); }
.hid { visibility: hidden; }
.sep { border-top: 1px solid var(--w-line); margin: 3px 6px; }
</style>
