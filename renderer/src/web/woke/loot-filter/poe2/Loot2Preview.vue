<template>
  <!-- PoE 2's Preview page (PoE 1's Preview, "Every step" pile): a drop for
       every step of the filter as it will be written, on the ground by loot
       class, at the area level you pick. Search drops any PoE 2 item beside
       them. A click opens the rule that decides it. -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-preview>
    <div :class="$style.top">
      <span class="text-xs w-dim">Area</span>
      <WSegmented :model-value="String(area)" :options="areaOptions" data-loot2-preview-area @update:model-value="v => pickedArea = Number(v)" />
      <WToggle v-model="showHidden" class="text-xs" data-loot2-preview-hidden title="Hidden drops too, faded">Hidden</WToggle>
      <span class="grow" />
      <span class="text-xs w-faint" data-loot2-preview-count>{{ shownCount }} shown · {{ hiddenCount }} hidden</span>
    </div>
    <div :class="$style.search">
      <WField v-model="query" type="search" icon="fas fa-search" placeholder="Drop an item: type its name" label="Drop an item" data-loot2-preview-search />
      <div v-if="hits.length" :class="$style.hits" role="listbox" aria-label="Items to drop">
        <button v-for="h in hits" :key="h.key" v-item-tip="{ name: h.item.name }" type="button" role="option" :aria-selected="false" :class="$style.hit" data-loot2-preview-hit @click="drop(h)">
          <WIcon :item="h.item.name" size="sm" />
          <span>{{ h.label }}</span>
          <span class="w-faint text-xs">{{ h.facts.rarity !== 'Normal' || h.group !== h.label ? `${h.facts.rarity === 'Normal' ? '' : h.facts.rarity + ' · '}${h.group}` : '' }}</span>
        </button>
      </div>
    </div>
    <WSkeleton v-if="!store.doc.value" :rows="4" />
    <template v-else>
      <section v-if="picks.length" :class="$style.group" data-loot2-preview-picks>
        <div :class="$style.gh"><span>Your drops</span><span class="grow" /><button type="button" class="w-icon-btn" title="Clear your drops" aria-label="Clear your drops" @click="picks = []"><i class="fas fa-times" /></button></div>
        <div :class="$style.ground">
          <button v-for="d in judgedPicks" :key="d.key" v-item-tip="{ name: d.item }" type="button" :class="[$style.drop, { [$style.off]: d.visibility === 'Hide' }]" :title="ruleTitle(d)"
            :data-loot2-preview-drop="d.key" @click="openRule(d)" @contextmenu.prevent="unpick(d.key)">
            <LabelPreview :text="d.text" :actions="d.actions" :visibility="d.visibility" :default-text="rarityColour(d.facts)" />
          </button>
        </div>
      </section>
      <section v-for="g in groups" :key="g.cls" :class="$style.group" :data-loot2-preview-group="g.cls">
        <div :class="$style.gh" data-no-item-tip="a loot class's name, not an item"><span>{{ g.name }}</span><span :class="$style.n">{{ g.drops.length }}</span></div>
        <div :class="$style.ground">
          <button v-for="d in g.drops" :key="d.key" v-item-tip="{ name: d.item }" type="button" :class="[$style.drop, { [$style.off]: d.visibility === 'Hide' }]" :title="ruleTitle(d)"
            :data-loot2-preview-drop="d.key" @click="openRule(d)">
            <LabelPreview :text="d.text" :actions="d.actions" :visibility="d.visibility" :default-text="rarityColour(d.facts)" />
          </button>
        </div>
      </section>
      <WEmpty v-if="!groups.length && !picks.length" icon="fas fa-eye-slash">Nothing shows at this strictness and area level.</WEmpty>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef } from 'vue'
import { WEmpty, WField, WIcon, WSegmented, WSkeleton, WToggle, vItemTip } from '../../ui'
import LabelPreview from '../LabelPreview.vue'
import { RULE_TYPE } from '../rules'
import { CLASSES2 } from './sections'
import { everyStep, judge, rarityColour, samplesByName } from './preview2'
import type { Drop2, Judged2 } from './preview2'
import { poe2Samples } from './data2'
import type { Sample2 } from './shadow/sweep'
import type { Loot2Store } from './store'

const props = defineProps<{ store: Loot2Store }>()
const emit = defineEmits<{ (e: 'open', at: { type: string, tier: string }): void }>()

// Area levels: the acts, and waystone tiers 1, 11 and 16 (65 + tier - 1).
const AREAS = [{ level: 45, label: 'Acts' }, { level: 65, label: 'T1' }, { level: 75, label: 'T11' }, { level: 80, label: 'T16' }]
const pickedArea = ref<number | null>(null)
const area = computed(() => pickedArea.value ?? props.store.areaLevel.value ?? 80)
const areaOptions = computed(() => {
  const here = props.store.areaLevel.value
  const opts = AREAS.map(a => ({ value: String(a.level), label: a.label, title: `Area level ${a.level}` }))
  if (here != null && !AREAS.some(a => a.level === here)) opts.push({ value: String(here), label: `Here (${here})`, title: 'The area you were last in' })
  return opts
})
const showHidden = ref(false)

// The PoE 2 item data may still be loading: look again until it's in.
const samples = shallowRef(poe2Samples())
const retry = samples.value.length ? undefined : setInterval(() => {
  const got = poe2Samples()
  if (!got.length) return
  samples.value = got
  clearInterval(retry)
}, 1000)
onUnmounted(() => clearInterval(retry))
const byName = computed(() => samplesByName(samples.value))

const pile = computed(() => {
  const doc = props.store.doc.value
  if (!doc) return []
  return judge(doc, everyStep(props.store.sections.value, byName.value, area.value))
})
const shownCount = computed(() => pile.value.filter(d => d.visibility !== 'Hide').length)
const hiddenCount = computed(() => pile.value.length - shownCount.value)

const classOf = computed(() => new Map(props.store.sections.value.map(s => [s.type, s.cls])))
const groups = computed(() => {
  const by = new Map<string, Judged2[]>()
  for (const d of pile.value) {
    if (d.visibility === 'Hide' && !showHidden.value) continue
    const cls = classOf.value.get(d.from?.type ?? '') ?? 'other'
    const list = by.get(cls)
    if (list) list.push(d)
    else by.set(cls, [d])
  }
  return CLASSES2.filter(k => by.has(k.id)).map(k => ({ cls: k.id, name: k.name, drops: by.get(k.id)! }))
})

// ---- your drops ----
const query = ref('')
const picks = shallowRef<Drop2[]>([])
const hits = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (q.length < 2) return []
  const out: Sample2[] = []
  const seen = new Set<string>()
  for (const s of samples.value) {
    if (!s.label.toLowerCase().includes(q)) continue
    if (seen.has(s.key)) continue
    seen.add(s.key)
    out.push(s)
    if (out.length >= 12) break
  }
  return out
})
let pickId = 0
function drop (s: Sample2) {
  picks.value = [...picks.value, { key: `pick${++pickId}`, text: s.label, item: s.item.name, facts: s.facts, from: null }]
  query.value = ''
}
function unpick (key: string) {
  picks.value = picks.value.filter(p => p.key !== key)
}
const judgedPicks = computed(() => {
  const doc = props.store.doc.value
  return doc ? judge(doc, picks.value.map(p => ({ ...p, facts: { ...p.facts, areaLevel: area.value } }))) : []
})

const sectionName = (type: string) => props.store.sections.value.find(s => s.type === type)?.name ?? type
function ruleTitle (d: Judged2): string {
  const what = d.visibility === 'Hide' ? 'Hidden' : 'Shown'
  if (!d.rule) return `${what}: no rule takes it (the game shows it)`
  if (d.rule.type === RULE_TYPE) return `${what} by your rule. Click to open it`
  const step = props.store.sections.value.find(s => s.type === d.rule!.type)?.steps.find(s => s.tier === d.rule!.tier)
  return `${what} by ${sectionName(d.rule.type)} › ${step?.name ?? d.rule.tier}. Click to open it`
}
function openRule (d: Judged2) {
  const at = d.rule ?? d.from
  if (at) emit('open', at)
}
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding: 8px; }
.top { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.search { position: relative; }
.hits { position: absolute; z-index: 2; left: 0; right: 0; top: 100%; display: flex; flex-direction: column; max-height: 16rem; overflow-y: auto; border: 1px solid var(--w-line-strong); border-radius: var(--w-r-sm); background: var(--w-panel); box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4); }
.hit { display: flex; align-items: center; gap: 6px; padding: 4px 8px; border: 0; background: none; color: var(--w-text); font-size: var(--w-fs-sm); text-align: left; cursor: pointer; }
.hit:hover, .hit:focus-visible { background: var(--w-panel-2); }
.group { display: flex; flex-direction: column; gap: 4px; }
.gh { display: flex; align-items: baseline; gap: 6px; font-size: var(--w-fs-sm); font-weight: 600; }
.n { font-size: var(--w-fs-xs); color: var(--w-dim); font-weight: 400; }
.ground { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; padding: 8px; border-radius: var(--w-r-sm); background: #15130f; }
.drop { padding: 0; border: 0; background: none; cursor: pointer; }
.drop:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.off { opacity: 0.35; }
</style>
