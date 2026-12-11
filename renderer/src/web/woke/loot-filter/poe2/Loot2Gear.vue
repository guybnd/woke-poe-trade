<template>
  <!-- PoE 2's Gear page (PoE 1's base ranks): rare bases by slot, each with
       NeverSink's rank (T1 best .. T5) and yours, and what the filter does
       with an item level 82 rare of it in a T15 map right now. -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-gear>
    <div :class="$style.top">
      <div :class="$style.chips" role="tablist" aria-label="Gear slots" data-no-item-tip="item classes, not items">
        <WChip v-for="c in classes" :key="c.cls" clickable :active="c.cls === cls" :aria-pressed="c.cls === cls" :data-loot2-gear-class="c.cls" @click="cls = c.cls">
          {{ c.name }}<span v-if="c.mine" :class="$style.mine"> · {{ c.mine }}</span>
        </WChip>
      </div>
      <span class="grow" />
      <WChip clickable :active="only" :aria-pressed="only" title="Only bases you ranked" data-loot2-gear-mine @click="only = !only"><i class="fas fa-user" aria-hidden="true" /> Yours</WChip>
      <WField v-model="query" type="search" icon="fas fa-search" placeholder="Find a base" label="Find a base" :class="$style.find" data-loot2-gear-search />
      <WInfo text="NeverSink's rank for each rare base, and yours.
- **T1** (best) to **T4** are lists by name; **T5** is the rest.
- Each rank shows from an item level; yours carries to every strictness.
- **est.**: a new 1.0 base NeverSink doesn't rank yet, at the rank of its nearest 0.5 base until NeverSink does.
- The Weights page scores rares by these ranks." />
    </div>
    <WSkeleton v-if="!rows.length && !lists" :rows="5" />
    <WEmpty v-else-if="!rows.length" icon="fas fa-shield-alt">No bases here.</WEmpty>
    <div v-else :class="$style.table">
      <div :class="[$style.row, $style.head]" data-no-item-tip="column names">
        <span /><span>Base</span><span>NeverSink</span><span>Yours</span><span title="An item level 82 rare in a T15 map">Rare now</span>
      </div>
      <div v-for="r in rows" :key="r.base" :class="$style.row" :data-loot2-gear-row="r.base">
        <WIcon :item="r.base" size="sm" />
        <span v-item-tip="{ name: r.base }" :class="$style.name">{{ r.base }}</span>
        <span v-if="r.est" :class="[$style.rank, $style.est]" :data-rank="r.ns" :data-loot2-gear-est="r.base"
          :title="`NeverSink's filter doesn't rank this 1.0 base yet. Estimated from ${r.est.from ?? 'its nearest 0.5 base'} (same slot and attributes, nearest drop level). NeverSink's own rank replaces it when it ranks the base.`">{{ rankName(r.ns) }} est.</span>
        <span v-else :class="$style.rank" :data-rank="r.ns">{{ rankName(r.ns) }}</span>
        <WSelect :model-value="r.mine == null ? 'ns' : String(r.mine)" :options="RANK_OPTIONS" :data-loot2-gear-pick="r.base"
          @update:model-value="v => store.setGearRank(r.base, v === 'ns' ? null : Number(v))" />
        <span :class="$style.now" :title="r.by">
          <i :class="r.shown ? 'fas fa-eye' : 'fas fa-eye-slash'" :style="{ color: r.shown ? 'var(--w-up, #7fbf6a)' : 'var(--w-dim)' }" aria-hidden="true" />
          <span class="text-xs w-dim">{{ r.shown ? 'shown' : 'hidden' }}</span>
        </span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { WChip, WEmpty, WField, WIcon, WInfo, WSelect, WSkeleton, vItemTip } from '../../ui'
import { RANKS, nsRanks, rankIn, rankName } from './gear2'
import { poe2Lists } from './data2'
import { matchItem2 } from './match'
import { launchRanks2 } from './launch-ranks2'
import { facts2 } from './shadow/sweep'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{ store: Loot2Store, state: Poe2LootState }>()

const RANK_OPTIONS = [
  { value: 'ns', label: 'NeverSink\'s' },
  ...RANKS.map(r => ({ value: String(r), label: rankName(r) }))
]
const NOT_GEAR = new Set(['Charms', 'Life Flasks', 'Mana Flasks'])

const lists = computed(() => poe2Lists())
const classes = computed(() => {
  const l = lists.value
  if (!l) return []
  return [...l.gear.keys()].filter(c => !NOT_GEAR.has(c)).sort().map(c => ({
    cls: c,
    name: c,
    mine: (l.gear.get(c) ?? []).filter(b => props.state.gearRanks[b] != null).length
  }))
})
const cls = ref('Body Armours')
const only = ref(false)
const query = ref('')

const nsRank = computed(() => props.store.source.value ? nsRanks(props.store.source.value) : new Map<string, number>())
// 1.0's new bases NeverSink doesn't rank yet: the written filter's estimates.
const estimates = computed(() => props.store.source.value ? launchRanks2(props.store.source.value) : new Map())
const sectionName = computed(() => new Map(props.store.sections.value.map(s => [s.type, s.name])))

const rows = computed(() => {
  const l = lists.value
  const doc = props.store.doc.value
  if (!l || !doc) return []
  const q = query.value.trim().toLowerCase()
  const bases = q ? [...l.gear.entries()].filter(([c]) => !NOT_GEAR.has(c)).flatMap(([, b]) => b) : (l.gear.get(cls.value) ?? [])
  return [...new Set(bases)].sort()
    .filter(b => (!q || b.toLowerCase().includes(q)) && (!only.value || props.state.gearRanks[b] != null))
    .slice(0, 300)
    .map(base => {
      const m = matchItem2(doc, facts2({ name: base, baseType: base, rarity: 'Rare', itemLevel: 82, identified: false, corrupted: false, areaLevel: 79 }))
      const t = m.final?.block.type
      return {
        base,
        ns: estimates.value.get(base)?.rank ?? rankIn(nsRank.value, base),
        est: estimates.value.get(base) ?? null,
        mine: props.state.gearRanks[base] ?? null,
        shown: m.visibility !== 'Hide',
        by: `${m.visibility === 'Hide' ? 'Hidden' : 'Shown'} by ${t ? sectionName.value.get(t) ?? t : 'no rule'}`
      }
    })
})
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding: 8px; }
.top { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
.chips { display: flex; flex-wrap: wrap; gap: 3px; }
.mine { color: var(--w-accent); }
.find { width: 10rem; }
.table { display: flex; flex-direction: column; gap: 1px; }
.row { display: grid; grid-template-columns: 22px minmax(0, 1fr) 5.5rem 9rem 5.5rem; align-items: center; gap: 8px; padding: 2px 4px; border-radius: var(--w-r-sm); }
.row:not(.head):hover { background: var(--w-panel-2); }
.head { font-size: var(--w-fs-xs); color: var(--w-dim); }
.name { font-size: var(--w-fs-sm); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.rank { font-size: var(--w-fs-xs); color: var(--w-dim); }
.rank[data-rank='1'] { color: var(--w-accent); }
.est { font-style: italic; }
.now { display: inline-flex; align-items: center; gap: 4px; }
</style>
