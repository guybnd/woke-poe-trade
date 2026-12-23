<template>
  <!-- A ruler step's settings (Guy's pick A, 2026-11-30): a popover under the
       step name you clicked, with a caret, over the page (nothing below
       moves). ✕, Esc or a click outside closes it. -->
  <Teleport to="body">
    <div ref="pop" data-w-popup :class="$style.pop" :style="popStyle" role="dialog" :aria-label="`${pfx}${name} settings`" data-currency-step-editor :data-currency-step-pop="s" @keydown.esc.stop.prevent="escape">
      <span :class="$style.caret" :style="{ left: `${caretX}px` }" aria-hidden="true" />
      <div :class="$style.head">
        <button v-if="s === 0" type="button" role="switch" :class="[$style.sw, { [$style.swOn]: faint.on }]" :aria-checked="faint.on" aria-label="Show Faint" :title="faint.on && !faintActive ? 'Faint: on, not at this Strictness' : 'Faint: piles under the line, small and see-through'" data-loot-faint @click="emit('faint', { on: !faint.on })"><i /></button>
        <button v-else-if="canToggle" type="button" role="switch" :class="[$style.sw, { [$style.swOn]: on }]" :aria-checked="on" :aria-label="`${pfx}Show ${name}`" :title="on ? `${name}: on · click to turn off` : `${name}: off · click to turn on`" data-step-pop-on @click="emit('toggle')"><i /></button>
        <span :class="$style.preview" data-no-item-tip="a sample of the step's label look">
          <LabelPreview :text="sampleText" :actions="[]" :style-override="look" visibility="Show" :extras="false" :scale="0.85" />
        </span>
        <b :class="$style.name">{{ pfx }}{{ name }}</b>
        <span v-if="custom" :class="$style.custom" :title="`${builtInText}. The look is ${name}'s for every section`" data-step-custom>Custom</span>
        <button v-if="bias != null" type="button" :class="[$style.chip, { [$style.gold]: bias !== 100, [$style.openChip]: biasOpen }]" :aria-expanded="biasOpen"
          :title="`Price bias for every item in ${ownCatName}: ${bias}%`" data-step-bias @click="biasOpen = !biasOpen"><i class="fas fa-arrows-alt-h" aria-hidden="true" /> Price bias <b>{{ bias }}%</b></button>
        <span class="flex-1" />
        <button v-if="s !== 0" type="button" class="w-icon-btn" :disabled="!custom" :title="custom ? `${name} back to built-in, every section: ${builtInText.replace(/^Built-in: /, '')}` : 'Same as built-in'" aria-label="Back to built-in" data-step-back @click="emit('look', null)"><i class="fas fa-undo" aria-hidden="true" /></button>
        <button type="button" class="w-icon-btn" :class="$style.x" title="Close (Esc)" aria-label="Close" data-step-close @click="emit('close')"><i class="fas fa-times" aria-hidden="true" /></button>
      </div>

      <div v-if="biasOpen && bias != null" :class="$style.menu">
        <BiasSlider :model-value="bias" :label="`${ownCatName} price bias`" @update:model-value="n => emit('bias', n)" />
      </div>

      <!-- Faint: its switch above, and while which Strictness. -->
      <div v-if="s === 0" :class="$style.chips">
        <label :class="[$style.chip, { [$style.off]: !faint.on }]" data-loot-faint-until>while Strictness is under
          <select :value="faint.until" :class="$style.sel" aria-label="Faint shows while Strictness is under this" :disabled="!faint.on" @change="emit('faint', { until: Number(($event.target as HTMLSelectElement).value) })">
            <option v-for="u in FAINT_UNTILS" :key="u.v" :value="u.v">{{ u.label }}</option>
          </select></label>
      </div>

      <template v-else>
        <div v-if="price != null" :class="$style.chips">
          <label :class="[$style.chip, $style.from]" :title="`${name} starts at this many ${({ c: 'chaos', ex: 'exalts', div: 'divines', gold: 'gold' })[unit]} (the ruler's handle)`">From
            <ClickNum :value="round(price)" :min="unit !== 'gold' ? 0.0001 : 1" :step="unit !== 'gold' ? 'any' : 1" :unit="unit" :label="`${pfx}${name} from`" :class="{ [$style.numMoved]: priceMoved }" data-step-from @set="n => emit('price', n)" />
            <s v-if="priceMoved && builtIn != null" :class="$style.was" :title="`${builtInName}: ${round(builtIn)}${unit}. Click to go back`" role="button" tabindex="0" data-step-from-was
              @click.prevent="emit('price', builtIn!)" @keydown.enter.prevent="emit('price', builtIn!)">{{ round(builtIn) }}</s>
          </label>
        </div>
        <StyleEditor kind="step" :look="look" :base="builtInLook" :preview-text="sampleText" :no-sound="gold" data-step-look @patch="p => emit('look', p)" />

        <!-- The same step in other sections of the page. -->
        <div v-if="others.length" :class="$style.samples" data-no-item-tip="label look samples, not item rows">
          <LabelPreview v-for="o in others.slice(0, 3)" :key="o" :text="catArt(o)" :actions="[]" :style-override="currencyFullLook(s, o, c)" visibility="Show" :extras="false" :scale="0.6" />
          <span v-if="others.length > 3" class="w-faint text-xs" :title="others.slice(3).map(catArt).join(', ')">+{{ others.length - 3 }}</span>
        </div>
      </template>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { tipZoom } from '../ui/popup-zoom'
import BiasSlider from './BiasSlider.vue'
import LabelPreview from './LabelPreview.vue'
import StyleEditor from './StyleEditor.vue'
import ClickNum from './ClickNum.vue'
import { ALL_CATEGORIES } from './loot-sections'
import { CSTEP_NAMES, FAINT_UNTIL } from './currency-settings'
import { currencyFullLook } from './loot-looks'
import type { CStep, CurrencySettings } from './currency-settings'
import { DEFAULT_FONT } from './edits'
import type { StylePatch } from './edits'
import { closeOnHide } from './close-on-hide'
import { soundLabel } from './sounds'

const props = defineProps<{
  s: CStep
  // The step's name on the ruler, clicked: the popover hangs under it.
  anchor: HTMLElement
  c: CurrencySettings
  // The section whose colours the look shows.
  cat: string
  // "Orbs: " on a section's ruler, '' on All loot's.
  pfx: string
  // This ruler's start price for the step (after Strictness), and what it is
  // without your change here; undefined on Faint.
  price?: number
  builtIn?: number
  builtInName: string
  unit: 'c' | 'ex' | 'div' | 'gold'
  on: boolean
  canToggle: boolean
  // A section's ruler: its price bias.
  bias?: number
  ownCatName?: string
  sampleText: string
  others: string[]
  faintLook: StylePatch
  faintActive: boolean
  gold?: boolean
}>()
const emit = defineEmits<{
  close: []
  look: [p: StylePatch | null]
  price: [n: number]
  toggle: []
  bias: [n: number]
  faint: [p: Partial<CurrencySettings['faint']>]
}>()

const name = computed(() => props.s === 0 ? 'Faint' : CSTEP_NAMES[props.s])
const faint = computed(() => props.c.faint)
const look = computed<StylePatch>(() => props.s === 0 ? props.faintLook : currencyFullLook(props.s, props.cat, props.c))
const own = computed(() => props.c.steps[String(props.s)])
const custom = computed(() => props.s !== 0 && !!own.value && Object.keys(own.value).length > 0)
const builtInLook = computed(() => currencyFullLook(props.s, props.cat, { ...props.c, steps: {} }))
const builtInText = computed(() => {
  const b = builtInLook.value
  return `Built-in: size ${b.fontSize ?? DEFAULT_FONT}, sound ${b.sound ? `${soundLabel(b.sound.id)} ${b.sound.volume}` : 'none'}, beam ${b.effect ? (b.effect.temp ? 'on drop' : 'on') : 'none'}, map icon ${b.icon ? ['Large', 'Medium', 'Small'][b.icon.size] ?? '' : 'none'}`
})
const catArt = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.art ?? id
const FAINT_UNTILS = [1, FAINT_UNTIL, 1.55, 1.95, 2.45, 99].map(v => ({ v, label: v >= 99 ? 'always' : `×${v.toFixed(2)}` }))

// Two significant figures under 10, whole above (as on the ruler).
function round (v: number): number {
  if (props.unit === 'gold') return Math.max(1, Math.round(v))
  if (v >= 10) return Math.round(v)
  return Number(v.toPrecision(2))
}
const priceMoved = computed(() => props.price != null && props.builtIn != null && round(props.price) !== round(props.builtIn))

const biasOpen = ref(false)

// Placed under its step, as big as the window it's in (popup-zoom.ts); with
// CSS zoom, left and top are in zoomed units.
const W = 480
const pop = ref<HTMLElement | null>(null)
const popStyle = ref<Record<string, string>>({ width: `${W}px`, left: '0', top: '0', visibility: 'hidden' })
const caretX = ref(24)
function place () {
  const r = props.anchor.getBoundingClientRect()
  if (!r.width && !r.height) { emit('close'); return }
  const z = tipZoom(props.anchor)
  const w = Math.min(W * z, window.innerWidth - 8)
  const mid = r.left + r.width / 2
  const left = Math.max(4, Math.min(mid - w / 2, window.innerWidth - w - 4))
  const top = r.bottom + 8 * z
  caretX.value = Math.max(10, Math.min(w / z - 22, (mid - left) / z - 6))
  popStyle.value = { zoom: String(z), left: `${left / z}px`, top: `${top / z}px`, width: `${w / z}px` }
}
function onDoc (e: Event) {
  const t = e.target as Node
  // The anchor's own click toggles it (the ruler handles that).
  if (pop.value?.contains(t) || props.anchor.contains(t)) return
  emit('close')
}
function escape () {
  if (biasOpen.value) { biasOpen.value = false; return }
  emit('close')
}
function onKey (e: KeyboardEvent) {
  if (e.key !== 'Escape' || pop.value?.contains(e.target as Node)) return
  e.stopPropagation()
  e.preventDefault()
  escape()
}
// Follows its step on a scroll; closes once the step scrolls out of view.
function onScroll (e: Event) {
  if (pop.value?.contains(e.target as Node)) return
  const r = props.anchor.getBoundingClientRect()
  let box: Element | null = props.anchor.parentElement
  while (box && !/(auto|scroll)/.test(getComputedStyle(box).overflowY)) box = box.parentElement
  const v = box?.getBoundingClientRect() ?? { top: 0, bottom: window.innerHeight }
  if (r.bottom < v.top || r.top > v.bottom) emit('close')
  else place()
}
// Keyboard: focus moving outside closes it too (another step's name).
function onFocus (e: FocusEvent) {
  const t = e.target as Node
  if (pop.value?.contains(t) || props.anchor.contains(t)) return
  emit('close')
}
let stopHide: (() => void) | null = null
onMounted(() => {
  stopHide = closeOnHide(() => emit('close'), () => props.anchor)
  nextTick(() => {
    place()
    ;(pop.value?.querySelector('[data-step-close]') as HTMLElement | null)?.focus({ preventScroll: true })
  })
  document.addEventListener('mousedown', onDoc, true)
  document.addEventListener('focusin', onFocus, true)
  document.addEventListener('keydown', onKey, true)
  window.addEventListener('scroll', onScroll, true)
  window.addEventListener('resize', place)
})
onBeforeUnmount(() => {
  stopHide?.()
  stopHide = null
  document.removeEventListener('mousedown', onDoc, true)
  document.removeEventListener('focusin', onFocus, true)
  document.removeEventListener('keydown', onKey, true)
  window.removeEventListener('scroll', onScroll, true)
  window.removeEventListener('resize', place)
})
// Another step on the same ruler: move under it.
watch(() => [props.anchor, props.s], () => {
  stopHide?.()
  stopHide = closeOnHide(() => emit('close'), () => props.anchor)
  nextTick(place)
})
</script>

<style module>
.pop {
  position: fixed; z-index: 1000; display: flex; flex-direction: column; gap: 7px; padding: 8px 10px; box-sizing: border-box;
  background: linear-gradient(#211a12, #15110c); border: 1px solid var(--w-frame, #b08a4a); border-radius: var(--w-r-sm);
  box-shadow: 0 0 0 1px #000, 0 10px 28px rgba(0, 0, 0, .7); font-size: var(--w-fs-sm); color: var(--w-fg);
}
.caret { position: absolute; top: -7px; width: 12px; height: 12px; background: #211a12; border-left: 1px solid var(--w-frame, #b08a4a); border-top: 1px solid var(--w-frame, #b08a4a); transform: rotate(45deg); }
.head { display: flex; align-items: center; gap: 7px; flex-wrap: wrap; }
.preview { display: inline-flex; max-width: 13rem; overflow: hidden; }
.name { font-family: var(--w-label); font-weight: 400; color: var(--w-gold-hi, #e6c98a); font-size: var(--w-fs-md); white-space: nowrap; }
.custom { display: inline-flex; align-items: center; gap: 4px; font-family: var(--w-label); font-size: var(--w-fs-xs); color: var(--w-gold-hi, #e6c98a); border: 1px solid var(--w-gold, #c8a45c); padding: 0 6px; border-radius: var(--w-r-sm); cursor: help; }
.custom::before { content: ''; width: 6px; height: 6px; border-radius: 50%; background: var(--w-gold-hi, #e6c98a); }
.x { color: #e8d8b0; }
.chips { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
.chip {
  display: inline-flex; align-items: center; gap: 5px; border: 1px solid var(--w-line); background: #0f0c09; border-radius: var(--w-r-sm);
  padding: 2px 7px; font-size: var(--w-fs-xs); color: var(--w-fg); white-space: nowrap; cursor: pointer;
}
button.chip:hover, .openChip { border-color: var(--w-frame, #6a5530); }
.chip b { font-weight: 400; color: var(--w-gold-hi, #e6c98a); }
.gold { border-color: var(--w-gold, #c8a45c); color: var(--w-gold-hi, #e6c98a); }
.off, .off b { color: var(--w-faint); }
.from { cursor: default; }
.chip .numMoved { color: #ffe196; text-decoration-color: var(--w-gold, #c8a45c); }
.was { color: var(--w-faint); cursor: pointer; }
.was:hover { color: var(--w-fg); }
.sel { background: #000; color: var(--w-fg); border: 1px solid var(--w-line); font: inherit; font-size: var(--w-fs-xs); }
.sw { position: relative; flex: none; width: 22px; height: 12px; padding: 0; border: 1px solid var(--w-line); background: #000; border-radius: 2px; cursor: pointer; }
.sw i { position: absolute; top: 1px; left: 1px; width: 8px; height: 8px; background: #555; transition: left .1s; }
.swOn { border-color: var(--w-gold, #c8a45c); }
.swOn i { left: 11px; background: var(--w-gold-hi, #e6c98a); }
.sw:focus-visible { outline: 1px solid var(--w-gold-hi, #e6c98a); }
.menu { display: flex; flex-direction: column; gap: 6px; padding: 6px; background: #100c08; border: 1px solid var(--w-frame, #b08a4a); border-radius: var(--w-r-sm); }
.samples { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; padding-top: 6px; border-top: 1px solid var(--w-line); }
</style>
