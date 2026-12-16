<template>
  <!-- The item's own controls (Guy, 16 Dec): type, base, item level, rarity, back to white. -->
  <div :class="$style.strip" data-craft-setup>
    <!-- Two rows on purpose: what the item is, then its level and Back to white. -->
    <div :class="$style.row">
    <span :class="$style.lab">Item</span>
    <select class="w-input" :class="$style.type" :value="type" title="Type of item" data-no-item-tip="a type of item, not one item" data-craft-type @click.stop @change="pickType(($event.target as HTMLSelectElement).value)">
      <option v-for="t in types" :key="t.category" :value="t.category">{{ t.category }}</option>
    </select>
    <span :class="$style.pop">
      <button class="w-btn" :class="$style.baseBtn" :title="`Base: ${item.base}`" data-craft-base-open @click.stop="open = !open">
        <WIcon :item="item.base" size="sm" fallback="fas fa-cube" title="" /><span class="w-trunc" data-no-item-tip="the item's own base, its card shows the item">{{ item.base }}</span><i class="fas fa-caret-down" />
      </button>
      <div v-if="open" :class="$style.menu" data-craft-base-menu @click.stop>
        <CraftBasePick :bases="typeBases" :model-value="item.base" focus @pick="b => { open = false; emit('base', b) }" />
      </div>
    </span>
    <span :class="$style.rarity">
      <button v-for="r in RARITIES" :key="r" class="w-btn" :class="[$style[r], { [$style.rOn]: item.rarity === r }]" :disabled="item.rarity === 'unique' || item.corrupted" :aria-pressed="item.rarity === r" :data-craft-rarity="r" @click="emit('rarity', r)">{{ r[0].toUpperCase() + r.slice(1) }}</button>
    </span>
    </div>
    <div :class="$style.row">
    <span :class="$style.lab">Item level</span>
    <input class="w-input" :class="$style.num" type="number" min="1" :max="MAX_LEVEL" :value="shown" title="Type a level, or scroll over it (Shift: 5 at a time)" data-craft-ilvl @change="level(($event.target as HTMLInputElement).value)" @wheel.prevent="wheel">
    <input type="range" min="1" :max="MAX_LEVEL" :value="shown" :class="$style.range" title="Drag or scroll (Shift: 5 at a time)" data-craft-ilvl-range @input="slide(($event.target as HTMLInputElement).value)" @wheel.prevent="wheel">
    <span :class="$style.quick">
      <button v-for="n in QUICK" :key="n" class="w-chip" :class="{ on: n === shown }" :data-craft-ilvl-set="n" @click="level(n)">{{ n }}</button>
    </span>
    <button class="w-btn" :disabled="item.corrupted || item.rarity === 'unique' || (item.rarity === 'normal' && !item.mods.some(m => !m.fractured))" title="Takes every mod off but fractured ones, as an Orb of Scouring" data-craft-white @click="emit('white')">Back to white</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { WIcon } from '../ui'
import CraftBasePick from './CraftBasePick.vue'
import { craftTypes, type CraftBase } from './setup'
import type { CraftItem, Rarity } from './item'

const props = defineProps<{ item: CraftItem, bases: CraftBase[] }>()
const emit = defineEmits<{ base: [CraftBase], level: [number], rarity: [Rarity], white: [] }>()

const MAX_LEVEL = 100
const QUICK = [68, 75, 82, 84, 86]
const RARITIES: Rarity[] = ['normal', 'magic', 'rare']

const open = ref(false)
const types = computed(() => craftTypes(props.bases))
const own = computed(() => props.bases.find(b => b.name === props.item.base))
const chosen = ref<string | null>(null)
const type = computed(() => chosen.value ?? own.value?.category ?? '')
const typeBases = computed(() => props.bases.filter(b => b.category === type.value))
function pickType (t: string) {
  chosen.value = t
  open.value = true
}
function level (v: string | number) {
  clearTimeout(rest)
  live.value = null
  const n = clamp(v)
  if (n !== props.item.itemLevel) emit('level', n)
}
// Dragging or scrolling moves the number at once; the mod lists follow
// once it rests a moment (working them out on every tick is slow).
const live = ref<number | null>(null)
const shown = computed(() => live.value ?? props.item.itemLevel)
let rest: ReturnType<typeof setTimeout> | undefined
const clamp = (v: string | number) => Math.max(1, Math.min(MAX_LEVEL, Math.round(Number(v)) || 1))
function slide (v: string | number) {
  live.value = clamp(v)
  clearTimeout(rest)
  rest = setTimeout(() => { const n = live.value; live.value = null; if (n != null) level(n) }, 400)
}
// The wheel over the box or the slider: up raises it, Shift steps by 5.
function wheel (e: WheelEvent) {
  if (!e.deltaY) return
  slide(shown.value + (e.deltaY < 0 ? 1 : -1) * (e.shiftKey ? 5 : 1))
}
const close = () => { open.value = false; chosen.value = null }
onMounted(() => window.addEventListener('click', close))
onBeforeUnmount(() => { window.removeEventListener('click', close); clearTimeout(rest) })
</script>

<style module>
.strip { display: flex; flex-direction: column; gap: var(--w-s1); padding: var(--w-s1) var(--w-s2); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); }
.row { display: flex; align-items: center; gap: var(--w-s2); min-width: 0; }
.lab { font-family: var(--w-head); color: var(--w-text-dim); font-size: var(--w-fs-sm); white-space: nowrap; }
.type { width: 11rem; flex: none; }
.pop { position: relative; }
.baseBtn { display: inline-flex; align-items: center; gap: var(--w-s1); max-width: 16rem; }
.menu { position: absolute; z-index: 20; top: calc(100% + 4px); left: 0; width: 24rem; padding: var(--w-s2); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: var(--w-surface, #15120d); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.6); }
.num { width: 4rem; text-align: center; }
.range { flex: 0 1 7rem; min-width: 3rem; accent-color: var(--w-accent); }
.quick { display: inline-flex; gap: 2px; }
.rarity { display: inline-flex; gap: 2px; }
.normal.rOn { color: var(--w-rarity-normal, #c8c8c8); border-color: currentColor; }
.magic.rOn { color: var(--w-rarity-magic, #8888ff); border-color: currentColor; }
.rare.rOn { color: var(--w-rarity-rare, #ffff77); border-color: currentColor; }
</style>
