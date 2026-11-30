<template>
  <!-- A ruler step's settings (Guy's pick A, 2026-11-30): a popover under the
       step name you clicked, with a caret, over the page (nothing below
       moves). ✕, Esc or a click outside closes it. -->
  <Teleport to="body">
    <div ref="pop" data-w-popup :class="$style.pop" :style="popStyle" role="dialog" :aria-label="`${pfx}${name} settings`" data-currency-step-editor :data-currency-step-pop="s" @keydown.esc.stop.prevent="escape">
      <span :class="$style.caret" :style="{ left: `${caretX}px` }" aria-hidden="true" />
      <div :class="$style.head">
        <span :class="$style.preview" data-no-item-tip="a sample of the step's label look">
          <LabelPreview :text="sampleText" :actions="[]" :style-override="look" visibility="Show" :extras="false" :scale="0.85" />
        </span>
        <b :class="$style.name">{{ pfx }}{{ name }}</b>
        <span v-if="custom" :class="$style.custom" :title="`${builtInText}. The look is ${name}'s for every section`" data-step-custom>Custom</span>
        <button v-if="bias != null" type="button" :class="[$style.chip, { [$style.gold]: bias !== 100, [$style.openChip]: menu === 'bias' }]" :aria-expanded="menu === 'bias'"
          :title="`Price bias for every item in ${ownCatName}: ${bias}%`" data-step-bias @click="flip('bias')"><i class="fas fa-arrows-alt-h" aria-hidden="true" /> Price bias <b>{{ bias }}%</b></button>
        <span class="flex-1" />
        <button v-if="s === 0" type="button" role="switch" :class="[$style.sw, { [$style.swOn]: faint.on }]" :aria-checked="faint.on" aria-label="Show Faint" title="Faint: piles under the line show small and see-through" data-loot-faint @click="emit('faint', { on: !faint.on })"><i /></button>
        <button v-else-if="canToggle" type="button" role="switch" :class="[$style.sw, { [$style.swOn]: on }]" :aria-checked="on" :aria-label="`${pfx}Show ${name}`" :title="on ? `${name}: on · click to turn off` : `${name}: off · click to turn on`" data-step-pop-on @click="emit('toggle')"><i /></button>
        <span v-if="s === 0 || canToggle" :class="$style.swWord">{{ (s === 0 ? faint.on : on) ? 'On' : 'Off' }}</span>
        <button v-if="s !== 0" type="button" class="w-icon-btn" :disabled="!custom" :title="custom ? `${name} back to built-in, every section: ${builtInText.replace(/^Built-in: /, '')}` : 'Same as built-in'" aria-label="Back to built-in" data-step-back @click="emit('look', null)"><i class="fas fa-undo" aria-hidden="true" /></button>
        <button type="button" class="w-icon-btn" :class="$style.x" title="Close (Esc)" aria-label="Close" data-step-close @click="emit('close')"><i class="fas fa-times" aria-hidden="true" /></button>
      </div>

      <div v-if="menu === 'bias' && bias != null" :class="$style.menu">
        <BiasSlider :model-value="bias" :label="`${ownCatName} price bias`" @update:model-value="n => emit('bias', n)" />
        <span class="w-faint text-xs">Every item in {{ ownCatName }} counts at this share of its price</span>
      </div>

      <!-- Faint: its switch above, and while which Strictness. -->
      <div v-if="s === 0" :class="$style.chips">
        <label :class="[$style.chip, { [$style.off]: !faint.on }]" data-loot-faint-until>while Strictness is under
          <select :value="faint.until" :class="$style.sel" aria-label="Faint shows while Strictness is under this" :disabled="!faint.on" @change="emit('faint', { until: Number(($event.target as HTMLSelectElement).value) })">
            <option v-for="u in FAINT_UNTILS" :key="u.v" :value="u.v">{{ u.label }}</option>
          </select></label>
        <span v-if="faint.on && !faintActive" class="w-faint text-xs">off now</span>
      </div>

      <template v-else>
        <div :class="$style.chips">
          <label v-if="price != null" :class="[$style.chip, $style.from]" :title="`${name} starts at this many ${unit === 'c' ? 'chaos' : 'gold'} (the ruler's handle)`">From
            <input :value="round(price)" type="number" :min="unit === 'c' ? 0.01 : 1" :step="unit === 'c' ? 'any' : 1" :class="[$style.num, { [$style.numMoved]: priceMoved }]" :aria-label="`${pfx}${name} from`" data-step-from
              @change="typed($event.target as HTMLInputElement)" @keydown.enter="typed($event.target as HTMLInputElement)">{{ unit }}
            <s v-if="priceMoved && builtIn != null" :class="$style.was" :title="`${builtInName}: ${round(builtIn)}${unit}. Click to go back`" role="button" tabindex="0" data-step-from-was
              @click.prevent="emit('price', builtIn!)" @keydown.enter.prevent="emit('price', builtIn!)">{{ round(builtIn) }}</s>
          </label>
          <label :class="$style.chip" :title="`Text size on the ground. Size, sound, beam and map icon are ${name}'s for every section`">
            <i class="fas fa-text-height" aria-hidden="true" /> Size
            <input type="range" min="18" max="45" :value="look.fontSize ?? DEFAULT_FONT" :class="$style.range" :aria-label="`${name} size`" data-step-size
              @change="emit('look', { fontSize: Number(($event.target as HTMLInputElement).value) })">
            <b>{{ look.fontSize ?? DEFAULT_FONT }}</b>
          </label>
          <span v-if="!gold" :class="[$style.chip, $style.part, { [$style.off]: !look.sound, [$style.openChip]: menu === 'sound' }]">
            <button type="button" role="switch" :class="[$style.sw, { [$style.swOn]: !!look.sound }]" :aria-checked="!!look.sound" :aria-label="`${name} sound`" data-step-sound-on @click="switchPart('sound')"><i /></button>
            <button type="button" :class="$style.partBtn" :aria-expanded="menu === 'sound'" aria-label="Sound" data-step-sound @click="flip('sound')"><i class="fas fa-volume-up" aria-hidden="true" /> Sound <b>{{ look.sound ? soundLabel(look.sound.id) : 'none' }}</b><i class="fas fa-caret-down" :class="$style.car" aria-hidden="true" /></button>
          </span>
          <span :class="[$style.chip, $style.part, { [$style.off]: !look.effect, [$style.openChip]: menu === 'beam' }]">
            <button type="button" role="switch" :class="[$style.sw, { [$style.swOn]: !!look.effect }]" :aria-checked="!!look.effect" :aria-label="`${name} beam`" data-step-beam-on @click="switchPart('effect')"><i /></button>
            <button type="button" :class="$style.partBtn" :aria-expanded="menu === 'beam'" aria-label="Beam" data-step-beam @click="flip('beam')"><i class="fas fa-long-arrow-alt-up" aria-hidden="true" /> Beam <b>{{ look.effect ? `${look.effect.color.toLowerCase()}${look.effect.temp ? ', on drop' : ''}` : 'none' }}</b><i class="fas fa-caret-down" :class="$style.car" aria-hidden="true" /></button>
          </span>
          <span :class="[$style.chip, $style.part, { [$style.off]: !look.icon, [$style.openChip]: menu === 'icon' }]">
            <button type="button" role="switch" :class="[$style.sw, { [$style.swOn]: !!look.icon }]" :aria-checked="!!look.icon" :aria-label="`${name} map icon`" data-step-icon-on @click="switchPart('icon')"><i /></button>
            <button type="button" :class="$style.partBtn" :aria-expanded="menu === 'icon'" aria-label="Map icon" data-step-icon @click="flip('icon')"><i class="fas fa-map-marker-alt" aria-hidden="true" /> Map icon <b>{{ look.icon ? `${SIZE_WORD[look.icon.size] ?? ''}` : 'none' }}</b><span v-if="look.icon" :style="{ color: poeColour(look.icon.color) }">{{ shapeGlyph(look.icon.shape) }}</span><i class="fas fa-caret-down" :class="$style.car" aria-hidden="true" /></button>
          </span>
        </div>

        <div v-if="menu === 'sound' && !gold" :class="$style.menu" data-step-sound-menu>
          <div :class="$style.mrow">
            <select class="w-select" :value="look.sound?.id ?? ''" :class="$style.sel" style="flex: 1; min-width: 0;" aria-label="Alert sound"
              @change="setSound(($event.target as HTMLSelectElement).value, look.sound?.volume ?? 300)">
              <option value="">None</option>
              <optgroup label="NeverSink's sound pack (plays here)">
                <option v-for="o in NEVERSINK_SOUNDS" :key="o.file" :value="o.file">{{ o.label }}</option>
              </optgroup>
              <optgroup label="Game sounds">
                <option v-for="id in SOUND_IDS" :key="id" :value="id">{{ id }}{{ GAME_SOUND_NAMES[id] ? ` ${GAME_SOUND_NAMES[id]}` : '' }}</option>
                <option v-for="id in SH_SOUNDS" :key="id" :value="id">{{ id }}</option>
              </optgroup>
              <option v-if="look.sound && !known(look.sound.id)" :value="look.sound.id">{{ soundLabel(look.sound.id) }}</option>
            </select>
            <button v-if="look.sound" type="button" class="w-icon-btn" :title="canPreview(look.sound.id) ? 'Play' : 'This sound can\'t be played here'" :aria-label="`Play ${soundLabel(look.sound.id)}`" @click="play(look.sound!.id, look.sound!.volume)"><i class="fas fa-play" aria-hidden="true" /></button>
          </div>
          <div v-if="look.sound" :class="$style.mrow">
            <span :class="$style.ml">Volume</span>
            <input type="range" min="0" max="300" step="10" :value="look.sound.volume" :class="$style.range" style="flex: 1;" aria-label="Volume"
              @change="setSound(look.sound!.id, Number(($event.target as HTMLInputElement).value))">
            <b :class="$style.v">{{ look.sound.volume }}</b>
          </div>
        </div>

        <div v-if="menu === 'beam'" :class="$style.menu" data-step-beam-menu>
          <div v-if="ownCat && s !== 5" :class="$style.mrow">
            <span :class="$style.ml" :title="`${ownCatName}'s map icon and beam colour`">Colour</span>
            <button v-for="col in POE_COLOURS" :key="col" type="button" :class="[$style.o, $style.dotO, { [$style.sel2]: catLook.color === col }]" :style="{ color: poeColour(col) }" :title="col" :aria-label="`${col} beam`" @click="emit('catIcon', { color: col })">●</button>
          </div>
          <div v-else :class="$style.note">Colour: {{ s === 5 ? 'Tink is always red' : 'each section\'s own (its Look, or this step on a section\'s ruler)' }}</div>
          <div :class="$style.mrow">
            <WToggle :model-value="!!look.effect?.temp" :disabled="!look.effect" class="text-xs" title="A temporary beam shows for a few seconds when the item drops" @update:model-value="(v: boolean) => emit('look', { effect: { ...(look.effect ?? { color: 'White' }), temp: v } })">Only on drop</WToggle>
          </div>
        </div>

        <div v-if="menu === 'icon'" :class="$style.menu" data-step-icon-menu>
          <template v-if="ownCat && s !== 5">
            <div :class="$style.mrow">
              <span :class="$style.ml">Shape</span>
              <button v-for="sh in ICON_SHAPES" :key="sh" type="button" :class="[$style.o, { [$style.sel2]: catLook.shape === sh }]" :style="{ color: poeColour(catLook.color) }" :title="sh" :aria-label="`${sh} icon`" @click="emit('catIcon', { shape: sh })">{{ shapeGlyph(sh) }}</button>
            </div>
            <div :class="$style.mrow">
              <span :class="$style.ml">Colour</span>
              <button v-for="col in POE_COLOURS" :key="col" type="button" :class="[$style.o, $style.dotO, { [$style.sel2]: catLook.color === col }]" :style="{ color: poeColour(col) }" :title="col" :aria-label="`${col} icon`" @click="emit('catIcon', { color: col })">●</button>
            </div>
          </template>
          <div v-else :class="$style.note">Shape and colour: {{ s === 5 ? 'Tink is always red, in each section\'s shape' : 'each section\'s own (its Look, or this step on a section\'s ruler)' }}</div>
          <div :class="$style.mrow">
            <span :class="$style.ml">Size</span>
            <button v-for="z in ICON_STEPS" :key="z.v" type="button" :class="[$style.o, { [$style.sel2]: look.icon?.size === z.v }]" :title="`${z.word} map icon`" :aria-label="`${z.word} map icon`" :data-step-icon-size="z.k"
              @click="emit('look', { icon: { ...(look.icon ?? { color: 'White', shape: 'Circle' }), size: z.v } })">{{ z.k }}</button>
          </div>
        </div>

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
import { WToggle, toast } from '../ui'
import { tipZoom } from '../ui/popup-zoom'
import BiasSlider from './BiasSlider.vue'
import LabelPreview from './LabelPreview.vue'
import { ALL_CATEGORIES, CSTEP_NAMES, FAINT_UNTIL, catColour, currencyFullLook } from './currency-weights'
import type { CStep } from './currency-weights'
import type { CurrencySettings } from './currency-settings'
import { DEFAULT_FONT } from './edits'
import type { StylePatch } from './edits'
import { ICON_SHAPES, POE_COLOURS, SOUND_IDS, poeColour, shapeGlyph } from './colours'
import { useActiveFilter } from './active-filter'
import { GAME_SOUND_NAMES, NEVERSINK_SOUNDS, SH_SOUNDS, canPreview, installPackSounds, isPackSound, playSound, soundLabel } from './sounds'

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
  unit: 'c' | 'gold'
  on: boolean
  canToggle: boolean
  // A section's ruler: its price bias and its own icon colours.
  bias?: number
  ownCat?: boolean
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
  catIcon: [p: { shape?: string, color?: string }]
}>()

const name = computed(() => props.s === 0 ? 'Faint' : CSTEP_NAMES[props.s])
const faint = computed(() => props.c.faint)
const look = computed<StylePatch>(() => props.s === 0 ? props.faintLook : currencyFullLook(props.s, props.cat, props.c))
const own = computed(() => props.c.steps[String(props.s)])
const custom = computed(() => props.s !== 0 && !!own.value && Object.keys(own.value).length > 0)
const builtInLook = computed(() => currencyFullLook(props.s, props.cat, { ...props.c, steps: {} }))
const SIZE_WORD: Record<number, string> = { 0: 'L', 1: 'M', 2: 'S' }
const ICON_STEPS = [{ k: 'S', v: 2, word: 'Small' }, { k: 'M', v: 1, word: 'Medium' }, { k: 'L', v: 0, word: 'Large' }]
const builtInText = computed(() => {
  const b = builtInLook.value
  return `Built-in: size ${b.fontSize ?? DEFAULT_FONT}, sound ${b.sound ? `${soundLabel(b.sound.id)} ${b.sound.volume}` : 'none'}, beam ${b.effect ? (b.effect.temp ? 'on drop' : 'on') : 'none'}, map icon ${b.icon ? ['Large', 'Medium', 'Small'][b.icon.size] ?? '' : 'none'}`
})
const catLook = computed(() => catColour(props.cat, props.c))
const catArt = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.art ?? id
const FAINT_UNTILS = [1, FAINT_UNTIL, 1.55, 1.95, 2.45, 99].map(v => ({ v, label: v >= 99 ? 'always' : `×${v.toFixed(2)}` }))

// Two significant figures under 10, whole above (as on the ruler).
function round (v: number): number {
  if (props.unit === 'gold') return Math.max(1, Math.round(v))
  if (v >= 10) return Math.round(v)
  return Number(v.toPrecision(2))
}
const priceMoved = computed(() => props.price != null && props.builtIn != null && round(props.price) !== round(props.builtIn))
function typed (el: HTMLInputElement) {
  const n = Number(el.value)
  if (props.price != null) el.value = String(round(props.price))
  if (el.value.trim() && Number.isFinite(n) && n > 0 && props.price != null && n !== round(props.price)) emit('price', n)
}

// One small menu at a time under the chips.
const menu = ref<'sound' | 'beam' | 'icon' | 'bias' | null>(null)
const flip = (m: NonNullable<typeof menu.value>) => { menu.value = menu.value === m ? null : m; nextTick(place) }

// A part switched off comes back as it was; else as built-in; else a default.
type Part = 'sound' | 'effect' | 'icon'
const before: Partial<Pick<StylePatch, Part>> = {}
watch(() => [look.value.sound, look.value.effect, look.value.icon] as const, ([sound, effect, icon]) => {
  if (sound) before.sound = sound
  if (effect) before.effect = effect
  if (icon) before.icon = icon
}, { immediate: true })
const PART_DEFAULTS: Required<Pick<StylePatch, Part>> = { sound: { id: '2', volume: 300 }, effect: { color: 'White', temp: false }, icon: { size: 1, color: 'White', shape: 'Circle' } }
function switchPart (k: Part) {
  if (look.value[k]) { emit('look', { [k]: null } as StylePatch); return }
  const v = before[k] ?? builtInLook.value[k] ?? PART_DEFAULTS[k]
  if (k === 'sound') setSound((v as NonNullable<StylePatch['sound']>).id, (v as NonNullable<StylePatch['sound']>).volume)
  else emit('look', { [k]: { ...v } } as StylePatch)
}

// Sounds, as the full look editor does them.
const active = useActiveFilter()
const dir = computed(() => active.value?.config.folder ?? '')
const known = (id: string) => SOUND_IDS.includes(id) || (SH_SOUNDS as readonly string[]).includes(id) || isPackSound(id)
async function play (id: string, volume: number) {
  if (!canPreview(id)) { toast(`${soundLabel(id)} can't be played here`); return }
  const failed = await playSound(id, volume, dir.value)
  if (failed) toast(failed)
}
function setSound (id: string, volume: number) {
  emit('look', { sound: id ? { id, volume } : null })
  if (!id || !canPreview(id)) return
  play(id, volume)
  // The game plays pack sounds from the filter folder: put it there now.
  if (isPackSound(id)) installPackSounds([id], dir.value).catch(() => toast('Couldn\'t copy the sound into your filter folder'))
}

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
  if (menu.value) { menu.value = null; nextTick(place); return }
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
onMounted(() => {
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
  document.removeEventListener('mousedown', onDoc, true)
  document.removeEventListener('focusin', onFocus, true)
  document.removeEventListener('keydown', onKey, true)
  window.removeEventListener('scroll', onScroll, true)
  window.removeEventListener('resize', place)
})
// Another step on the same ruler: move under it.
watch(() => [props.anchor, props.s], () => nextTick(place))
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
button.chip:hover, .part:hover, .openChip { border-color: var(--w-frame, #6a5530); }
.chip b { font-weight: 400; color: var(--w-gold-hi, #e6c98a); }
.gold { border-color: var(--w-gold, #c8a45c); color: var(--w-gold-hi, #e6c98a); }
.off, .off b { color: var(--w-faint); }
.part { padding: 0 4px 0 5px; }
.partBtn { display: inline-flex; align-items: center; gap: 5px; background: none; border: 0; padding: 2px 2px; color: inherit; font: inherit; cursor: pointer; }
.car { opacity: .6; }
.from { cursor: default; }
.num { width: 4em; background: #000; border: 1px solid var(--w-line); border-radius: 2px; color: var(--w-gold-hi, #e6c98a); font: inherit; text-align: right; padding: 0 3px; font-variant-numeric: tabular-nums; }
.numMoved { border-color: var(--w-gold, #c8a45c); color: #ffe196; }
.was { color: var(--w-faint); cursor: pointer; }
.was:hover { color: var(--w-fg); }
.range { width: 70px; accent-color: #b5622d; }
.sel { background: #000; color: var(--w-fg); border: 1px solid var(--w-line); font: inherit; font-size: var(--w-fs-xs); }
.sw { position: relative; flex: none; width: 22px; height: 12px; padding: 0; border: 1px solid var(--w-line); background: #000; border-radius: 2px; cursor: pointer; }
.sw i { position: absolute; top: 1px; left: 1px; width: 8px; height: 8px; background: #555; transition: left .1s; }
.swOn { border-color: var(--w-gold, #c8a45c); }
.swOn i { left: 11px; background: var(--w-gold-hi, #e6c98a); }
.sw:focus-visible { outline: 1px solid var(--w-gold-hi, #e6c98a); }
.swWord { font-size: var(--w-fs-xs); color: var(--w-dim); min-width: 1.8em; }
.menu { display: flex; flex-direction: column; gap: 6px; padding: 6px; background: #100c08; border: 1px solid var(--w-frame, #b08a4a); border-radius: var(--w-r-sm); }
.mrow { display: flex; gap: 4px; flex-wrap: wrap; align-items: center; }
.ml { color: var(--w-dim); width: 3.4em; font-size: var(--w-fs-xs); }
.v { font-weight: 400; color: var(--w-gold-hi, #e6c98a); font-size: var(--w-fs-xs); min-width: 2.2em; text-align: right; }
.o { min-width: 20px; height: 20px; padding: 0 5px; border: 1px solid var(--w-line); background: none; color: var(--w-fg); font-size: var(--w-fs-xs); cursor: pointer; border-radius: 2px; }
.dotO { font-size: var(--w-fs-md); line-height: 1; padding: 0 2px; }
.sel2 { border-color: var(--w-gold, #c8a45c); color: var(--w-gold-hi, #e6c98a); box-shadow: 0 0 0 1px var(--w-gold, #c8a45c) inset; }
.note { color: var(--w-faint); font-size: var(--w-fs-xs); }
.samples { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; padding-top: 6px; border-top: 1px solid var(--w-line); }
</style>
