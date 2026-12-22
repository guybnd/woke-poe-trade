<template>
  <!-- One item, set by hand (Guy's layout A, 2026-11-30): its settings as one
       strip of icon chips, the words in their hovers; then, on a unique base,
       the same Can be list as the Alt+F card. -->
  <div :class="$style.ed" data-currency-editor>
    <div :class="$style.line">
      <template v-if="!slim">
      <span :class="$style.lab" :title="`${it.name}: its step. By price estimate, or a step you pick.`"><i class="fas fa-signal" aria-hidden="true" />
        <StateChip :model-value="edit.step == null ? 'auto' : String(edit.step)" :options="stepOptions" :title="`${it.name}: step`" dflt="auto" @update:model-value="setStep" /></span>
      <label :class="$style.lab" :title="priceTip"><i class="fas fa-coins" aria-hidden="true" />
        <input :value="edit.price == null ? '' : shownText(edit.price)" type="number" min="0" step="any" :placeholder="basePrice > 0 ? shownText(basePrice) : '–'" :class="[$style.numIn, { [$style.moved]: edit.price != null }]"
          :aria-label="`Your price for ${it.name}, in ${lootUnitName(edit.price ?? basePrice, it.name)}`" @change="setPrice($event.target as HTMLInputElement)"><span :class="$style.unit">{{ priceUnit }}</span></label>
      <span :class="[$style.lab, { [$style.on]: bias !== 100 }]" :title="`Price bias: ${bias}%${bias === 100 ? ', none' : ''}. Drag the needle on its Alt+F card to move it. Prices below are shown after it.`" data-currency-editor-bias>
        <i class="fas fa-tachometer-alt" aria-hidden="true" />{{ bias }}%
        <button v-if="bias !== 100" type="button" :class="$style.mini" :aria-label="`Reset ${it.name}'s bias`" title="Reset the bias to 100%" @click="put({ mult: undefined })"><i class="fas fa-undo" aria-hidden="true" /></button>
      </span>
      </template>
      <label :class="$style.lab" :title="`A stack of this many or more always shows, at least Small (full stack ${it.full.toLocaleString()})`"><i class="fas fa-layer-group" aria-hidden="true" />
        <input :value="edit.supply ?? ''" type="number" min="1" :max="it.full" placeholder="–" :class="[$style.numIn, $style.short, { [$style.moved]: edit.supply != null }]"
          :aria-label="`Always show ${it.name} from this stack size`" @change="setSupply($event.target as HTMLInputElement)"><span :class="$style.unit">of {{ it.full.toLocaleString() }}</span></label>
      <span :class="$style.lab" :title="`${it.name}: its look. Its step's, or Custom: your own colours, sound, beam and map icon.`"><i class="fas fa-palette" aria-hidden="true" />
        <StateChip :model-value="edit.look ? 'own' : 'step'" :options="LOOKS" :title="`${it.name}: look`" dflt="step" @update:model-value="v => v === 'own' ? setLook(edit.look ?? {}) : setLook(undefined)" /></span>
      <span class="flex-1" />
      <button v-if="slim" type="button" class="w-icon-btn" :disabled="edit.look == null && (edit.supply == null || edit.supply === 1)" title="Clears your stack and look" aria-label="Clear your stack and look"
        @click="clearSlim"><i class="fas fa-undo" aria-hidden="true" /></button>
      <button v-else type="button" class="w-icon-btn" :disabled="!Object.keys(edit).length" title="Let the price decide again: clears your step, price, bias, stack and look" aria-label="Let the price decide again"
        @click="emit('change', null)"><i class="fas fa-undo" aria-hidden="true" /></button>
    </div>
    <CanBeList v-if="!noAvg && canBe.length" :rows="canBe" data-loot-avg-uniques @not-avg="n => emit('notAvg', n)" @boss-in="n => emit('bossIn', n)" />
    <StyleEditor v-if="edit.look" look-only :look="{ ...stepLook, ...edit.look }" visibility="Show" :preview-text="it.name" @patch="p => setLook({ ...edit.look, ...p })" />
  </div>
</template>

<script setup lang="ts">
import { lootFromShown, lootIn, lootUnit, lootUnitName } from './loot-game'
import { LOOT_STEP_CSS } from './step-css'
import { computed } from 'vue'
import StateChip from './StateChip.vue'
import StyleEditor from './StyleEditor.vue'
import CanBeList from './CanBeList.vue'
import { canBeRows } from './can-be'
import type { StylePatch } from './edits'
import { CSTEP_NAMES } from './currency-weights'
import type { CStep, CurrencyItem, ItemEdit } from './currency-weights'

const props = defineProps<{
  it: CurrencyItem
  edit: ItemEdit
  // The step one of it gets now, for the own look to start from.
  step: CStep
  // poe.ninja's (or the guessed) price, before any of yours.
  basePrice: number
  // How its step and category look, for the own look to start from.
  baseLook: StylePatch
  // The Alt+F card lists the uniques itself.
  noAvg?: boolean
  // The Alt+F card sets the step (Always show at) and the price itself.
  slim?: boolean
  // The step a worth gets, for the Can be list's Step column.
  stepAt?: (chaos: number) => CStep
}>()
const emit = defineEmits<{ change: [edit: ItemEdit | null], notAvg: [name: string], bossIn: [name: string] }>()
const bias = computed(() => Math.round((props.edit.mult ?? 1) * 100))
const priceTip = computed(() => `Price: ${props.edit.price != null ? `yours, in place of ${source.value}` : source.value}. Type your own to replace it for this item.`)
// The same list as the Alt+F card (can-be.ts), its prices after the bias.
const canBe = computed(() => props.it.uniques ? canBeRows(props.it.uniques, props.it.chaos, props.edit.mult ?? 1, props.stepAt ?? (() => props.step)) : [])

// The Loot tab's step colours.
const STEP_CSS = LOOT_STEP_CSS
const stepOptions = [
  { value: 'auto', label: 'By price estimate', desc: 'Its price × stack picks the step.', dot: 'var(--w-gold)' },
  ...CSTEP_NAMES.map((n, i) => ({ value: String(i), label: n, desc: i === 0 ? 'Never shows in maps.' : `Always looks ${n}, whatever the price.`, dot: STEP_CSS[i], hollow: i === 0 }))
]
const LOOKS = [
  { value: 'step', label: 'Its step', desc: 'Looks like the rest of its step.', dot: 'var(--w-gold)' },
  { value: 'own', label: 'Custom look', desc: 'Your colours, sound, beam and map icon, on top of its step.', dot: 'var(--w-gold-hi)', glow: true }
]
const source = computed(() => props.it.none ? 'no price' : props.it.why ? props.it.why.toLowerCase() : props.it.est ? 'a guess' : 'poe.ninja')
const stepLook = computed<StylePatch>(() => props.baseLook)

function put (patch: Partial<ItemEdit>) {
  const next = Object.fromEntries(Object.entries({ ...props.edit, ...patch }).filter(([, v]) => v !== undefined)) as ItemEdit
  emit('change', Object.keys(next).length ? next : null)
}
function setStep (v: string) { put({ step: v === 'auto' ? undefined : Number(v) as CStep }) }
// Each writes back to the field, so a refused number doesn't stay typed.
// Typed in the player's unit, kept in loot units (loot-game.ts).
// PoE 2 with Chaos picked: exalts under 1c; the box keeps one unit for both.
const priceUnit = computed(() => lootUnit(props.edit.price ?? props.basePrice, props.it.name))
function shownText (v: number): string {
  const n = lootIn(v, priceUnit.value)
  return String(n >= 10 ? Math.round(n) : Number(n.toPrecision(2)))
}
function setPrice (el: HTMLInputElement) {
  const n = Number(el.value)
  const price = el.value.trim() && Number.isFinite(n) && n > 0 ? Math.min(lootFromShown(n, priceUnit.value), 1e7) : undefined
  put({ price })
  el.value = price == null ? '' : shownText(price)
}
function setSupply (el: HTMLInputElement) {
  const n = Math.round(Number(el.value))
  const supply = el.value.trim() && Number.isFinite(n) && n >= 1 ? Math.min(n, 100_000) : undefined
  put({ supply })
  el.value = supply == null ? '' : String(supply)
}
function setLook (look: StylePatch | undefined) { put({ look }) }
// Always show is a stack of 1: clearing the stack leaves it alone.
function clearSlim () { put({ look: undefined, supply: props.edit.supply === 1 ? 1 : undefined }) }
</script>

<style module>
.ed {
  margin: 2px 0 6px 26px;
  padding: 4px 8px;
  border-left: 2px solid var(--w-line);
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.line { display: flex; align-items: center; gap: 4px 12px; flex-wrap: wrap; font-size: var(--w-fs-sm); }
.lab { display: inline-flex; align-items: center; gap: 4px; color: var(--w-dim); font-size: var(--w-fs-xs); }
.unit { color: var(--w-faint); }
.numIn {
  width: 4.2em;
  background: none;
  border: 1px solid transparent;
  border-bottom-color: var(--w-line);
  border-radius: var(--w-r-sm);
  color: var(--w-fg);
  padding: 0 3px;
  text-align: right;
  font-variant-numeric: tabular-nums;
}
.numIn:hover, .numIn:focus { border-color: var(--w-line); background: var(--w-panel-2); }
.short { width: 3.2em; }
.moved { border-color: var(--w-frame); }
.on { color: var(--w-fg); }
.mini { background: none; border: 0; padding: 0 2px; color: var(--w-dim); cursor: pointer; font-size: var(--w-fs-xs); }
.mini:hover { color: var(--w-fg); }
.lab > i { width: 1em; text-align: center; color: var(--w-faint); }
</style>
