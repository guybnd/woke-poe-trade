<template>
  <!-- Liquid Emotions under the card (Guy, 18 Dec, pick A2): a list to read
       down, one row per emotion grouped by grade, each with the mod it adds to
       this jewel. Click one to hold it; click the item to use it. -->
  <div :class="[$style.box, lit && $style.lit]" data-craft-emotions>
    <div :class="$style.head" data-craft-fold @click="emit('fold')">
      <WFoldCaret :open="open" />
      <WIcon item="Liquid Paranoia" size="sm" fallback="fas fa-droplet" title="" />
      <b>Delirium</b>
      <span :class="$style.count">{{ rows.length }}</span>
      <span class="grow" />
      <span v-if="open" class="w-dim" :class="$style.note">removes 1 mod at random, adds its own</span>
    </div>
    <div v-if="open" :class="$style.list">
      <template v-for="g in groups" :key="g.grade">
        <div :class="$style.grade" data-craft-emotion-grade>{{ g.grade }}</div>
        <button
          v-for="r in g.rows" :key="r.name"
          :class="[$style.row, { [$style.on]: held === r.name, [$style.dim]: !takes(r) }]"
          :data-craft-emotion="r.name"
          :data-craft-emotion-dim="takes(r) ? undefined : ''"
          :aria-pressed="held === r.name"
          :aria-disabled="!r.adds.length || undefined"
          @click="r.adds.length && emit('pick', r)">
          <WIcon :item="r.name" size="sm" fallback="fas fa-droplet" title="" />
          <span v-item-tip="{ name: r.name, delay: 300 }" data-tip-while-quiet :class="$style.name" class="w-trunc">{{ short(r.name) }}</span>
          <span :class="$style.adds">
            <span v-for="(a, k) in r.adds" :key="k" :class="$style.add">
              <span :class="$style.side">{{ a.gen === 'prefix' ? 'P' : 'S' }}</span>
              <CraftText :text="a.text" />
              <span v-if="k < r.adds.length - 1" :class="$style.or">or</span>
            </span>
            <span v-if="!r.adds.length" class="w-dim">nothing on this jewel</span>
          </span>
        </button>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon, vItemTip } from '../../ui'
import WFoldCaret from '../../ui/WFoldCaret.vue'
import CraftText from '../CraftText.vue'
import { GRADES, type EmotionRow } from './emotions'

const props = defineProps<{
  rows: EmotionRow[]
  takes: (r: EmotionRow) => boolean
  held: string | null
  open: boolean
  lit: boolean
}>()
const emit = defineEmits<{ pick: [EmotionRow], fold: [] }>()

const groups = computed(() => GRADES.map(grade => ({ grade, rows: props.rows.filter(r => r.grade === grade) })).filter(g => g.rows.length))
// "Ancient Concentrated Liquid Fear" reads "Fear" under its grade's heading.
const short = (name: string) => name.replace(/^(?:Ancient )?(?:Diluted |Concentrated |Potent )?Liquid /, '')
</script>

<style module>
.box { border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); display: flex; flex-direction: column; }
.lit { border-color: #c98bff; box-shadow: 0 0 0 1px rgba(201, 139, 255, 0.25) inset; }
.head { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) var(--w-s2); cursor: pointer; font-family: var(--w-head); font-size: var(--w-fs-md); color: var(--w-gold, #d9b25a); background: linear-gradient(180deg, rgba(226, 187, 94, 0.1), rgba(226, 187, 94, 0.02)); border-radius: var(--w-r-md) var(--w-r-md) 0 0; }
.count { font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); }
.note { font-size: var(--w-fs-xs); }
.list { display: flex; flex-direction: column; padding: 0 0 var(--w-s1); }
.grade { font-family: var(--w-head); font-size: var(--w-fs-xs); color: var(--w-gold, #d9b25a); padding: var(--w-s1) var(--w-s2) 1px; }
.row { display: grid; grid-template-columns: 22px minmax(4.5rem, 7rem) minmax(0, 1fr); gap: var(--w-s1); align-items: center; padding: 2px var(--w-s2); border: 0; border-bottom: 1px solid var(--w-line-soft, rgba(255, 255, 255, 0.04)); background: none; color: var(--w-text, #c8c0b0); text-align: left; font-size: var(--w-fs-sm); cursor: pointer; }
.row img { width: 20px; height: 20px; object-fit: contain; }
.row:hover:not([aria-disabled]) { background: rgba(255, 255, 255, 0.04); }
.row[aria-disabled] { cursor: default; }
.on { background: rgba(80, 140, 70, 0.25); box-shadow: inset 3px 0 0 #6fb060; }
.dim { opacity: 0.45; }
.name { color: var(--w-gold-hi, #ffe2a0); min-width: 0; }
.adds { display: flex; flex-direction: column; min-width: 0; }
.add { display: flex; align-items: baseline; gap: var(--w-s1); }
.side { flex: none; font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); }
.or { font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); }
</style>
