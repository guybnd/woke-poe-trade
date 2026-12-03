<template>
  <!-- One NeverSink group: its steps on the shared ruler (PoE 1's LootRuler,
       Guy's "Track and tags"), worst on the left, each with its eye; a click
       on a step's tag opens it below: its look and the items it takes. -->
  <section :class="$style.section" :data-loot2-section="section.type">
    <header :class="$style.head">
      <span :class="$style.name">{{ section.name }}</span>
      <span class="w-faint text-xs">{{ shownCount }} of {{ section.steps.length }} shown</span>
      <span class="grow" />
      <span v-if="mine" class="text-xs" :class="$style.mine" :title="`${mine} change${mine === 1 ? '' : 's'} of yours in this section`"><i class="fas fa-user" aria-hidden="true" /> {{ mine }}</span>
    </header>
    <LootRuler :segs="segs" :joins="joins" :needles="needles" @eye="onEye" @tag="onTag" />
    <div v-if="open" :class="$style.step" :data-loot2-step="open.key">
      <div :class="$style.stepHead">
        <span v-item-tip="{ name: sampleText(open) }"><LabelPreview :text="sampleText(open)" :actions="open.actions" :visibility="open.visibility" :scale="1.15" /></span>
        <span class="grow" />
        <span v-if="open.disabled" class="text-xs w-faint">Off at this strictness</span>
        <WButton v-else size="sm" variant="ghost" :icon="open.visibility === 'Hide' ? 'fas fa-eye' : 'fas fa-eye-slash'" @click="flip(open)">{{ open.visibility === 'Hide' ? 'Show' : 'Hide' }}</WButton>
        <WButton v-if="changedVis(open)" size="sm" variant="ghost" icon="fas fa-undo" :title="`Back to NeverSink's ${nsVis(open) ?? 'choice'}`" @click="store.setVis(open, null)">NeverSink's</WButton>
        <WButton size="sm" variant="ghost" icon="fas fa-palette" :aria-pressed="styling" data-loot2-style-step
          :title="styling ? 'Close the style editor' : 'Change the look of this step: size, colours, sound, beam and map icon'" @click="styling = !styling">Style</WButton>
        <WButton v-if="state.looks[open.key]" size="sm" variant="ghost" icon="fas fa-undo" title="Back to NeverSink's look for this step" data-loot2-look-reset @click="store.resetStepLook(open.key)">NeverSink's look</WButton>
      </div>
      <StyleEditor v-if="styling" :look="ownLook(open)" visibility="Show" :preview-text="sampleText(open)" :source="store.sourceLook(open)"
        :copy-from="copyFrom" look-only game-sounds data-loot2-style-editor data-no-item-tip="the look's sample label: the item has its tooltip on the label above" @patch="p => store.setStepLook(open!, p)" />
      <div v-if="open.when" class="w-faint text-xs" :class="$style.when" :title="open.when">{{ open.when }}</div>
      <div v-if="items.length" :class="$style.items">
        <button v-for="base in items" :key="base" type="button" :class="[$style.item, { [$style.moved]: movedHere(base) }]" v-item-tip="{ name: base }"
          :title="movedHere(base) ? 'You moved it here. Click to move it again' : 'Click to move it to another step'" @click="moveMenu($event, base)">
          <WIcon :item="base" size="sm" />
          <span>{{ base }}</span>
        </button>
      </div>
      <div v-else class="w-faint text-xs">No item list: this step takes items by its conditions.</div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import LootRuler from '../LootRuler.vue'
import LabelPreview from '../LabelPreview.vue'
import StyleEditor from '../StyleEditor.vue'
import { readStyle } from '../edits'
import type { StylePatch } from '../edits'
import { ownActions } from '../look'
import { labelCss } from '../label-style'
import type { RulerSeg } from '../price-scale'
import type { RulerJoin, RulerNeedle } from '../LootRuler.vue'
import { usePoeninja } from '@/web/background/Prices'
import { smallLabel, toSmall } from '../../ui/small-unit'
import { priceLayout, priceText, stepPrice } from './price-ruler'
import { WButton, WIcon, openMenu, vItemTip } from '../../ui'
import type { Section2, Step2 } from './sections'
import { canTakeItems, stepItems } from './store'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{
  section: Section2
  store: Loot2Store
  state: Poe2LootState
  // A step to open first (Alt+F's "Open in editor").
  focusTier?: string | null
  // Alt+F: the item's needle on the ruler, by its poe.ninja price.
  needleItem?: string | null
}>()

// Prices from poe.ninja (Guy's pick B): each step as wide as its items' prices.
const ninja = usePoeninja()
ninja.queuePricesFetch()
// One look per name for each price download: a miss searches every row.
let priceMemo = new Map<string, number | null>()
let memoAt: number | null = null
const priceOf = (name: string): number | null => {
  if (name === 'Chaos Orb') return 1
  if (memoAt !== ninja.updatedAt.value) { priceMemo = new Map(); memoAt = ninja.updatedAt.value }
  let p = priceMemo.get(name)
  if (p === undefined) {
    p = ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
    priceMemo.set(name, p)
  }
  return p
}

// Worst on the left, as PoE 1's rulers run cheap to pricey.
const ordered = computed(() => [...props.section.steps].reverse())
const openKey = ref<string | null>(props.focusTier ? `${props.section.type}|${props.focusTier}` : null)
const open = computed(() => props.section.steps.find(s => s.key === openKey.value) ?? null)
const items = computed(() => open.value ? stepItems(props.section, open.value) : [])
// The step's Style editor (PoE 1's tier editor), open below its tag.
const styling = ref(false)
// A step's own look, before the Style page's strip.
const ownLook = (s: Step2): StylePatch => readStyle(ownActions(s.blocks.find(b => !b.disabled) ?? s.blocks[0]))
const copyFrom = computed(() => props.section.steps.filter(s => s !== open.value).map(s => ({ tier: s.tier, look: ownLook(s), label: s.name })))

const shownCount = computed(() => props.section.steps.filter(s => s.visibility !== 'Hide' && !s.disabled).length)
const mine = computed(() => props.section.steps.filter(s => props.state.vis[s.key]).length +
  props.section.steps.filter(s => props.state.looks[s.key]).length +
  props.state.moves.filter(m => m.type === props.section.type).length)

// Read the prices' age too, so the ruler follows new prices.
const layout = computed(() => {
  if (ninja.updatedAt.value == null) return null
  return priceLayout(ordered.value.map(s => stepPrice(props.section, s, priceOf)))
})
const money = (chaos: number) => priceText(chaos, ninja.xchgRate.value, toSmall, smallLabel())
const joins = computed<RulerJoin[]>(() => layout.value?.joins.map(j => ({ x: j.x, text: money(j.chaos) })) ?? [])
const needles = computed<RulerNeedle[]>(() => {
  const name = props.needleItem
  const l = layout.value
  if (!name || !l) return []
  const p = priceOf(name)
  // In the step that takes it (the one Alt+F opened), never a neighbour's.
  const step = ordered.value.findIndex(s => s.tier === props.focusTier)
  return p != null && p > 0 && step >= 0 ? [{ x: l.xOf(p, step), label: money(p) }] : []
})

const segs = computed<RulerSeg[]>(() => {
  const n = ordered.value.length || 1
  const spans = layout.value?.spans
  return ordered.value.map((s, i) => {
    const css = labelCss(s.actions)
    const hidden = s.visibility === 'Hide' || s.disabled
    return {
      key: i,
      a: spans ? spans[i].a : (i / n) * 100,
      b: spans ? spans[i].b : ((i + 1) / n) * 100,
      name: s.name,
      css: { background: css.background, color: css.color, borderColor: css.border },
      off: hidden,
      cur: s.key === openKey.value,
      title: `${s.name}: ${s.disabled ? 'off at this strictness' : s.visibility === 'Hide' ? 'hidden' : 'shown'}${props.state.vis[s.key] ? ' (your change)' : ''}`,
      eye: s.disabled ? undefined : { on: !hidden, label: `${hidden ? 'Show' : 'Hide'} ${s.name}`, title: hidden ? 'Hidden: click to show' : 'Shown: click to hide' },
      clickable: true,
      tagAttrs: { 'data-loot2-tag': s.key }
    }
  })
})

const stepAt = (k: number) => ordered.value[k]

function onEye (k: number) {
  const s = stepAt(k)
  if (s) flip(s)
}

function onTag (k: number) {
  const s = stepAt(k)
  if (s) openKey.value = openKey.value === s.key ? null : s.key
}

function nsVis (s: Step2) {
  return props.store.source.value?.blocks.find(b => b.type === s.type && b.tier === s.tier && !b.disabled)?.visibility ?? null
}
const changedVis = (s: Step2) => props.state.vis[s.key] != null

function flip (s: Step2) {
  props.store.setVis(s, s.visibility === 'Hide' ? 'Show' : 'Hide')
}

function sampleText (s: Step2) {
  return stepItems(props.section, s)[0] ?? s.bases[0] ?? props.section.name
}

const movedHere = (base: string) => props.state.moves.some(m => m.type === props.section.type && m.base === base && m.to === open.value?.tier)

function moveMenu (e: MouseEvent, base: string) {
  const from = open.value
  const entries = props.section.steps
    .filter(s => s !== from && canTakeItems(s))
    .map(s => ({ label: `Move to ${s.name}${s.visibility === 'Hide' ? ' (hidden)' : ''}`, action: () => props.store.moveItem(props.section.type, base, s.tier) }))
  openMenu(e, entries)
}
</script>

<style module>
.section { display: flex; flex-direction: column; gap: 6px; padding: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.head { display: flex; align-items: baseline; gap: 8px; }
.name { font-weight: 600; }
.mine { color: var(--w-accent); }
.step { display: flex; flex-direction: column; gap: 6px; padding: 6px; border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.stepHead { display: flex; align-items: center; gap: 6px; }
.when { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.items { display: flex; flex-wrap: wrap; gap: 4px; }
.item { display: inline-flex; align-items: center; gap: 4px; padding: 2px 6px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); color: var(--w-text); font-size: var(--w-fs-xs); cursor: pointer; }
.item:hover { border-color: var(--w-accent); }
.moved { border-color: var(--w-accent); }
</style>
