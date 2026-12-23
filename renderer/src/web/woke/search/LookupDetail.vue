<template>
  <div>
    <div v-item-tip="card.tip ?? itemRefFromName(card.title ?? card.name)" :class="$style.title">
      <WIcon v-if="isImageIcon(card.icon)" :src="card.icon" size="lg" />
      <i v-else :class="card.icon" />
      <span>{{ card.title ?? card.name }}</span>
    </div>
    <!-- The palette's own block under the title (a PoE 2 item card's price rows). -->
    <slot />
    <div v-for="(section, i) in card.sections" :key="i" :class="$style.section">
      <div v-if="section.label" :class="$style.label">{{ section.label }}</div>
      <div v-if="section.fields" :class="$style.fields">
        <label v-for="f in section.fields" :key="f.label" class="w-chip" :class="[$style.field, { on: f.value != null }]" :data-card-field="f.label">{{ f.label }}
          <input type="number" min="1" :max="f.max" placeholder="any" :value="f.value ?? ''" @change="setField(f, $event)" @keydown="fieldKey">
        </label>
      </div>
      <TipInline v-if="section.tip" :model="section.tip" :at="section.tipAt" @level="l => tipLevel = l" />
      <p v-for="(t, j) in section.text ?? []" :key="'t' + j" class="w-dim" :class="$style.text">{{ t }}</p>
      <div v-for="(row, j) in shownRows(section)" :key="'r' + j" v-item-tip="row.item ?? null" :data-no-item-tip="row.notItem" :class="[$style.row, { [$style.wordy]: wordy(row) }]">
        <span :class="$style.name">
          <WIcon v-if="row.item || hasItems(section)" :src="row.item ? rowIcon(row.item.name) : undefined" />
          <span class="w-trunc" :class="row.dim ? 'w-dim' : undefined">{{ row.label }}</span>
        </span>
        <span v-if="row.note" class="w-dim w-num" :class="$style.note" :title="wordy(row) ? row.note : undefined" :data-tip-now="wordy(row) ? '' : undefined">{{ row.note }}</span>
        <span v-if="row.chaos !== undefined && row.high != null && row.high !== row.chaos" :class="$style.range"><WPrice :chaos="row.chaos" :divine="divine" /> to <WPrice :chaos="row.high" :divine="divine" /></span>
        <WPrice v-else-if="row.chaos !== undefined" :bulk="!!row.bulk" :chaos="row.chaos" :divine="divine" />
        <span v-else-if="row.value" :class="[$style.value, row.dim ? 'w-dim' : undefined]">{{ row.value }}</span>
        <button v-if="row.action" class="w-icon-btn" :class="$style.rowAct" :title="row.action.label" :aria-label="row.action.label" @click="$emit('act', row.action)"><i :class="'trade' in row.action ? 'fas fa-search' : 'fas fa-arrow-right'" /></button>
      </div>
      <div v-if="section.table" :class="section.table.numeric ? (section.table.fold ? $style.wide : $style.scroll) : undefined"><table :class="[$style.table, { [$style.numeric]: section.table.numeric }]">
        <thead><tr><th v-for="(h, n) in section.table.head" :key="n" :title="typeof h === 'string' ? undefined : h.title" :class="[n === section.table.priceAt ? $style.num : undefined, typeof h !== 'string' && h.title ? $style.worded : undefined]"><span v-if="typeof h !== 'string' && h.pre" :class="$style.hpre">{{ h.pre }}</span>{{ typeof h === 'string' ? h : h.text }}<span v-if="typeof h !== 'string' && h.sub" :class="$style.hsub">{{ h.sub }}</span></th></tr></thead>
        <tbody>
          <template v-for="(row, j) in tableRows(section, i)" :key="j">
          <tr :class="[row.ladder ? $style.opens : undefined, row.level != null && row.level === shownLevel ? $style.atLevel : undefined]" :data-at-level="row.level != null && row.level === shownLevel ? '' : undefined" :tabindex="row.ladder ? 0 : undefined" :aria-expanded="row.ladder ? isOpen(i, j) : undefined"
            :data-ladder-row="row.ladder ? '' : undefined" @mousedown="e => row.ladder && e.preventDefault()" @click="row.ladder && toggle(i, j)" @keydown.enter.space="e => row.ladder && (e.preventDefault(), toggle(i, j))">
            <td v-for="(cell, k) in tableCells(row, section.table.priceAt)" :key="k" :class="cell === PRICE ? $style.num : (k === 0 && isNumber(cell) ? $style.first : undefined)">
              <WFoldCaret v-if="row.ladder && k === 0" :open="isOpen(i, j)" :class="$style.caret" />
              <WPrice v-if="cell === PRICE" :chaos="row.chaos ?? null" :divine="divine" />
              <template v-else-if="typeof cell === 'string'">{{ cell }}</template>
              <template v-else><span :class="{ [$style.hi]: cell.hi }">{{ cell.text }}</span><span v-if="cell.sub" class="w-dim" :class="$style.sub">{{ cell.sub }}</span><span v-if="cell.items" class="w-dim" :class="$style.parts"><span v-for="(it, n) in cell.items" :key="n" v-item-tip="{ name: it.name }" :class="$style.part" :aria-label="it.name" data-cell-item><WIcon :src="rowIcon(it.name)" :title="''" />{{ it.label }}</span></span></template>
            </td>
          </tr>
          <tr v-if="row.ladder && isOpen(i, j)" :class="$style.ladderRow">
            <td :colspan="tableCells(row, section.table.priceAt).length"><TierLadder :steps="row.ladder" /></td>
          </tr>
          </template>
        </tbody>
      </table></div>
      <!-- A gem's levels past 20: one click opens them; the tooltip wheeled past 20 opens them too. -->
      <button v-if="section.table?.fold && !foldOpen(section, i)" type="button" :class="$style.fold" @click="unfold(i)">{{ section.table.foldLabel }} <WFoldCaret :open="false" /></button>
      <!-- The list's order under it ("Sort: Cost · Name"), each choice the
           shared sort heading; a choice re-runs the search that sorts that way. -->
      <div v-if="section.sort" :class="$style.sort">Sort:
        <template v-for="(o, n) in section.sort.options" :key="o.label"><template v-if="n"> · </template><WSortHead :label="o.label" :active="!!o.active" :desc="false" @sort="o.active || $emit('act', { label: `Sort by ${o.label.toLowerCase()}`, search: o.search })" /></template>
      </div>
    </div>
    <!-- An item card: the same buttons as an item row. -->
    <ItemActions v-if="card.item" :name="card.item.name" lookups :can-price="canPrice(card)" :market="false" :db-name="card.item.dbName" :craft="craft" :craft-key="craftKey"
      @craft="$emit('craft', $event)"
      @price="card.actions[0] && $emit('act', card.actions[0])" @trade="$emit('act', { label: 'Trade site', url: card.item.trade ?? '' })"
      @wiki="$emit('act', { label: 'Wiki', url: card.item.wiki })" @poedb="$emit('act', { label: card.item.dbName, url: card.item.db })"
      @stash="$emit('act', { label: 'Find in stash', stash: card.item.name })" @copy="$emit('act', { label: 'Copy name', copy: card.item.name })" />
    <div v-else-if="card.actions.length" :class="$style.acts">
      <WButton v-for="a in card.actions" :key="a.label" size="sm" @click="$emit('act', a)">{{ a.label }}</WButton>
    </div>
  </div>
</template>

<script setup lang="ts">
import { WButton, WIcon, WPrice, itemRefFromName, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import WSortHead from '../ui/WSortHead.vue'
import { itemArt } from '../ui/game-icons'
import ItemActions from './ItemActions.vue'
import TipInline from '../ui/tooltip/TipInline.vue'
import TierLadder from '../ui/tooltip/TierLadder.vue'
import { computed, ref, watch } from 'vue'
import { isImageIcon } from './lookups/types'
import type { LookupAction, LookupCard, LookupField, LookupRow, LookupSection, LookupTableRow } from './lookups/types'

const props = defineProps<{ card: LookupCard, divine: number | null, craft?: 'base' | 'unique' | null, craftKey?: string | null }>()

// Table rows opened to their tiers, by section and row; another card starts shut.
const open = ref(new Set<string>())
watch(() => props.card.id, () => { open.value = new Set() })
const isOpen = (i: number, j: number) => open.value.has(`${i}:${j}`)
function toggle (i: number, j: number) {
  const next = new Set(open.value)
  const key = `${i}:${j}`
  if (!next.delete(key)) next.add(key)
  open.value = next
}

// An item row's art, whatever kind of item it is (rows name it, not its kind).
function rowIcon (name: string): string | undefined {
  return itemArt({ name }) ?? undefined
}
// A row with nothing to say (a label whose value is empty, no price, item
// or button) isn't shown: a bare label reads as missing data.
const shownRows = (section: LookupSection) => (section.rows ?? []).filter(r => r.item || r.action || r.chaos !== undefined || r.note || r.value == null || r.value.trim() !== '')
// An item with a line of text or a long note beside it: its name stays whole,
// the text wraps and the note is the one cut (whole on hover).
const wordy = (row: LookupRow) => !!row.item && ((row.value?.length ?? 0) > 24 || (row.note?.length ?? 0) > 20)
// Rows without an item keep a blank icon box so the names line up.
const hasItems = (section: LookupSection) => !!section.rows?.some(r => r.item)

// The level the card's gem tooltip shows (the wheel moves it): its row in
// the level table is lit. Another card starts at its tooltip's own level.
const tipLevel = ref<number | null>(null)
watch(() => props.card.id, () => { unfolded.value = new Set() })
// The tooltip keeps its wheel level while it shows the same gem (one gem can
// be several cards, one per search group), so the lit row follows the gem.
watch(() => props.card.sections.find(s => s.tip)?.tip?.name, () => { tipLevel.value = null })
const shownLevel = computed(() => tipLevel.value ?? props.card.sections.find(s => s.tip)?.tip?.level?.at ?? null)
// Table rows past a fold stay hidden until opened, or until the tooltip's
// level is one of them.
const unfolded = ref(new Set<number>())
function foldOpen (section: LookupSection, i: number): boolean {
  const t = section.table
  if (!t?.fold) return true
  return unfolded.value.has(i) || t.rows.slice(t.fold).some(r => r.level != null && r.level === shownLevel.value)
}
const tableRows = (section: LookupSection, i: number) => foldOpen(section, i) ? section.table!.rows : section.table!.rows.slice(0, section.table!.fold)
function unfold (i: number) { unfolded.value = new Set([...unfolded.value, i]) }

// The row's cells with the price slotted in where the table wants it.
const PRICE = Symbol('price')
function tableCells (row: LookupTableRow, priceAt?: number) {
  const cells: Array<LookupTableRow['cells'][number] | typeof PRICE> = [...row.cells]
  if (priceAt != null) cells.splice(priceAt, 0, PRICE)
  return cells
}
// "15–25" or "12–14 / 8–9" stays on one line; words may wrap.
const isNumber = (cell: unknown) => typeof cell === 'string' && /^[-\d.–\s/]+$/.test(cell)
const emit = defineEmits<{ (e: 'act', action: LookupAction): void, (e: 'done'): void, (e: 'craft', ev: MouseEvent): void }>()
// A number box: the search again with its number, once typed in full (Enter, the arrows or leaving it).
function setField (f: LookupField, e: Event) {
  const el = e.target as HTMLInputElement
  const n = Math.round(Number(el.value))
  const value = el.value.trim() === '' || !(n > 0) ? null : Math.min(n, f.max)
  el.value = value == null ? '' : String(value)
  emit('act', { label: f.label, search: f.search(value), keep: true })
}
function fieldKey (e: KeyboardEvent) {
  // The number typed: the search takes it, and the keyboard goes back to the search box.
  if (e.key !== 'Enter') return
  e.preventDefault()
  ;(e.target as HTMLInputElement).blur()
  emit('done')
}
// An item card prices here when its Enter action is a price check.
const canPrice = (card: LookupCard) => !!card.actions[0] && 'checkItem' in card.actions[0]
</script>

<style module>
.title { display: flex; align-items: center; gap: var(--w-s2); margin-bottom: var(--w-s2); font-size: var(--w-fs-lg); }
.section { margin-top: var(--w-s2); }
.label { font-size: var(--w-fs-caps); font-weight: var(--w-caps-weight); letter-spacing: 0.05em; text-transform: var(--w-caps-case); color: var(--w-dim); font-family: var(--w-caps-face); border-bottom: 1px solid var(--w-line); padding-bottom: 2px; }
.fields { display: flex; flex-wrap: wrap; gap: var(--w-s2); margin: 4px 0; }
.field { gap: 6px; }
.field input { width: 3.2em; background: transparent; border: 0; outline: 0; color: var(--w-fg); font: inherit; font-family: var(--w-num); text-align: right; }
.text { margin: 4px 0; }
.row { display: flex; align-items: center; justify-content: space-between; gap: var(--w-s3); min-height: var(--w-row-h); border-bottom: 1px solid var(--w-line-soft); }
/* A long text value (a quest item's use or drop line) wraps before it squeezes the label to "U.". */
.value { text-align: right; min-width: 0; max-width: 72%; }
.wordy > .name { flex: none; max-width: 55%; }
.wordy > .value { flex: 1 1 0; max-width: none; }
.range { flex: none; white-space: nowrap; }
.note { flex: none; margin-left: auto; font-size: var(--w-fs-sm); }
.wordy > .note { flex: 1 1 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: right; }
.rowAct { flex: none; }
.name { flex: 1 1 auto; display: flex; align-items: center; gap: var(--w-s2); min-width: 0; }
.table { width: 100%; border-collapse: collapse; margin-top: var(--w-s1); }
.table th { text-align: left; font-weight: var(--w-caps-weight); font-family: var(--w-caps-face); font-size: var(--w-fs-caps); color: var(--w-dim); border-bottom: 1px solid var(--w-line); padding: 0 var(--w-s2) 2px 0; }
.table td { border-bottom: 1px solid var(--w-line-soft); padding: 3px var(--w-s2) 3px 0; vertical-align: top; }
.table .num { text-align: right; white-space: nowrap; font-variant-numeric: tabular-nums; }
.table .opens { cursor: pointer; }
.table .opens:hover td { background: var(--w-accent-soft); }
.caret { margin-right: 4px; }
.ladderRow td { padding: 2px 0 6px 18px; border-bottom: 1px solid var(--w-line-soft); }
.table .first { white-space: nowrap; font-variant-numeric: tabular-nums; }
.numeric th:not(:first-child), .numeric td:not(:first-child) { text-align: right; white-space: nowrap; font-variant-numeric: tabular-nums; padding-left: var(--w-s2); }
.numeric th:last-child, .numeric td:last-child { padding-right: 0; }
/* A gem's level table: twenty rows, scrolled in place past a screen's worth. */
.scroll { max-height: 360px; overflow: auto; }
/* A gem's level table with its levels past 20 folded: no inner scroll down, only across when wide. */
.wide { overflow-x: auto; }
.numeric th { vertical-align: bottom; line-height: 1.2; }
.worded { cursor: help; }
/* A gem line's own wording as its column head, wrapped (Guy, 13 Dec). */
.numeric th.worded { white-space: normal; min-width: 5.5em; max-width: 11em; }
.hpre { display: block; font-size: var(--w-fs-sm); opacity: 0.7; }
.hsub { display: block; font-family: var(--w-num); font-size: var(--w-fs-sm); font-weight: normal; letter-spacing: 0; text-transform: none; color: var(--w-gold); white-space: normal; }
.atLevel td { background: var(--w-accent-soft); }
.fold { display: flex; align-items: center; gap: 4px; margin-top: var(--w-s1); padding: 2px 0; background: none; border: 0; color: var(--w-gold); font: inherit; font-size: var(--w-fs-sm); cursor: pointer; }
.fold:hover { color: var(--w-gold-hi); }
.hi { color: var(--w-gold-hi); font-weight: 600; }
.sub { display: block; font-size: var(--w-fs-sm); }
.parts { display: flex; flex-wrap: wrap; gap: 2px var(--w-s2); font-size: var(--w-fs-sm); }
/* An oil or emotion of a recipe: its game art, then its short name; the hover is the item with its price. */
.part { display: inline-flex; align-items: center; gap: 3px; white-space: nowrap; }
.sort { margin-top: var(--w-s2); font-family: var(--w-caps-face); font-size: var(--w-fs-caps); color: var(--w-gold); }
.acts { display: flex; flex-wrap: wrap; gap: var(--w-s1); margin-top: var(--w-s3); }
</style>
