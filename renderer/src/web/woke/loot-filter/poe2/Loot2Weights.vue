<template>
  <!-- PoE 2's Weights page (PoE 1's rare score, in what a PoE 2 filter can
       see): points for base rank, item level and unidentified mod tier, a
       line on PoE 1's score ruler, and test drops judged by the filter as it
       will be written. Off until you switch it on. -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-weights>
    <div :class="$style.top">
      <WToggle :model-value="w.on" data-loot2-weights-on @update:model-value="v => set({ on: v })">Score rares</WToggle>
      <WToggle :model-value="w.hideBelow" :disabled="!w.on" data-loot2-weights-hide @update:model-value="v => set({ hideBelow: v })">Hide under the line in maps</WToggle>
      <WInfo text="Score rares by points, shown from a line.
- **Points**: base rank (Gear ranks), item level, and unidentified mod tier (PoE 2 shows it on the ground).
- **Over the line**: shown, louder further over (Normal, Big, then a beam). Under it, in maps: hidden.
- **Off**: NeverSink decides rares. Your rules and the Charms page still win." />
      <span class="grow" />
      <label :class="$style.lineCtl">
        <span class="text-xs w-dim">Line</span>
        <input type="range" min="-10" max="30" step="1" :value="w.line" aria-label="Line" data-loot2-weights-line @change="set({ line: Number(($event.target as HTMLInputElement).value) })">
        <span class="w-num">{{ pointsText(w.line) }}</span>
      </label>
      <button v-if="changed" type="button" class="w-icon-btn" title="Points and line back to the defaults" aria-label="Weights back to the defaults" @click="reset"><i class="fas fa-rotate-left" /></button>
    </div>

    <ScoreRuler :pts="picked ? picked.pts : NaN" :line="w.line" :loud="loudSteps(w)" :step="picked ? picked.step : 0" />

    <div :class="$style.cards">
      <div v-for="t in TABLES" :key="t.key" :class="$style.card" :data-loot2-weights-table="t.key">
        <h4 :class="$style.head"><i :class="t.icon" aria-hidden="true" /> {{ t.name }}</h4>
        <div :class="$style.grid" :style="{ gridTemplateColumns: `repeat(${t.labels.length}, minmax(0, 1fr))` }">
          <span v-for="(l, i) in t.labels" :key="'h' + i" :class="$style.gh">{{ l }}</span>
          <input v-for="(_, i) in t.labels" :key="'v' + i" type="number" min="-99" max="99" :value="w[t.key][i]" :class="$style.num"
            :aria-label="`${t.name} ${t.labels[i]}`" @change="setPoint(t.key, i, ($event.target as HTMLInputElement).value)">
        </div>
      </div>
    </div>

    <section :class="$style.drops" data-loot2-weights-drops>
      <div :class="$style.dh">
        <span :class="$style.title">Test drops</span>
        <span class="w-faint text-xs">rares in a T15 map, judged by your filter as it will be written</span>
        <span class="grow" />
        <WButton size="sm" variant="ghost" icon="fas fa-dice" data-loot2-weights-roll @click="seed++">Roll again</WButton>
      </div>
      <div :class="$style.ground">
        <button v-for="d in drops" :key="d.key" v-item-tip="{ name: d.base }" type="button" :class="[$style.drop, { [$style.off]: d.visibility === 'Hide', [$style.cur]: picked?.key === d.key }]"
          :title="`${d.base}: rank ${rankName(d.rank)}, item level ${d.ilvl}, mod tier ${d.unid || '?'}, ${pointsText(d.pts)} points`" :data-loot2-weights-drop="d.key" @click="pickedKey = d.key">
          <LabelPreview :text="d.base" :actions="d.actions" :visibility="d.visibility" :default-text="[255, 255, 119, 255]" />
          <span :class="$style.pts">{{ pointsText(d.pts) }}</span>
        </button>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { WButton, WInfo, WToggle, vItemTip } from '../../ui'
import LabelPreview from '../LabelPreview.vue'
import ScoreRuler from '../ScoreRuler.vue'
import { pointsText } from '../weight-samples'
import { ILVL_BANDS, UNID_TIERS, defaultWeights2, loudSteps, score, stepOf } from './weights2'
import type { Weights2 } from './weights2'
import { nsRanks, rankIn, rankName } from './gear2'
import { poe2Lists } from './data2'
import { matchItem2 } from './match'
import { facts2 } from './shadow/sweep'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{ store: Loot2Store, state: Poe2LootState }>()

const w = computed(() => props.state.weights)
type TableKey = 'rank' | 'ilvl' | 'unid'
const TABLES: Array<{ key: TableKey, name: string, icon: string, labels: string[] }> = [
  { key: 'rank', name: 'Base rank', icon: 'fas fa-shield-halved', labels: ['T1', 'T2', 'T3', 'T4', 'T5'] },
  { key: 'ilvl', name: 'Item level', icon: 'fas fa-arrow-up', labels: ILVL_BANDS.map((b, i) => i === ILVL_BANDS.length - 1 ? 'less' : `${b}+`) },
  { key: 'unid', name: 'Mod tier', icon: 'fas fa-question', labels: UNID_TIERS.map(t => t ? `T${t}` : '?') }
]

function set (change: Partial<Weights2>) {
  props.store.setWeights({ ...w.value, ...change })
}
function setPoint (key: TableKey, i: number, raw: string) {
  const n = Math.max(-99, Math.min(99, Math.round(Number(raw))))
  if (!Number.isFinite(n)) return
  const list = [...w.value[key]]
  list[i] = n
  set({ [key]: list })
}
const changed = computed(() => {
  const d = defaultWeights2()
  return JSON.stringify({ ...w.value, on: false }) !== JSON.stringify({ ...d, on: false })
})
function reset () {
  set({ ...defaultWeights2(), on: w.value.on })
}

// ---- test drops ----
const NOT_GEAR = new Set(['Charms', 'Life Flasks', 'Mana Flasks'])
const seed = ref(1)
const pickedKey = ref<string | null>(null)
// A small seeded random, so the same roll stays put while you change points.
function rand (s: number) {
  let x = s * 2654435761 >>> 0
  return () => { x ^= x << 13; x >>>= 0; x ^= x >>> 17; x ^= x << 5; x >>>= 0; return x / 4294967296 }
}
const ranks = computed(() => props.store.doc.value ? nsRanks(props.store.doc.value) : new Map<string, number>())
const drops = computed(() => {
  const l = poe2Lists()
  const doc = props.store.doc.value
  if (!l || !doc) return []
  const bases = [...l.gear.entries()].filter(([c]) => !NOT_GEAR.has(c)).flatMap(([c, b]) => b.map(x => ({ cls: c, base: x })))
  if (!bases.length) return []
  const r = rand(seed.value)
  return Array.from({ length: 14 }, (_, i) => {
    const { cls, base } = bases[Math.floor(r() * bases.length)]
    const ilvl = 65 + Math.floor(r() * 22)
    const unid = Math.floor(r() * 6)
    const rank = rankIn(ranks.value, base)
    const pts = score(w.value, rank, ilvl, unid)
    const m = matchItem2(doc, facts2({ name: base, baseType: base, itemClass: cls, rarity: 'Rare', itemLevel: ilvl, identified: false, corrupted: false, areaLevel: 79, unidentifiedItemTier: unid || undefined }))
    return { key: `${seed.value}-${i}`, base, rank, ilvl, unid, pts, step: stepOf(w.value, pts), visibility: m.visibility, actions: m.actions }
  })
})
const picked = computed(() => drops.value.find(d => d.key === pickedKey.value) ?? drops.value[0] ?? null)
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 10px; padding: 8px; }
.top { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
.lineCtl { display: inline-flex; align-items: center; gap: 6px; }
.lineCtl input { width: 9rem; }
.cards { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
.card { display: flex; flex-direction: column; gap: 6px; padding: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.head { margin: 0; font-size: var(--w-fs-sm); font-weight: 600; display: flex; align-items: center; gap: 6px; }
.grid { display: grid; gap: 3px; }
.gh { font-size: var(--w-fs-xs); color: var(--w-dim); text-align: center; }
.num { width: 100%; min-width: 0; padding: 2px; text-align: center; background: var(--w-panel-2); color: var(--w-text); border: 1px solid var(--w-line); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); }
.drops { display: flex; flex-direction: column; gap: 4px; }
.dh { display: flex; align-items: baseline; gap: 8px; }
.title { font-weight: 600; }
.ground { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 8px; border-radius: var(--w-r-sm); background: #15130f; }
.drop { display: inline-flex; align-items: center; gap: 4px; padding: 1px; border: 1px solid transparent; border-radius: var(--w-r-sm); background: none; cursor: pointer; }
.cur { border-color: var(--w-accent); }
.off { opacity: 0.4; }
.pts { font-size: var(--w-fs-xs); color: var(--w-dim); }
</style>
