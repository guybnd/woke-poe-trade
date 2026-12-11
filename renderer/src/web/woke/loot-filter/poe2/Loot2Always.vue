<template>
  <!-- PoE 2's Always on page (PoE 1's Always on, pick A1 + tidy-up C): what
       Strictness doesn't decide, by loot class, with yours marked and a
       Reset on them. Read from NeverSink's softest and strictest files with
       your changes on top. -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-always>
    <div :class="$style.head">
      <span :class="$style.title">Always on</span>
      <WInfo text="Strictness doesn't decide these.
- **Shown**: still shown at Uber plus strict.
- **Hidden**: already hidden at Soft.
- **Yours**: a step you showed or hid, your rules, and the Charms page." />
      <div class="flex gap-1" role="tablist" aria-label="Always on">
        <button v-for="t in TABS" :key="t.id" type="button" role="tab" :aria-selected="tab === t.id" :class="$style.tab" :data-loot2-always-tab="t.id" :title="t.title" @click="tab = t.id">
          <i :class="t.icon" aria-hidden="true" />{{ count(t.id) }}<span v-if="mine(t.id)" :class="$style.yours"> · {{ mine(t.id) }} yours</span>
        </button>
      </div>
      <span class="grow" />
      <WChip clickable :active="only" :aria-pressed="only" title="Only what you set yourself" data-loot2-always-mine @click="only = !only"><i class="fas fa-user" aria-hidden="true" /> Yours</WChip>
      <WField v-model="query" type="search" icon="fas fa-search" placeholder="Find" label="Find in Always on" :class="$style.find" data-loot2-always-search />
    </div>
    <SafetyNetControl :on="state.safety.on" :line="state.safety.minDiv" suffix="div" step="0.05" label="Safety net value in divines" :caught="netCaught" data-goto-spot="poe2-safety" :info="NET_INFO"
      @update:on="v => store.setSafety({ on: v })" @update:line="v => store.setSafety({ minDiv: v })" />
    <WSkeleton v-if="loading" :rows="4" />
    <WBanner v-else-if="failed">Couldn't read NeverSink's other strictness levels: {{ failed }}</WBanner>
    <template v-else>
      <WEmpty v-if="!groups.length" :icon="tab === 'shown' ? 'fas fa-eye' : 'fas fa-eye-slash'">{{ only ? 'Nothing of yours here.' : 'Nothing here.' }}</WEmpty>
      <section v-for="g in groups" :key="g.cls" :class="$style.group" :data-loot2-always-group="g.cls">
        <div :class="$style.gh" data-no-item-tip="a loot class's name, not an item"><span>{{ g.name }}</span><span :class="$style.n">{{ g.rows.length }}</span></div>
        <div v-for="r in g.rows" :key="r.key" :class="$style.row" :data-loot2-always-row="r.key">
          <i :class="[r.mine ? 'fas fa-user' : 'fas fa-filter', $style.why, { [$style.whyMine]: r.mine }]" role="img" :title="r.why" :aria-label="r.why" />
          <WIcon v-if="r.item" :item="r.item" size="sm" fallback="fas fa-square" />
          <button v-if="r.item && r.kind === 'charm'" v-item-tip="{ name: r.item }" type="button" :class="$style.name" :title="`${r.why}. Click to open the page`" @click="emit('page', 'charms')">{{ r.name }}</button>
          <button v-else type="button" :class="$style.name" data-no-item-tip="a filter step's or rule's name" :title="`${r.why}. Click to open it`" @click="open(r)">{{ r.name }}</button>
          <span v-if="r.item && r.kind === 'step'" v-item-tip="{ name: r.item }" class="w-faint text-xs" :class="$style.first">{{ r.item }}</span>
          <span class="grow" />
          <span v-if="r.count != null && r.count > 1" class="w-faint text-xs" :title="`${r.count} items in this step`">{{ r.count }}</span>
          <button v-if="r.mine" type="button" class="w-icon-btn" :title="resetTitle(r)" :aria-label="`Reset ${r.name}`" data-loot2-always-reset @click="reset(r)"><i class="fas fa-undo" aria-hidden="true" /></button>
        </div>
      </section>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, shallowRef, watch } from 'vue'
import { WBanner, WChip, WEmpty, WField, WIcon, WInfo, WSkeleton, vItemTip } from '../../ui'
import type { FilterDoc } from '../parse'
import { RULE_TYPE } from '../rules'
import { CLASSES2 } from './sections'
import { LEVELS_COUNT } from './levels'
import { alwaysRows2 } from './always2'
import type { AlwaysRow2, AlwaysTab } from './always2'
import type { Loot2Store } from './store'
import SafetyNetControl from '../SafetyNetControl.vue'
import type { Poe2LootState } from './edits'

const props = defineProps<{ store: Loot2Store, state: Poe2LootState }>()
const emit = defineEmits<{
  (e: 'open', at: { type: string, tier: string }): void
  (e: 'page', id: string): void
}>()

const TABS: Array<{ id: AlwaysTab, icon: string, title: string }> = [
  { id: 'shown', icon: 'fas fa-eye', title: 'Shown at every strictness' },
  { id: 'hidden', icon: 'fas fa-eye-slash', title: 'Hidden at every strictness' }
]
const NET_INFO = 'One rule at the top of your filter for anything poe.ninja prices at this many divines or more that the rest of the filter would hide: white on red, a short red beam and an alert sound.\n- Uniques go by their base; cheap currency counts as a stack.\n- Nothing is written until poe.ninja has real prices for the league.'
// The safety net (safety2.ts): what it shows in the file right now.
const netCaught = computed(() => {
  const n = props.store.netCount.value
  return n ? `${n} hidden item${n === 1 ? '' : 's'} caught right now` : 'nothing caught right now (needs poe.ninja prices)'
})
const tab = ref<AlwaysTab>('shown')
const only = ref(false)
const query = ref('')

// NeverSink's softest and strictest files, read when the version or style changes.
const soft = shallowRef<FilterDoc | null>(null)
const strict = shallowRef<FilterDoc | null>(null)
const loading = ref(true)
const failed = ref<string | null>(null)
watch(() => `${props.state.ns.version ?? ''}|${props.state.ns.style}`, async () => {
  const a = props.store.levelSource(0)
  const b = props.store.levelSource(LEVELS_COUNT - 1)
  if (!a || !b) { loading.value = !props.state.ns.version; return }
  loading.value = true
  failed.value = null
  try {
    const [s0, s6] = await Promise.all([a, b])
    soft.value = s0
    strict.value = s6
  } catch (e) {
    failed.value = e instanceof Error ? e.message : String(e)
  } finally {
    loading.value = false
  }
}, { immediate: true })

// Your changes on top; editsKey makes them follow every change of yours.
const rows = computed(() => {
  props.store.editsKey.value.toString()
  return alwaysRows2(strict.value ? props.store.withMine(strict.value) : null, soft.value ? props.store.withMine(soft.value) : null, props.state)
})
const count = (t: AlwaysTab) => rows.value.filter(r => r.tab === t).length
const mine = (t: AlwaysTab) => rows.value.filter(r => r.tab === t && r.mine).length

const CLASS_NAMES = new Map<string, string>([['own', 'Your rules'], ...CLASSES2.map(k => [k.id, k.name] as [string, string])])
const groups = computed(() => {
  const q = query.value.trim().toLowerCase()
  const shown = rows.value.filter(r => r.tab === tab.value && (!only.value || r.mine) &&
    (!q || r.name.toLowerCase().includes(q) || (r.item ?? '').toLowerCase().includes(q)))
  const order = ['own', ...CLASSES2.map(k => k.id)]
  return order.map(cls => ({ cls, name: CLASS_NAMES.get(cls) ?? cls, rows: shown.filter(r => r.cls === cls) })).filter(g => g.rows.length)
})

function open (r: AlwaysRow2) {
  if (r.kind === 'rule' && r.ruleId != null) emit('open', { type: RULE_TYPE, tier: `r${r.ruleId}` })
  else if (r.kind === 'charmQuality') emit('page', 'charms')
  else if (r.at) emit('open', r.at)
}

function resetTitle (r: AlwaysRow2): string {
  switch (r.kind) {
    case 'rule': return 'Switch your rule off'
    case 'charm': return 'Back to NeverSink for this base'
    case 'charmQuality': return 'Turn the quality rule off'
    default: return 'Back to what NeverSink does at each strictness'
  }
}

function reset (r: AlwaysRow2) {
  if (r.kind === 'step' && r.at) props.store.setVis({ key: `${r.at.type}|${r.at.tier}`, type: r.at.type, tier: r.at.tier } as Parameters<Loot2Store['setVis']>[0], null)
  else if (r.kind === 'rule') {
    const rule = props.state.rules.find(x => x.id === r.ruleId)
    if (rule) rule.on = false
  } else if (r.kind === 'charm' && r.item) props.store.setCharm(r.item, null)
  else if (r.kind === 'charmQuality') props.store.setCharmQuality(null)
}
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding: 8px; }
.head { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
.title { font-weight: 600; }
.tab { display: inline-flex; align-items: center; gap: 5px; padding: 2px 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: none; color: var(--w-dim); font-size: var(--w-fs-sm); cursor: pointer; }
.tab[aria-selected='true'] { border-color: var(--w-accent); color: var(--w-text); background: var(--w-panel-2); }
.yours { color: var(--w-accent); }
.find { width: 10rem; }
.group { display: flex; flex-direction: column; gap: 1px; padding: 6px 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.gh { display: flex; align-items: baseline; gap: 6px; font-weight: 600; font-size: var(--w-fs-sm); padding-bottom: 3px; }
.n { font-size: var(--w-fs-xs); color: var(--w-dim); font-weight: 400; }
.row { display: flex; align-items: center; gap: 6px; padding: 2px 4px; border-radius: var(--w-r-sm); min-width: 0; }
.row:hover { background: var(--w-panel-2); }
.why { width: 14px; text-align: center; color: var(--w-dim); font-size: var(--w-fs-xs); }
.whyMine { color: var(--w-accent); }
.name { background: none; border: 0; padding: 0; color: var(--w-text); font-size: var(--w-fs-sm); cursor: pointer; text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.name:hover { color: var(--w-accent); }
.first { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
