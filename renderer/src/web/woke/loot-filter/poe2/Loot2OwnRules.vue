<template>
  <!-- PoE 2's own rules (Guy's lf-pages pick A, 2026-12-01): PoE 1's Your
       rules page with PoE 2's conditions. The list on the left, the builder
       on the right; they go above NeverSink's rules, first one wins. -->
  <div :class="$style.wrap" data-loot2-own>
    <div :class="$style.list" class="w-scroll">
      <div class="flex items-center gap-2" :class="$style.head">
        <span :class="$style.title">Your rules</span>
        <span class="w-faint text-xs">top of the filter, first one wins</span>
        <span class="grow" />
        <WButton size="sm" variant="ghost" icon="fas fa-plus" title="Make a rule from any conditions, ahead of everything else" data-loot2-new-rule @click="newOwnRule">New rule</WButton>
      </div>
      <WEmpty v-if="!state.rules.length" icon="fas fa-sliders-h">No rules of your own yet. Make one to show, hide or restyle anything by its conditions.</WEmpty>
      <button v-for="r in state.rules" :key="r.id" type="button" class="w-focusable" :class="[$style.row, { [$style.active]: r.id === editingId, [$style.off]: !r.on || problemOf(r) }]"
        data-no-item-tip="a rule's name, not an item" :data-loot2-rule-row="r.id" @click="editingId = r.id" @contextmenu="ruleMenu($event, r)">
        <span :class="$style.name" :title="r.name">{{ r.name }}</span>
        <LabelPreview :text="r.conditions.find(c => c.key === 'BaseType')?.values[0] ?? r.name" :style-override="r.patch" :visibility="r.visibility" style="max-width: 100%; overflow: hidden;" />
        <span class="w-trunc text-xs w-dim">
          <span v-if="problemOf(r)" style="color: var(--w-warn);">{{ problemOf(r) }}</span>
          <template v-else>{{ r.on ? '' : 'off · ' }}{{ ruleSummary(r, POE2_CONDITION_KINDS) }}</template>
        </span>
      </button>
    </div>
    <div :class="$style.side" class="w-scroll">
      <RuleBuilder v-if="editing" :key="editing.id" :store="store" :rule="editing" poe2 :check-names="poe2NameCheck"
        :test-catches="testCatches" :test-at="`at area level ${CATCH_AREA_LEVEL2}`" @delete="deleteRule(editing)" />
      <WEmpty v-else icon="fas fa-sliders-h">Pick a rule to change it, or make a new one.</WEmpty>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { WButton, WEmpty, openMenu, toast } from '../../ui'
import LabelPreview from '../LabelPreview.vue'
import RuleBuilder from '../RuleBuilder.vue'
import { POE2_CONDITION_KINDS, newRule, ruleProblem, ruleSummary } from '../rules'
import type { OwnRule } from '../rules'
import { poe2NameCheck } from './names2'
import { poe2Samples } from './data2'
import { CATCH_AREA_LEVEL2, ruleCatches2 } from './rule-catch2'
import type { FilterDoc } from '../parse'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{
  store: Loot2Store
  state: Poe2LootState
  // Alt+F's "Open editor" on an item one of your rules takes.
  focusId?: number | null
}>()

const editingId = ref<number | null>(props.focusId ?? props.state.rules[0]?.id ?? null)
watch(() => props.focusId, (id) => { if (id != null) editingId.value = id })
const editing = computed(() => props.state.rules.find(r => r.id === editingId.value) ?? null)
const names = computed(() => poe2NameCheck(props.store.doc.value))
const problemOf = (r: OwnRule) => ruleProblem(r, names.value, POE2_CONDITION_KINDS)
// One of every item the data knows: none until the item data is in (read
// again as the filter changes, which it does once loaded).
const testCatches = computed(() => {
  if (!props.store.doc.value) return undefined
  const samples = poe2Samples()
  return samples.length ? (doc: FilterDoc, tier: string) => ruleCatches2(doc, tier, samples) : undefined
})

function newOwnRule () {
  const rule = newRule(props.store.nextRuleId(), props.state.rules.length + 1)
  props.state.rules = [rule, ...props.state.rules]
  editingId.value = rule.id
  toast('New rule at the top of your filter', { undo: () => props.store.undoStep() })
}

function deleteRule (r: OwnRule) {
  props.state.rules = props.state.rules.filter(x => x.id !== r.id)
  if (editingId.value === r.id) editingId.value = props.state.rules[0]?.id ?? null
  toast(`Deleted ${r.name}`, { undo: () => props.store.undoStep() })
}

function moveRule (r: OwnRule, dir: -1 | 1) {
  const list = [...props.state.rules]
  const i = list.findIndex(x => x.id === r.id)
  const j = i + dir
  if (i < 0 || j < 0 || j >= list.length) return
  ;[list[i], list[j]] = [list[j], list[i]]
  props.state.rules = list
}

function ruleMenu (e: MouseEvent, r: OwnRule) {
  openMenu(e, [
    { label: r.on ? 'Switch off' : 'Switch on', icon: r.on ? 'fas fa-toggle-off' : 'fas fa-toggle-on', action: () => { r.on = !r.on } },
    { label: 'Move up (wins over the ones below)', icon: 'fas fa-arrow-up', action: () => moveRule(r, -1) },
    { label: 'Move down', icon: 'fas fa-arrow-down', action: () => moveRule(r, 1) },
    { label: 'Duplicate', icon: 'far fa-clone', action: () => { const copy: OwnRule = { ...JSON.parse(JSON.stringify(r)), id: props.store.nextRuleId(), name: `${r.name} (copy)` }; props.state.rules = [...props.state.rules, copy]; editingId.value = copy.id } },
    { separator: true },
    { label: 'Remove', icon: 'fas fa-trash', danger: true, action: () => deleteRule(r) }
  ])
}
</script>

<style module>
.wrap { display: flex; flex: 1 1 auto; min-height: 0; min-width: 0; }
.list { flex: 1 1 auto; min-width: 0; padding: 8px; display: flex; flex-direction: column; gap: 4px; overflow-y: auto; }
.side { flex: 0 0 22rem; border-left: 1px solid var(--w-line); padding: 10px 8px; display: flex; flex-direction: column; gap: 8px; overflow-y: auto; }
.head { padding-bottom: 4px; }
.title { font-family: var(--w-head); font-size: var(--w-fs-lg); }
.row {
  display: grid;
  grid-template-columns: 6rem 9rem minmax(0, 1fr);
  gap: 8px;
  align-items: center;
  padding: 6px 8px;
  background: var(--w-panel-2);
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
  color: var(--w-fg);
  text-align: left;
  cursor: pointer;
}
.row:hover { border-color: var(--w-line); }
.active { background: var(--w-accent-soft); border-color: var(--w-line-strong); }
.name { font-size: var(--w-fs-sm); color: var(--w-dim); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.off { opacity: 0.5; text-decoration: line-through; }
</style>
