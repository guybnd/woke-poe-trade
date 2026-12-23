<template>
  <!-- The item's own controls in one strip (Guy, 17 Dec, polish picks): type and
       base, rarity as three words, item level on a ticked slider, quality, reset. -->
  <div :class="$style.strip" data-craft-setup data-layout-ok="the setup strip folds its groups (item, rarity, level, quality) onto a second line in a narrow window, by design">
    <CraftItemPick v-if="item.rarity !== 'unique'" :game="game" :bases="bases" :base="item.base" @pick="b => emit('base', b)" />
    <span v-else :class="$style.lab">Make it</span>
    <!-- Rarity (pick B): three plain words, the item's own lit in its colour. -->
    <span :class="$style.rarity" role="group" aria-label="Rarity">
      <button
        v-for="r in RARITIES" :key="r"
        :class="[$style.rword, $style[r], { [$style.rOn]: item.rarity === r }]"
        :disabled="!canReset || (r === 'rare' && magicOnly(item.kind))"
        :title="resetTitle(r)"
        :aria-pressed="item.rarity === r"
        :data-craft-rarity="r"
        @click="emit('rarity', r)">{{ r[0].toUpperCase() + r.slice(1) }}</button>
    </span>
    <template v-if="item.rarity !== 'unique'">
    <span :class="$style.dot">·</span>
    <span :class="$style.lab">ilvl</span>
    <input class="w-input" :class="$style.num" type="number" min="1" :max="MAX_LEVEL" :value="shown" title="Type a level, or scroll over it (Shift: 5 at a time)" data-craft-ilvl @change="level(($event.target as HTMLInputElement).value)" @wheel.prevent="wheel">
    <!-- The slider with the levels where tiers open as ticks under it (pick A). -->
    <span :class="$style.slider">
      <input type="range" :min="lo" :max="hi" :value="shown" :class="$style.range" title="Drag or scroll (Shift: 5 at a time)" data-craft-ilvl-range @input="slide(($event.target as HTMLInputElement).value)" @wheel.prevent="wheel">
      <span :class="$style.ticks">
        <button
          v-for="t in ticks" :key="t.n"
          :class="[$style.tick, { [$style.tickOn]: t.n === shown, [$style.tickHit]: t.n <= shown }]"
          :style="{ left: t.left }"
          :title="t.title"
          :data-craft-ilvl-set="t.n"
          @click="level(t.n)">{{ t.n }}</button>
      </span>
    </span>
    <template v-if="hasQuality">
      <span :class="$style.dot">·</span>
      <label :class="$style.lab" for="craft-quality">Q</label>
      <span :class="$style.q">
        <input id="craft-quality" class="w-input" :class="$style.qnum" type="number" min="0" :max="MAX_Q" :value="item.quality" title="Quality: type it, or scroll over it" data-craft-quality-input @change="quality(($event.target as HTMLInputElement).value)" @wheel.prevent="qWheel">
        <span :class="$style.pc">%</span>
      </span>
      <button v-for="n in [0, 20]" :key="n" class="w-chip" :class="{ on: item.quality === n }" :data-craft-quality-set="n" @click="quality(n)">{{ n }}</button>
    </template>
    </template>
    <button class="w-btn" :class="$style.reset" :disabled="!item.corrupted" title="As it was before it was corrupted. A copied item: its corruption's own lines come off" data-craft-uncorrupt @click="emit('uncorrupt')">Uncorrupt</button>
    <button class="w-icon-btn" :disabled="!canReset || (item.rarity === 'normal' && !item.corrupted && !item.mods.some(m => !m.fractured))" title="Back to white: takes every mod off but fractured ones, and any corruption" aria-label="Back to white" data-craft-white @click="emit('white')"><i class="fas fa-eraser" /></button>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import CraftItemPick from './CraftItemPick.vue'
import { magicOnly } from './engine'
import type { CraftBase } from './setup'
import type { CraftItem, Rarity } from './item'
import type { CraftGame } from './pool'

const props = defineProps<{
  game: CraftGame
  item: CraftItem
  bases: CraftBase[]
  // Weapons and armour: quality changes the card's numbers, so it shows.
  hasQuality?: boolean
  // The tiers that open above one item level up to another, for a tick's tooltip.
  // Its white base is known: any rarity can be set, from a unique too.
  canReset: boolean
  opens?: (lo: number, hi: number) => Array<{ tier: number, text: string }>
}>()
const emit = defineEmits<{ base: [CraftBase], level: [number], rarity: [Rarity], white: [], uncorrupt: [], quality: [number] }>()

const MAX_LEVEL = 100
const MAX_Q = 30
const QUICK = [68, 75, 82, 84, 86]
const RARITIES: Rarity[] = ['normal', 'magic', 'rare']

// From anything (Guy, 24 Dec): what a click changes besides the rarity, on hover.
function resetTitle (r: Rarity) {
  const i = props.item
  if (r === i.rarity) return undefined
  if (!props.canReset) return `Craft has no mod list for ${i.base}`
  if (r === 'rare' && magicOnly(i.kind)) return 'It can only be Normal or Magic'
  const name = r[0].toUpperCase() + r.slice(1)
  if (i.rarity === 'unique') return `Its base as a ${name} item, with no mods`
  return i.corrupted ? `Make it ${name}, uncorrupted` : undefined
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
// The slider spans the levels that matter for crafting, so the ticks (82, 84,
// 86) stay apart; the box takes any level, and the slider widens to reach it.
// From 60: the levels that matter for crafting (68 to 86) get room for their labels.
const lo = computed(() => Math.min(60, shown.value))
const hi = computed(() => Math.max(88, shown.value))
const ticks = computed(() => QUICK.map((n, i) => {
  const from = i ? QUICK[i - 1] : 0
  const open = props.opens?.(from, n) ?? []
  const list = open.slice(0, 8).map(m => `T${m.tier} ${m.text.replace(/\n/g, ' / ')}`)
  return {
    n,
    left: `${((n - lo.value) / (hi.value - lo.value)) * 100}%`,
    title: `Item level ${n}${open.length ? `: ${open.length} tier${open.length === 1 ? '' : 's'} open above ${from}\n${list.join('\n')}${open.length > 8 ? `\n…${open.length - 8} more` : ''}` : ''}`
  }
}))
function quality (v: string | number) {
  const n = Math.max(0, Math.min(MAX_Q, Math.round(Number(v)) || 0))
  if (n !== props.item.quality) emit('quality', n)
}
function qWheel (e: WheelEvent) {
  if (!e.deltaY) return
  quality(props.item.quality + (e.deltaY < 0 ? 1 : -1))
}
// Another item (undo, a new press, a new base) drops a slide still resting:
// its level was for the item before.
watch(() => props.item, () => { clearTimeout(rest); live.value = null })
onBeforeUnmount(() => clearTimeout(rest))
</script>

<style module>
.strip { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: var(--w-s1) var(--w-s2); padding: var(--w-s1) var(--w-s2); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); }
.lab { font-family: var(--w-caps-face, var(--w-head)); text-transform: var(--w-caps-case); color: var(--w-text-dim); font-size: var(--w-fs-sm); white-space: nowrap; }
.dot { color: var(--w-text-faint, #6a6256); }
.num { width: 3.6rem; text-align: center; }
.rarity { display: inline-flex; gap: var(--w-s2); padding: 0 var(--w-s1); }
.rword { font-family: var(--w-caps-face, var(--w-head)); text-transform: var(--w-caps-case); font-size: var(--w-fs-md); color: var(--w-text-faint, #6a6256); padding: 0 1px 1px; border-bottom: 2px solid transparent; background: none; }
.rword:hover:not(:disabled) { color: var(--w-text-dim); }
.rword:disabled { cursor: default; }
.normal.rOn { color: var(--w-rarity-normal, #c8c8c8); border-bottom-color: currentColor; }
.magic.rOn { color: var(--w-rarity-magic, #8888ff); border-bottom-color: currentColor; }
.rare.rOn { color: var(--w-rarity-rare, #ffff77); border-bottom-color: currentColor; }
.slider { position: relative; display: inline-flex; flex-direction: column; width: 16rem; padding-bottom: 14px; }
.range { width: 100%; margin: 0; accent-color: var(--w-accent); }
.ticks { position: absolute; left: 7px; right: 7px; bottom: 0; height: 14px; }
.tick { position: absolute; top: 0; transform: translateX(-50%); padding: 0 1px; font-family: var(--w-num-face, inherit); font-size: calc(11px * var(--w-text-scale, 1)); line-height: calc(14px * var(--w-text-scale, 1)); color: var(--w-text-faint, #6a6256); background: none; }
.tick::before { content: ''; position: absolute; left: 50%; top: -4px; width: 1px; height: 4px; background: var(--w-frame-hi, #a8884f); }
.tickHit { color: var(--w-text-dim); }
.tickOn, .tick:hover { color: var(--w-gold-hi, #ffe2a0); }
.q { display: inline-flex; align-items: center; gap: 1px; }
.qnum { width: 3rem; text-align: center; color: var(--w-mod-crafted, #8888ff); }
.pc { color: var(--w-text-dim); font-size: var(--w-fs-sm); }
.reset { margin-left: auto; }
</style>
