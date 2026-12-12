<template>
  <div :class="$style.builder">
    <div class="flex items-center gap-2">
      <WField :model-value="rule.name" aria-label="Rule name" style="flex: 1; min-width: 0;" @update:model-value="v => rule.name = cleanValue(String(v)) || rule.name" />
      <WToggle v-model="rule.on" :title="rule.on ? 'Switch this rule off' : 'Switch it on'" />
      <button class="w-icon-btn" title="Remove this rule" aria-label="Remove this rule" @click="emit('delete')"><i class="fas fa-trash" /></button>
      <WInfo text="Goes above NeverSink's rules, so it wins for every item it catches." />
    </div>

    <div class="w-group-label" :class="$style.label">When the item is</div>
    <div v-for="(c, i) in rule.conditions" :key="i" :class="$style.cond">
      <span class="w-dim text-xs" :class="$style.condName">{{ kindAt(c.key)?.label ?? c.key }}</span>
      <span :class="$style.condValue">
        <template v-if="kindOf(c) === 'list'">
          <span class="flex flex-wrap gap-1">
            <WChip v-for="v in c.values" :key="v" v-item-tip="c.key === 'BaseType' ? { name: v } : null" clickable :title="`Remove ${v}`" @click="c.values = c.values.filter(x => x !== v)">{{ v }} <i class="fas fa-times w-faint" /></WChip>
          </span>
          <input class="w-input" :class="$style.input" :list="`${uid}-${c.key}`" :placeholder="c.key === 'Class' ? 'Add a class…' : c.key === 'HasExplicitMod' ? 'Add a mod name…' : 'Add a base type…'" :aria-label="`Add ${kindAt(c.key)?.label}`"
            @change="addValue(c, $event)" @keydown.enter="addValue(c, $event)">
          <datalist :id="`${uid}-${c.key}`">
            <option v-for="v in suggestions(c.key)" :key="v" :value="v" />
          </datalist>
          <div v-if="(c.key === 'BaseType' || c.key === 'Class') && unknownNames(c.key, c.values).length" class="text-xs" style="color: var(--w-warn);">
            Check the spelling of {{ unknownNames(c.key, c.values).join(', ') }}: the game refuses a whole filter over a name it doesn't know.
          </div>
        </template>
        <template v-else-if="kindOf(c) === 'number'">
          <span class="flex items-center gap-1">
            <select class="w-select" :value="c.op || '=='" :class="$style.select" style="width: 3.4rem;" aria-label="Compare" @change="c.op = ($event.target as HTMLSelectElement).value">
              <option v-for="op in NUMBER_OPS" :key="op" :value="op">{{ op }}</option>
            </select>
            <input class="w-input" type="number" :min="kindAt(c.key)?.min" :max="kindAt(c.key)?.max" :value="c.values[0]" :class="$style.input" style="width: 5rem;"
              :aria-label="kindAt(c.key)?.label" @change="c.values = [String(Math.round(Number(($event.target as HTMLInputElement).value)))]">
          </span>
        </template>
        <template v-else-if="kindOf(c) === 'rarity'">
          <span class="flex items-center gap-1">
            <select class="w-select" :value="c.op || '=='" :class="$style.select" style="width: 6.5rem;" aria-label="Rarity compare" @change="c.op = ($event.target as HTMLSelectElement).value">
              <option value="==">exactly</option>
              <option value="<=">up to</option>
              <option value=">=">at least</option>
            </select>
            <select class="w-select" :value="c.values[0]" :class="$style.select" aria-label="Rarity" @change="c.values = [($event.target as HTMLSelectElement).value]">
              <option v-for="r in RARITIES" :key="r" :value="r">{{ r }}</option>
            </select>
          </span>
        </template>
        <template v-else-if="kindOf(c) === 'bool'">
          <WSegmented :model-value="c.values[0] ?? 'False'" :options="[{ value: 'True', label: 'Yes' }, { value: 'False', label: 'No' }]" @update:model-value="v => c.values = [v]" />
        </template>
        <template v-else-if="kindOf(c) === 'tier'">
          <span class="flex items-center gap-1" role="group" aria-label="Item tier and up">
            <button v-for="t in ITEM_TIERS" :key="t" type="button" :class="[$style.tier, tierLit(c.op, Number(c.values[0]), t) && $style.tierOn]"
              :aria-pressed="tierLit(c.op, Number(c.values[0]), t)" :title="t === 5 ? 'Tier 5 only' : `Tier ${t} and up`"
              @click="c.op = '>='; c.values = [String(t)]">T{{ t }}</button>
          </span>
        </template>
        <template v-else-if="kindOf(c) === 'influence'">
          <select class="w-select" :value="c.values[0]" :class="$style.select" aria-label="Influence" @change="c.values = [($event.target as HTMLSelectElement).value]">
            <option value="None">None</option>
            <option v-for="inf in INFLUENCES" :key="inf" :value="inf">{{ inf }}</option>
          </select>
        </template>
      </span>
      <button class="w-icon-btn" :title="`Remove ${kindAt(c.key)?.label ?? c.key}`" :aria-label="`Remove ${kindAt(c.key)?.label ?? c.key}`" @click="rule.conditions.splice(i, 1)"><i class="fas fa-times" /></button>
    </div>
    <select class="w-select" :class="$style.select" value="" aria-label="Add a condition" style="align-self: flex-start;" @change="addCondition($event)">
      <option value="" disabled>+ condition…</option>
      <option v-for="k in addable" :key="k.key" :value="k.key">{{ k.label }}</option>
    </select>

    <div v-if="problem" class="text-xs" style="color: var(--w-warn);"><i class="fas fa-exclamation-triangle" /> {{ problem }}. The rule is left out until then.</div>
    <div v-else-if="!poe2 || testCatches" class="text-xs w-dim" data-rule-catches>
      Catches {{ catches.count }} of {{ catches.total }} test items {{ testCatches ? testAt : TEST_AT }}<template v-if="catches.examples.length">: {{ catches.examples.join(', ') }}</template>.
    </div>

    <div class="w-group-label" :class="$style.label">Show it like</div>
    <StyleEditor :look="rule.patch" :visibility="rule.visibility" :preview-text="previewText" :copy-from="copyFrom" :own-folder="poe2"
      @patch="p => rule.patch = { ...rule.patch, ...p }" @visibility="v => rule.visibility = v" />
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WChip, WField, WInfo, WSegmented, WToggle, vItemTip } from '../ui'
import StyleEditor from './StyleEditor.vue'
import type { FilterCondition, FilterDoc } from './parse'
import { readStyle } from './edits'
import { ownActions } from './look'
import type { StylePatch } from './edits'
import { CONDITION_KINDS, INFLUENCES, ITEM_TIERS, NUMBER_OPS, POE2_CONDITION_KINDS, RARITIES, RULE_TYPE, cleanValue, conditionKind, knownValues, nameCheck, newCondition, ruleProblem, ruleTier, tierLit } from './rules'
import type { NameCheck } from './rules'
import type { OwnRule } from './rules'
import { everyDrop } from './drops'
import { gearDrops2 } from './step-pile'
import { baseFactsVersion } from './base-facts'
import { isPoe2Loot } from './loot-game'
import { matchItem } from './match'
import { groupName } from './groups'
import { ruleLabel } from './parse'

const props = defineProps<{
  // PoE 1's or PoE 2's store: only its filter as it is now is read.
  store: { doc: { readonly value: FilterDoc | null } }
  rule: OwnRule
  // PoE 2's editor: PoE 2's conditions and names, no PoE 1 test drops.
  poe2?: boolean
  checkNames?: (doc: FilterDoc | null) => NameCheck
  // PoE 2's test items (its item data's samples): the rule's catch count.
  testCatches?: (doc: FilterDoc, tier: string) => { count: number, total: number, examples: string[] }
  // Where they drop, for the line ("at area level 80").
  testAt?: string
}>()

const emit = defineEmits<{ (e: 'delete'): void }>()

const uid = `rb${Math.random().toString(36).slice(2, 8)}`
// The shared editor in PoE 2 takes PoE 2's conditions too.
const game2 = props.poe2 || isPoe2Loot()
const kinds = game2 ? POE2_CONDITION_KINDS : CONDITION_KINDS
// Pretend map drops: PoE 1's drop table at T16; PoE 2's gear, flasks, charms
// and waystones at area level 80 (every third base, so a change stays quick).
// The old PoE 2 editor counts its own samples (testCatches).
const TEST_AT = game2 ? 'at area level 80' : 'at T16'
const TEST_SET1 = props.poe2 || game2 ? [] : everyDrop(83)
// PoE 2's base table loads with the filter: read again once it's in.
let set2: { v: number, drops: ReturnType<typeof gearDrops2> } | null = null
function testSet () {
  if (!game2 || props.poe2) return TEST_SET1
  const v = baseFactsVersion()
  if (set2?.v !== v) set2 = { v, drops: gearDrops2(80).filter((_, i) => i % 3 === 0) }
  return set2.drops
}

function kindAt (key: string) {
  return conditionKind(key, kinds)
}

function kindOf (c: FilterCondition) {
  return kindAt(c.key)?.input ?? 'list'
}

// Lists and yes/no conditions once each; numbers can repeat (a range).
const addable = computed(() => kinds.filter(k => k.input === 'number' || !props.rule.conditions.some(c => c.key === k.key)))

function addCondition (e: Event) {
  const el = e.target as HTMLSelectElement
  if (el.value) props.rule.conditions.push(newCondition(el.value, kinds))
  el.value = ''
}

function addValue (c: FilterCondition, e: Event) {
  const el = e.target as HTMLInputElement
  const v = cleanValue(el.value)
  if (v && !c.values.includes(v)) c.values = [...c.values, v]
  el.value = ''
}

const known = computed(() => ({
  Class: knownValues(props.store.doc.value, 'Class'),
  BaseType: knownValues(props.store.doc.value, 'BaseType')
}))

const names = computed(() => (props.checkNames ?? nameCheck)(props.store.doc.value))
function unknownNames (key: 'BaseType' | 'Class', values: string[]): string[] {
  return values.filter(v => !names.value(key, v))
}

function suggestions (key: string): string[] {
  return key === 'Class' ? known.value.Class : key === 'BaseType' ? known.value.BaseType : []
}

const problem = computed(() => ruleProblem(props.rule, names.value, kinds))

// How much of a pretend map's loot the rule catches, in the filter as it is.
const catches = computed(() => {
  const doc = props.store.doc.value
  const set = testSet()
  const none = { count: 0, total: set.length, examples: [] as string[] }
  if (!doc || problem.value || !props.rule.on) return none
  const tier = ruleTier(props.rule)
  if (props.testCatches) return props.testCatches(doc, tier)
  if (props.poe2) return none
  const hit = set.filter(d => {
    const b = matchItem(doc, d.facts).final?.block
    return b?.type === RULE_TYPE && b.tier === tier
  })
  const names = hit.map(d => `${d.facts.rarity === 'Normal' || !d.facts.rarity || d.facts.itemClass === 'Stackable Currency' ? '' : `${d.facts.rarity.toLowerCase()} `}${d.facts.baseType ?? d.label}`)
  return { count: hit.length, total: set.length, examples: [...new Set(names)].slice(0, 4) }
})

const previewText = computed(() => props.rule.conditions.find(c => c.key === 'BaseType')?.values[0] ?? props.rule.name)

// Looks to copy: every shown tier of the filter, by group.
const copyFrom = computed(() => {
  const doc = props.store.doc.value
  const out: Array<{ tier: string, look: StylePatch }> = []
  const seen = new Set<string>()
  for (const b of doc?.blocks ?? []) {
    if (b.disabled || b.visibility === 'Hide' || !b.type || !b.tier || b.type.startsWith('woke->')) continue
    const label = b.tier.startsWith('#') ? `${groupName(b.type)}, line ${b.line}` : ruleLabel(b.type, b.tier)
    if (seen.has(label)) continue
    seen.add(label)
    out.push({ tier: label, look: readStyle(ownActions(b)) })
  }
  return out
})
</script>

<style module>
.tier { min-width: 2rem; padding: 2px 0; border: 1px solid var(--w-line); background: var(--w-panel-2); color: var(--w-dim); font-size: var(--w-fs-sm, 12px); cursor: pointer; }
.tier:hover { border-color: var(--w-line-strong); color: var(--w-fg); }
.tierOn, .tierOn:hover { border-color: var(--w-accent); background: var(--w-accent); color: var(--w-accent-fg); font-weight: 600; }
.builder {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.label {
  padding: 8px 0 0;
}
.cond {
  display: grid;
  grid-template-columns: 5.5rem minmax(0, 1fr) auto;
  gap: 6px;
  align-items: start;
  padding: 4px 0;
  border-bottom: 1px solid var(--w-line-soft);
}
.condName {
  padding-top: 4px;
}
.condValue {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}
.input {
  background: var(--w-panel-2);
  color: var(--w-fg);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  padding: 2px 6px;
  font-size: var(--w-fs-sm);
  min-width: 0;
}
.select {
  background: var(--w-panel-2);
  color: var(--w-fg);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  padding: 2px 4px;
  font-size: var(--w-fs-sm);
}
</style>
