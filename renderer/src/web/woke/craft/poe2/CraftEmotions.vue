<template>
  <!-- Liquid Emotions under the card: one row per emotion with the mod it adds
       to this jewel. Grouped by the side it adds to, its grade a tag at the end
       (Guy, 20 Dec, pick C). Click one to hold it; click the item to use it. -->
  <div :class="[$style.box, lit && $style.lit]" data-craft-emotions>
    <div :class="$style.head" data-craft-fold @click="emit('fold')">
      <WFoldCaret :open="open" />
      <WIcon item="Liquid Paranoia" size="sm" fallback="fas fa-droplet" title="" />
      <b>Delirium</b>
      <span :class="$style.count">{{ rows.length }}</span>
      <span class="grow" />
      <span v-if="open" class="w-dim" :class="$style.note">removes 1 mod at random, adds its own</span>
    </div>
    <div v-if="open" :class="$style.list" :style="{ '--name-w': `${nameCh}ch` }">
      <template v-for="g in groups" :key="g.side ?? 'none'">
        <div :class="[$style.sideHead, g.side && $style[g.side]]" :data-craft-emotion-side="g.side ?? 'none'">
          <span v-if="g.side" :class="[$style.chip, $style[g.side]]">{{ g.side === 'prefix' ? 'P' : 'S' }}</span>{{ g.side === 'prefix' ? 'Prefixes' : g.side === 'suffix' ? 'Suffixes' : 'Nothing on this jewel' }}
        </div>
        <button
          v-for="x in g.rows" :key="x.row.name"
          :class="[$style.row, { [$style.on]: held === x.row.name && (!g.side || heldSide === g.side), [$style.dim]: !takes(x.row, g.side) }]"
          :data-craft-emotion="x.row.name"
          :data-craft-emotion-dim="takes(x.row, g.side) ? undefined : ''"
          :aria-pressed="held === x.row.name && (!g.side || heldSide === g.side)"
          :aria-disabled="!x.row.adds.length || undefined"
          @click="x.row.adds.length && emit('pick', x.row, g.side)">
          <WIcon :item="x.row.name" size="sm" fallback="fas fa-droplet" title="" />
          <span :class="$style.who"><span v-item-tip="{ name: x.row.name, delay: 300 }" data-tip-while-quiet :class="$style.name" class="w-trunc">{{ short(x.row.name) }}</span><span :class="$style.grade" data-craft-emotion-grade>{{ x.row.grade }}</span></span>
          <span :class="$style.adds">
            <span v-for="(a, k) in x.adds" :key="k" class="block"><CraftModLine :text="a.text" compact /><span v-if="k < x.adds.length - 1" :class="$style.or"> or</span></span>
            <span v-if="!x.adds.length" class="w-dim">nothing</span>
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
import CraftModLine from '../CraftModLine.vue'
import { emotionSides, type EmotionRow } from './emotions'

const props = defineProps<{
  rows: EmotionRow[]
  // side: the group the row is in (its mods judged alone); null for "Nothing on this jewel".
  takes: (r: EmotionRow, side: 'prefix' | 'suffix' | null) => boolean
  held: string | null
  // The side of the held emotion's mod: which of its two rows is lit.
  heldSide?: 'prefix' | 'suffix' | null
  open: boolean
  lit: boolean
}>()
const emit = defineEmits<{ pick: [EmotionRow, 'prefix' | 'suffix' | null], fold: [] }>()

const groups = computed(() => emotionSides(props.rows))
// "Ancient Concentrated Liquid Fear" reads "Fear"; its grade is the tag.
const short = (name: string) => name.replace(/^(?:Ancient )?(?:Diluted |Concentrated |Potent )?Liquid /, '')
// The name column is as wide as the longest name or grade (set smaller, under it),
// so the mod starts right after it.
const nameCh = computed(() => Math.ceil(Math.max(4, ...props.rows.map(r => Math.max(short(r.name).length, r.grade.length * 0.85)))) + 1)
</script>

<style module>
.box { border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); display: flex; flex-direction: column; }
.lit { border-color: #c98bff; box-shadow: 0 0 0 1px rgba(201, 139, 255, 0.25) inset; }
.head { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) var(--w-s2); cursor: pointer; font-family: var(--w-head); font-size: var(--w-fs-md); color: var(--w-gold, #d9b25a); background: linear-gradient(180deg, rgba(226, 187, 94, 0.1), rgba(226, 187, 94, 0.02)); border-radius: var(--w-r-md) var(--w-r-md) 0 0; }
.count { font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); }
.note { font-size: var(--w-fs-xs); }
.list { display: flex; flex-direction: column; padding: 0 0 var(--w-s1); }
/* Prefix gold and suffix blue: the item card's own colours for the two sides. */
.sideHead { display: flex; align-items: center; gap: 6px; font-family: var(--w-head); font-size: var(--w-fs-sm); color: var(--w-text-dim); padding: var(--w-s1) var(--w-s2) 2px; }
.sideHead.prefix { color: #c9a45a; }
.sideHead.suffix { color: #7fb0c9; }
.chip { font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); font-weight: 700; width: 18px; line-height: 1.4; text-align: center; border-radius: 3px; }
.chip.prefix { color: #c9a45a; background: rgba(201, 164, 90, 0.14); border: 1px solid rgba(201, 164, 90, 0.55); }
.chip.suffix { color: #7fb0c9; background: rgba(127, 176, 201, 0.14); border: 1px solid rgba(127, 176, 201, 0.55); }
.row { display: grid; grid-template-columns: 20px var(--name-w, 6ch) minmax(0, 1fr); gap: var(--w-s2); align-items: center; padding: 2px var(--w-s2); border: 0; border-bottom: 1px solid var(--w-line-soft, rgba(255, 255, 255, 0.04)); background: none; color: var(--w-text, #c8c0b0); text-align: left; font-size: var(--w-fs-sm); cursor: pointer; }
.row img { width: 20px; height: 20px; object-fit: contain; }
.row:hover:not([aria-disabled]) { background: rgba(255, 255, 255, 0.04); }
.row[aria-disabled] { cursor: default; }
.on { background: rgba(80, 140, 70, 0.25); box-shadow: inset 3px 0 0 #6fb060; }
.dim { opacity: 0.45; }
.who { display: flex; flex-direction: column; min-width: 0; line-height: 1.2; }
.name { color: var(--w-gold-hi, #ffe2a0); min-width: 0; }
.adds { min-width: 0; }
.or { font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); }
.grade { font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); white-space: nowrap; }
</style>
