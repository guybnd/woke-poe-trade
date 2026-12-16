<template>
  <!-- PoE 2's exceptional uniques (Guy 2026-12-16): each kind's multiplier on
       the priciest unique of its base, one box each. -->
  <div :class="$style.card" data-loot-exceptional data-goto-spot="exceptional-uniques">
    <span :class="$style.headLine"><b :class="$style.head" title="Exceptional uniques: price multipliers">Exceptional uniques</b><WInfo :text="HELP" /></span>
    <div :class="$style.grid">
      <span v-for="k in KINDS" :key="k.id" :class="$style.row" :data-loot-exceptional-row="k.id">
        <span :class="$style.label">{{ k.name }}</span>
        <span :class="$style.x">×</span><ClickNum :value="multOf(k.id)" :label="`${k.name}: multiplier`" :min="EXCEPTIONAL_MIN" :step="1"
          :title="`${k.name}: times its base's price (built-in ×${k.dflt})`" @set="n => setMult(k.id, n)" />
        <button v-if="c.exceptional?.[k.id] != null" type="button" class="w-icon-btn" :aria-label="`${k.name} back to ×${k.dflt}`" :title="`Back to ×${k.dflt}`" data-loot-exceptional-undo @click="setMult(k.id, null)"><i class="fas fa-undo" aria-hidden="true" /></button>
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import ClickNum from './ClickNum.vue'
import { WInfo } from '../ui'
import { EXCEPTIONAL_MAX, EXCEPTIONAL_MIN } from './currency-settings'
import type { CurrencySettings, ExceptionalId } from './currency-settings'
import { EXCEPTIONAL_KINDS } from './currency-weights'

const props = defineProps<{ c: CurrencySettings }>()

const NAMES: Record<ExceptionalId, string> = { twice: 'Twice corrupted', socket: 'Extra socket', q28: 'Quality 28%+', q25: 'Quality 25%+', q23: 'Quality 23%+', q21: 'Quality 21%+' }
const KINDS = EXCEPTIONAL_KINDS.map(k => ({ id: k.id, name: NAMES[k.id], dflt: k.mult }))
const HELP = `An exceptional unique counts as the priciest unique on its base times its multiplier.
- Exceptional: twice corrupted, a socket more than its class rolls, or over 20% quality.
- Shows at least Small up to Uber strict; at Uber plus the multiplied price decides.
- Off sections and steps on this page don't hide it.
- An item of two kinds gets the bigger multiplier.`

const c = computed(() => props.c)
const multOf = (id: ExceptionalId) => c.value.exceptional?.[id] ?? KINDS.find(k => k.id === id)!.dflt
function setMult (id: ExceptionalId, n: number | null) {
  const next = { ...c.value.exceptional }
  const dflt = KINDS.find(k => k.id === id)!.dflt
  if (n == null || Math.round(n * 100) / 100 === dflt) delete next[id]
  else next[id] = Math.min(EXCEPTIONAL_MAX, Math.max(EXCEPTIONAL_MIN, Math.round(n * 100) / 100))
  // The Loot settings save on change, as everywhere on this page.
  if (Object.keys(next).length) c.value.exceptional = next
  else delete c.value.exceptional
}
</script>

<style module>
.card { display: flex; flex-direction: column; gap: 4px; padding: 4px 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); font-size: var(--w-fs-sm); }
.headLine { display: flex; align-items: center; gap: 6px; }
.head { color: #af6025; }
.grid { display: grid; grid-template-columns: repeat(3, max-content); gap: 4px 18px; }
.row { display: flex; align-items: center; gap: 3px; white-space: nowrap; }
.label { color: var(--w-text-dim, inherit); }
.x { color: var(--w-faint); }
</style>
