<template>
  <!-- PoE 2's Flasks and charms page (PoE 1's Flasks page, in NeverSink's
       terms): every flask and charm base, what the filter does with a white,
       a magic and a 20% quality one, and your choice: NeverSink's, always
       show, or always hide. Plus any of them from a quality up. -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-charms>
    <div :class="$style.top">
      <span class="text-xs w-dim">Any flask or charm from</span>
      <WSegmented :model-value="String(state.charms.quality ?? 'off')" :options="qualityOptions" data-loot2-charm-quality
        @update:model-value="v => store.setCharmQuality(v === 'off' ? null : Number(v))" />
      <span class="text-xs w-dim">quality</span>
      <WInfo text="Flasks and charms drop white or magic in PoE 2.
- **Show** or **Hide** a base here and it wins over NeverSink's flask and charm steps.
- **Quality**: any flask or charm with at least that quality shows, in NeverSink's look for its best charms.
- Uniques are never touched. Your own rules still win over this page." />
      <span class="grow" />
      <span class="text-xs w-faint">Checked at area level {{ area }}</span>
    </div>
    <WSkeleton v-if="!groups.length" :rows="4" />
    <section v-for="g in groups" :key="g.cls" :class="$style.group" :data-loot2-charm-group="g.cls">
      <div :class="$style.gh" data-no-item-tip="an item class, not an item">
        <span>{{ g.name }}</span><span :class="$style.n">{{ g.rows.length }}</span>
        <span class="grow" />
        <span :class="$style.cols" aria-hidden="true"><span>White</span><span>Magic</span><span>20%</span></span>
        <span :class="$style.pickHead" />
      </div>
      <div v-for="r in g.rows" :key="r.base" :class="$style.row" :data-loot2-charm="r.base">
        <WIcon :item="r.base" size="sm" />
        <span v-item-tip="{ name: r.base }" :class="$style.name">{{ r.base }}</span>
        <span class="grow" />
        <span :class="$style.cols">
          <i v-for="v in r.now" :key="v.key" :class="[v.shown ? 'fas fa-eye' : 'fas fa-eye-slash', v.shown ? $style.on : $style.off]" role="img"
            :aria-label="`${v.label}: ${v.shown ? 'shown' : 'hidden'}`" :title="`${v.label}: ${v.shown ? 'shown' : 'hidden'} by ${v.by}`" />
        </span>
        <WSegmented :model-value="state.charms.bases[r.base] ?? 'ns'" :options="PICKS" :class="$style.pick" :data-loot2-charm-pick="r.base"
          @update:model-value="v => store.setCharm(r.base, v === 'ns' ? null : v as CharmPick)" />
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon, WInfo, WSegmented, WSkeleton, vItemTip } from '../../ui'
import { CHARMS_TYPE, CHARM_CLASSES, QUALITY_STEPS } from './charms2'
import type { CharmPick } from './charms2'
import { poe2Lists } from './data2'
import { matchItem2 } from './match'
import type { ItemFacts2 } from './match'
import { facts2 } from './shadow/sweep'
import { RULE_TYPE } from '../rules'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{ store: Loot2Store, state: Poe2LootState }>()

const PICKS = [
  { value: 'ns', label: 'NeverSink', title: 'NeverSink\'s filter decides' },
  { value: 'Show', label: 'Show', icon: 'fas fa-eye', tone: 'up' as const, title: 'Always show it, white or magic' },
  { value: 'Hide', label: 'Hide', icon: 'fas fa-eye-slash', tone: 'down' as const, title: 'Always hide it, white or magic' }
]
const qualityOptions = [{ value: 'off', label: 'Off', title: 'No quality rule' }, ...QUALITY_STEPS.map(q => ({ value: String(q), label: `${q}%`, title: `Show any flask or charm with ${q}% quality or more` }))]
const NAMES: Record<string, string> = { 'Charms': 'Charms', 'Life Flasks': 'Life flasks', 'Mana Flasks': 'Mana flasks' }

const area = computed(() => props.store.areaLevel.value ?? 80)

function byWhom (type: string | null | undefined, sections: Map<string, string>): string {
  if (!type) return 'the game (no rule)'
  if (type === CHARMS_TYPE) return 'this page'
  if (type === RULE_TYPE) return 'your rule'
  return sections.get(type) ?? type
}

const groups = computed(() => {
  const lists = poe2Lists()
  const doc = props.store.doc.value
  if (!lists || !doc) return []
  const sections = new Map(props.store.sections.value.map(s => [s.type, s.name]))
  return CHARM_CLASSES.map(cls => {
    const bases = [...(lists.gear.get(cls) ?? [])].sort()
    const rows = bases.map(base => {
      const f = (rarity: 'Normal' | 'Magic', quality: number): ItemFacts2 => facts2({ name: base, baseType: base, itemClass: cls, rarity, itemLevel: 83, quality, identified: true, corrupted: false, mirrored: false, areaLevel: area.value })
      const now = [
        { key: 'white', label: 'White', facts: f('Normal', 0) },
        { key: 'magic', label: 'Magic', facts: f('Magic', 0) },
        { key: 'q20', label: 'White, 20% quality', facts: f('Normal', 20) }
      ].map(v => {
        const m = matchItem2(doc, v.facts)
        return { key: v.key, label: v.label, shown: m.visibility !== 'Hide', by: byWhom(m.final?.block.type, sections) }
      })
      return { base, now }
    })
    return { cls, name: NAMES[cls] ?? cls, rows }
  }).filter(g => g.rows.length)
})
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 10px; padding: 8px; }
.top { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.group { display: flex; flex-direction: column; gap: 2px; padding: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.gh { display: flex; align-items: baseline; gap: 6px; font-weight: 600; font-size: var(--w-fs-sm); padding-bottom: 4px; }
.n { font-size: var(--w-fs-xs); color: var(--w-dim); font-weight: 400; }
.cols { display: inline-grid; grid-template-columns: repeat(3, 3rem); justify-items: center; font-size: var(--w-fs-xs); color: var(--w-dim); font-weight: 400; }
.pickHead { width: 15rem; }
.row { display: flex; align-items: center; gap: 8px; padding: 2px 4px; border-radius: var(--w-r-sm); }
.row:hover { background: var(--w-panel-2); }
.name { font-size: var(--w-fs-sm); }
.on { color: var(--w-up, #7fbf6a); }
.off { color: var(--w-dim); opacity: 0.6; }
.pick { width: 15rem; flex: none; }
</style>
