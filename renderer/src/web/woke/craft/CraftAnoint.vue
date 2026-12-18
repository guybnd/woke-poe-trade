<template>
  <!-- Anoint / Instil under an amulet's card (Guy, 18 Dec, pick A): type a
       notable or what it does; each match shows its three oils or emotions in
       the game's order and what they cost. Click one to put it on the amulet. -->
  <div :class="$style.box" data-craft-anoint-box>
    <div :class="$style.head" data-craft-fold @click="emit('fold')">
      <WFoldCaret :open="open" />
      <WIcon :item="icon" size="sm" fallback="fas fa-droplet" title="" />
      <b>{{ game === 'poe2' ? 'Instil' : 'Anoint' }}</b>
      <span class="grow" />
      <span v-if="open" class="w-dim" :class="$style.note">3 {{ game === 'poe2' ? 'emotions' : 'oils' }} → 1 notable</span>
    </div>
    <template v-if="open">
      <div v-if="refusal" class="w-dim" :class="$style.note" data-craft-anoint-why>{{ refusal }}</div>
      <template v-else>
        <input v-model="query" :class="$style.input" :placeholder="recipes ? 'Search notables or what they do…' : 'Loading notables…'" :disabled="!recipes" data-craft-anoint-search>
        <div v-if="query.trim() && !shown.length" class="w-dim" :class="$style.note" data-craft-anoint-none>No notable matches.</div>
        <div v-if="shown.length" :class="$style.list">
          <button
            v-for="r in shown" :key="`${r.name}|${r.oils.join('|')}`"
            :class="[$style.row, { [$style.on]: currentName === r.name }]"
            :data-craft-anoint-row="r.name"
            @click="pick(r)">
            <span :class="$style.text">
              <span :class="$style.name" class="w-trunc" data-no-item-tip="a passive notable, not an item">{{ r.name }}</span>
              <span :class="$style.stats" class="w-trunc" :title="r.stats.join('\n')">{{ r.stats.join(' · ') }}</span>
            </span>
            <span :class="$style.oils">
              <span v-for="(o, k) in r.oils" :key="k" v-item-tip="{ name: o, delay: 300 }" data-tip-while-quiet :class="$style.oil" :data-craft-anoint-oil="o">
                <WIcon :item="o" size="sm" fallback="fas fa-droplet" title="" />
              </span>
            </span>
            <WPrice v-if="costOf(r) != null" :chaos="costOf(r)!" />
            <span v-else class="w-dim" title="One of them has no price on poe.ninja">–</span>
          </button>
        </div>
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { WIcon, WPrice, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import { findAnoints, type AnointRecipe } from './anoint'
import { recipeCost } from '../search/lookups/anoint-list'

const props = defineProps<{
  game: 'poe1' | 'poe2'
  recipes: AnointRecipe[] | null
  // The notable on the amulet now.
  currentName: string | null
  refusal: string | null
  price: (name: string) => number | null
  open: boolean
}>()
const emit = defineEmits<{ apply: [AnointRecipe], fold: [] }>()

const query = ref('')
const found = computed(() => props.recipes ? findAnoints(props.recipes, query.value) : [])
const current = computed(() => props.currentName ? props.recipes?.find(r => r.name === props.currentName) ?? null : null)
const icon = computed(() => current.value?.oils[2] ?? (props.game === 'poe2' ? 'Liquid Paranoia' : 'Golden Oil'))
// Typing: the matches; else the notable on the amulet now.
const shown = computed(() => query.value.trim() ? found.value : current.value ? [current.value] : [])
const costOf = (r: AnointRecipe) => recipeCost(r.oils, props.price)
function pick (r: AnointRecipe) {
  if (r.name !== props.currentName || query.value.trim()) emit('apply', r)
  query.value = ''
}

</script>
<style module>
.box { border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); display: flex; flex-direction: column; }
.head { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) var(--w-s2); cursor: pointer; font-family: var(--w-head); font-size: var(--w-fs-md); color: var(--w-gold, #d9b25a); background: linear-gradient(180deg, rgba(226, 187, 94, 0.1), rgba(226, 187, 94, 0.02)); border-radius: var(--w-r-md) var(--w-r-md) 0 0; }
.note { font-size: var(--w-fs-xs); padding: 2px var(--w-s2); }
.input { margin: var(--w-s1) var(--w-s2); padding: 2px var(--w-s2); background: rgba(0, 0, 0, 0.35); border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); color: var(--w-text, #c8c0b0); font-size: var(--w-fs-sm); }
.list { display: flex; flex-direction: column; padding-bottom: var(--w-s1); }
.row { border: 0; border-bottom: 1px solid var(--w-line-soft, rgba(255, 255, 255, 0.04)); background: none; color: inherit; text-align: left; cursor: pointer; display: grid; grid-template-columns: minmax(0, 1fr) auto 3.2rem; gap: var(--w-s2); align-items: center; padding: 2px var(--w-s2); font-size: var(--w-fs-sm); }
.row:hover { background: rgba(255, 255, 255, 0.04); }
.on { background: rgba(80, 140, 70, 0.25); box-shadow: inset 3px 0 0 #6fb060; }
.text { display: flex; flex-direction: column; min-width: 0; }
.name { color: var(--w-gold-hi, #ffe2a0); }
.stats { font-size: var(--w-fs-xs); color: var(--w-text-dim, #9a9080); }
.oils { display: flex; gap: 2px; }
.oil { width: 22px; height: 22px; display: flex; align-items: center; justify-content: center; }
.oil img { width: 20px; height: 20px; object-fit: contain; }
</style>
