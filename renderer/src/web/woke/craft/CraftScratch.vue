<template>
  <!-- Craft from scratch (Guy, 16 Dec, pick C): no item yet. A line says why,
       then the strip's own Type and Base dropdowns, item level and Start, over
       an empty card. -->
  <div :class="$style.start" data-craft-scratch>
    <div class="w-dim" :class="$style.hint" data-craft-scratch-hint>
      <span v-if="why" class="w-down" data-craft-scratch-why>{{ why }}</span>
      Hover an item in game and press <WKbd :keys="hotkey" />, or start from a base:
    </div>
    <div :class="$style.row">
      <span :class="$style.lab">Item</span>
      <CraftItemPick :game="game" :bases="bases" :base="base?.name ?? null" :start-type="startType" @pick="b => base = b" />
      <span :class="$style.lab">Item level</span>
      <input v-model.number="level" class="w-input" :class="$style.num" type="number" min="1" max="100" data-craft-scratch-ilvl @wheel.prevent="e => level = clamp(level + (e.deltaY < 0 ? 1 : -1) * (e.shiftKey ? 5 : 1))">
      <span :class="$style.quick">
        <button v-for="n in QUICK" :key="n" class="w-chip" :class="{ on: n === level }" @click="level = n">{{ n }}</button>
      </span>
      <span :class="$style.grow" />
      <button class="w-btn w-btn--primary" :disabled="!base" data-craft-scratch-go @click="base && emit('start', base, clamp(level))">Start</button>
    </div>
    <!-- The white item Start makes, as a card (Guy, 19 Dec, pick A); no base yet: a short line. -->
    <div v-if="base" :class="$style.card" data-craft-scratch-card>
      <div :class="$style.cardHead">
        <WIcon :item="base.name" size="lg" fallback="fas fa-shield-alt" title="" />
        <div class="min-w-0">
          <div v-item-tip="{ name: base.name }" :class="$style.cardName">{{ base.name }}</div>
          <div class="w-dim" :class="$style.cardSub">{{ base.itemClass }} · item level {{ clamp(level) }}</div>
        </div>
      </div>
      <div v-if="base.props.length" :class="$style.cardLines">
        <span v-for="p in base.props" :key="p" class="block">{{ p }}</span>
      </div>
      <div v-if="base.implicits.length" :class="[$style.cardLines, $style.cardImp]">
        <span v-for="l in base.implicits" :key="l" class="block">{{ l }}</span>
      </div>
      <div class="w-faint" :class="$style.cardFoot">Normal · no mods yet</div>
    </div>
    <div v-else :class="$style.ghost">Pick a type and a base</div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { WKbd, WIcon, vItemTip } from '../ui'
import CraftItemPick from './CraftItemPick.vue'
import type { CraftBase } from './setup'
import type { CraftGame } from './pool'

const props = defineProps<{ game: CraftGame, bases: CraftBase[], lastBase: string | null, lastLevel: number | null, hotkey: string | null, why: string | null }>()
const emit = defineEmits<{ start: [CraftBase, number] }>()

const QUICK = [68, 75, 82, 86]
// The last base and item level used, else Body Armour at 82.
const base = ref<CraftBase | null>(props.bases.find(b => b.name === props.lastBase) ?? null)
const startType = base.value ? null : 'Body Armour'
const level = ref(props.lastLevel ?? 82)
const clamp = (n: number) => Math.max(1, Math.min(100, Math.round(Number(n)) || 1))
</script>

<style module>
.start { display: flex; flex-direction: column; gap: var(--w-s2); padding: var(--w-s2); }
.hint { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; font-size: var(--w-fs-sm); }
.row { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: var(--w-s1) var(--w-s2); padding: var(--w-s1) var(--w-s2); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); }
.lab { font-family: var(--w-head); color: var(--w-text-dim); font-size: var(--w-fs-sm); white-space: nowrap; }
.num { width: 4rem; text-align: center; }
.quick { display: inline-flex; gap: 2px; }
.grow { flex: 1; }
.card { align-self: flex-start; min-width: 16rem; max-width: 24rem; display: flex; flex-direction: column; gap: var(--w-s1); padding: var(--w-s2); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.4); }
.cardHead { display: flex; align-items: center; gap: var(--w-s2); }
.cardName { font-family: var(--w-head); font-size: var(--w-fs-lg, 1.1em); color: #c8c8c8; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.cardSub { font-size: var(--w-fs-sm); }
.cardLines { font-size: var(--w-fs-sm); color: var(--w-text-dim); border-top: 1px solid rgba(255, 255, 255, 0.06); padding-top: var(--w-s1); }
.cardImp { color: var(--w-mod-magic, #8888ff); }
.cardFoot { font-size: var(--w-fs-xs); }
.ghost { display: grid; place-items: center; min-height: 6rem; border: 1px dashed var(--w-border); border-radius: var(--w-r-md); color: var(--w-text-faint, var(--w-text-dim)); font-size: var(--w-fs-md); }
</style>
