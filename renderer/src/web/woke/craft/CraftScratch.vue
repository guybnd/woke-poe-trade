<template>
  <!-- Craft from scratch (Guy, 16 Dec): no hovered item; pick a type, a base and an item level. -->
  <div :class="$style.start" data-craft-scratch>
    <b :class="$style.head">Craft from scratch</b>
    <div class="w-dim" :class="$style.small">1. Type</div>
    <div :class="$style.types" data-no-item-tip="types of item (Gloves, Rings), not one item: the bases under them have tooltips">
      <button
        v-for="t in types" :key="t.category"
        :class="[$style.type, { [$style.on]: t.category === type }]"
        :data-craft-scratch-type="t.category"
        @click="type = t.category; base = null">
        <WIcon :item="iconOf(t.category)" size="sm" fallback="fas fa-cube" title="" />
        <span class="w-trunc">{{ t.category }}</span>
      </button>
    </div>
    <div class="w-dim" :class="$style.small">2. Base</div>
    <CraftBasePick :bases="typeBases" :model-value="base?.name" @pick="b => base = b" />
    <div :class="$style.level">
      <span class="w-dim" :class="$style.small">3. Item level</span>
      <input v-model.number="level" class="w-input" :class="$style.num" type="number" min="1" max="100" data-craft-scratch-ilvl>
      <button v-for="n in QUICK" :key="n" class="w-chip" :class="{ on: n === level }" @click="level = n">{{ n }}</button>
    </div>
    <div>
      <button class="w-btn w-btn--primary" :disabled="!base" data-craft-scratch-go @click="base && emit('start', base, clamp(level))">
        {{ base ? `Start: a white ${base.name}, item level ${clamp(level)}` : 'Pick a base' }}
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { WIcon } from '../ui'
import CraftBasePick from './CraftBasePick.vue'
import { craftTypes, type CraftBase } from './setup'

const props = defineProps<{ bases: CraftBase[], lastBase: string | null, lastLevel: number | null }>()
const emit = defineEmits<{ start: [CraftBase, number] }>()

const QUICK = [68, 75, 82, 86]
const types = computed(() => craftTypes(props.bases))
// The last base and item level used, else the first type at 82.
const last = props.bases.find(b => b.name === props.lastBase) ?? null
const type = ref(last?.category ?? types.value[0]?.category ?? '')
const base = ref<CraftBase | null>(last)
const level = ref(props.lastLevel ?? 82)
const typeBases = computed(() => props.bases.filter(b => b.category === type.value))
const iconOf = (category: string) => props.bases.find(b => b.category === category)?.name ?? ''
const clamp = (n: number) => Math.max(1, Math.min(100, Math.round(Number(n)) || 1))
</script>

<style module>
.start { display: flex; flex-direction: column; gap: var(--w-s2); width: min(44rem, 100%); margin: var(--w-s3) auto 0; padding: var(--w-s3); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); text-align: left; }
.head { font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-gold, #d9b25a); }
.small { font-size: var(--w-fs-sm); }
.types { display: grid; grid-template-columns: repeat(auto-fill, minmax(9.5rem, 1fr)); gap: 3px; }
.type { display: flex; align-items: center; gap: var(--w-s1); padding: 3px var(--w-s2); border: 1px solid var(--w-border); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); text-align: left; min-width: 0; }
.type:hover { border-color: var(--w-frame-hi, var(--w-accent)); }
.type.on { border-color: var(--w-accent); color: var(--w-gold, #d9b25a); background: var(--w-chip-on, rgba(217, 178, 90, 0.12)); }
.level { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; }
.num { width: 4rem; text-align: center; }
</style>
