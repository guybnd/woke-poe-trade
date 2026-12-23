<template>
  <!-- woke: the weapon's or armour's numbers, granted skills and runes as one family of tiles at
       the top of PoE mode's well (Guy's picks D and B, 23 Dec). A tile's bottom edge is its roll
       bar; DPS and its damage types are one joined strip. A click picks a number's filter (gold
       outline, with the least it searches), again unpicks it; pointing at a picked one opens its
       row over the list (header-pop.ts), so the list never repeats it.
       Never searches: Search stays manual. -->
  <div ref="root" :class="$style.head" :data-stat-header="model ? '' : undefined"
    @click="onClick" @keydown.enter.space="onKey" @contextmenu="onMenu"
    @mouseover="onOver" @mouseleave="pop.leave()" @wheel="onWheel" @focusin="onFocus" @focusout="onBlur" @keydown.down="onDown">
    <div :class="$style.tiles" data-layout-ok="tiles go on another line when they don't fit; never squeezed">
      <div v-for="(g, i) of groups" :key="i" :class="g.length > 1 ? $style.strip : $style.solo" :data-strip="g.length > 1 || undefined">
        <component :is="c.filter ? 'div' : 'span'" v-for="c of g" :key="c.key"
          :role="c.filter ? 'button' : undefined" :tabindex="c.filter ? 0 : undefined" :data-cell="c.key"
          :aria-pressed="c.filter ? isOn(c) : undefined" :aria-label="c.filter ? `${c.name} ${c.text}` : undefined"
          :data-goto-spot="c.key === 'base' ? 'base-percentile' : undefined"
          :class="[$style.tile, cellClass(c)]" :title="hasPop(c) ? undefined : cellTitle(c)">
          <span :class="$style.v">{{ c.text }}</span><span :class="$style.side">
            <span :class="$style.k">{{ c.label }}</span>
            <span v-if="searchText(c)" :class="$style.ge" data-search-min>{{ searchText(c) }}</span>
            <!-- Its room, always kept: a pick or a new number never moves the tiles or the list. -->
            <span v-if="c.filter && isHeaderFilter(c.filter)" :class="[$style.ge, $style.room]" aria-hidden="true">≥{{ c.text }}</span>
          </span>
          <span v-if="c.fill != null && !c.fixed" :class="$style.track" data-track>
            <b :style="barStyle(c)" />
            <i v-if="minAt(c) != null" :class="$style.min" data-min-mark :style="{ left: `${minAt(c)}%` }" />
          </span>
        </component>
      </div>
      <button v-for="(c, k) of chips" :key="c.key" type="button" data-item-chip :data-chip="c.key" :data-goto-spot="k === 0 ? 'item-chips' : undefined"
        :class="[$style.tile, $style.icon, $style.hit, { [$style.sel]: chipOn(c), [$style.not]: chipNot(c) }]"
        :aria-pressed="!c.filter.disabled" :aria-label="c.full"
        v-item-tip="c.itemTip && !chipOn(c) ? { name: c.itemTip } : null">
        <span v-if="chipNot(c)" :class="$style.notWord">Not</span>
        <img v-if="icons.get(c.key)" :src="icons.get(c.key)" alt="">
        <i v-else-if="c.kind" class="fas fa-gem" :class="$style.noArt" />
        <span v-if="c.num" :class="{ [$style.struck]: chipNot(c) }">{{ c.num }}</span>
      </button>
    </div>
    <div v-if="openCell || openChip" :class="$style.pop" data-tile-pop @pointerdown="onPopDown" @keydown="onType">
      <div :class="$style.popBox">
        <slot v-if="openCell || chipOn(openChip!)" name="row" :filter="(openCell ?? openChip)!.filter!" />
        <slot v-else name="chip" :chip="openChip!" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef, useCssModule, watch } from 'vue'
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'
import type { ItemChip } from '@/web/price-check/filters/item-chips'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import type { ParsedItem } from '@/parser'
import type { HeaderCell, HeaderModel } from './stat-header'
import { isHeaderFilter, minMark, pickFixed, searchText, tileGroups } from './stat-header'
import { runeIcon } from './augment-runes'
import { useHeaderPop } from './header-pop'
import { useStatActions } from './stat-actions'
import { wheelBox } from '@/web/woke/ui/number-wheel'

const props = defineProps<{ model: HeaderModel | null, chips: ItemChip[], item: ParsedItem, localRow?: (f: StatFilter) => boolean }>()
const emit = defineEmits<{ chip: [e: MouseEvent, c: ItemChip], menu: [e: MouseEvent, f: StatFilter] }>()
const $style = useCssModule()
const root = ref<HTMLElement | null>(null)
const actions = useStatActions()

const groups = computed(() => props.model ? tileGroups(props.model) : [])
const cells = computed(() => new Map(groups.value.flat().map(c => [c.key, c])))

const isOn = (c: HeaderCell) => c.filter != null && !c.filter.disabled
/** A picked number's row opens over the list. The chaos tile picks a mod line, whose row is in the list. */
const hasPop = (c: HeaderCell) => isOn(c) && isHeaderFilter(c.filter!)
const chipOn = (c: ItemChip) => !c.filter.disabled && !c.filter.not
const chipNot = (c: ItemChip) => Boolean(c.filter.not && !c.filter.disabled)
/** An unpicked skill has its gem tooltip instead. */
const chipOpens = (c: ItemChip) => chipOn(c) || !c.itemTip
const minAt = (c: HeaderCell) => minMark(c)

// Turned on from the row menu, a number that can't roll still searches at least this item's.
watch(() => [...cells.value.values()].filter(c => c.fixed && isOn(c)).map(c => c.filter!), (now, was) => {
  for (const f of now) if (!was.includes(f)) pickFixed(f)
})

const pop = useHeaderPop()
watch(() => props.item, () => { pop.close() })
const openCell = computed(() => {
  const c = pop.key.value != null ? cells.value.get(pop.key.value) : undefined
  return c && hasPop(c) ? c : undefined
})
const openChip = computed(() => openCell.value ? undefined : props.chips.find(c => c.key === pop.key.value && chipOpens(c)))

// A granted skill's icon (PoE 2's own table, loaded when an item grants one) and each rune's art.
const skillIcons = shallowRef<Record<string, string> | null>(null)
watch(() => props.chips.some(c => c.itemTip), (skill) => {
  if (skill && !skillIcons.value) import('@/assets/data/poe2/gem-art').then(m => { skillIcons.value = m.POE2_SKILL_ICON }).catch(() => {})
}, { immediate: true })
const icons = computed(() => new Map(props.chips.map(c => {
  const file = c.itemTip && skillIcons.value?.[c.itemTip]
  return [c.key, file ? `/images/poe2-skill-icons/${file}` : c.filter.fold === 'rune' ? runeIcon(c.filter.statRef, c.filter.roll?.value, props.item) : undefined] as const
})))

function cellClass (c: HeaderCell) {
  return { [$style.hit]: Boolean(c.filter), [$style.sel]: isOn(c) && !c.filter!.not, [$style.not]: isOn(c) && c.filter!.not, [$style.ro]: !c.filter, [$style.top]: c.atMax, [$style.local]: Boolean(c.filter && isHeaderFilter(c.filter) && props.localRow?.(c.filter)) }
}

function cellTitle (c: HeaderCell) {
  const name = c.name ?? c.label
  const max = !c.max
    ? ''
    : c.atMax
      ? `${name} ${c.text} is at its max: ${c.maxNote}.\n`
      : `${name} ${c.text}, from ${c.min} to ${c.max} on this item. Max: ${c.maxNote}.\n`
  if (!c.filter) return max + `${name}: nothing on this item can change it`
  if (c.fixed && c.filter.disabled) return `${name} is the same on every copy unless a corruption, enchant or quality raised it. Click to search at least yours.`
  const bar = (c.fill == null) ? ' No bar: nothing on this item can roll it.' : ' Bar: how close its rolls came to their max.'
  return max + (c.filter.disabled
    ? `Click to search ${name}. Searches only when you press Search.`
    : `Click to stop searching ${name}.`) + bar
}

function barStyle (c: HeaderCell) {
  const color = c.key === 'dps' ? props.model?.splitBar : c.color
  return { width: `${c.atMax ? 100 : Math.round(c.fill! * 100)}%`, ...(color ? { background: color } : {}) }
}

/** The number or chip under the pointer or the keyboard. */
function keyAt (e: Event): string | undefined {
  const el = (e.target as HTMLElement).closest<HTMLElement>('[data-cell], [data-item-chip]')
  return el && root.value?.contains(el) ? (el.dataset.cell ?? el.dataset.chip) : undefined
}
const inPop = (e: Event) => Boolean((e.target as HTMLElement).closest('[data-tile-pop]'))
function opens (key: string | undefined): key is string {
  if (key == null) return false
  const c = cells.value.get(key)
  return c ? hasPop(c) : props.chips.some(x => x.key === key && chipOpens(x))
}

function onOver (e: MouseEvent) {
  // A slider drag or a sweep down the list passing over opens nothing.
  if (e.buttons) return
  // Between tiles, or on one with nothing to open, an open row stays until the pointer leaves the header.
  if (inPop(e)) { pop.stay(); return }
  const key = keyAt(e)
  if (opens(key)) pop.point(key)
  else pop.stay()
}
function onFocus (e: FocusEvent) {
  const key = keyAt(e)
  if (opens(key) && (e.target as HTMLElement).matches(':focus-visible')) pop.open(key)
}
function onBlur (e: FocusEvent) {
  const to = e.relatedTarget as HTMLElement | null
  if (to?.closest('[data-tile-pop]') && root.value?.contains(to)) return
  pop.hold('typing', false)
  if (!root.value?.matches(':hover')) pop.leave()
}
// A box clicked into keeps the row open while the mouse is elsewhere; a drag of the slider
// or a number keeps it until the button goes up (or the window loses the mouse).
const UP = ['pointerup', 'pointercancel', 'blur'] as const
let pressed: HTMLElement | null = null
function onPopDown (e: PointerEvent) {
  pressed = e.target as HTMLElement
  pop.hold('typing', false)
  pop.hold('drag', true)
  for (const type of UP) window.addEventListener(type, onUp)
}
function onUp () {
  for (const type of UP) window.removeEventListener(type, onUp)
  pop.hold('drag', false)
  // Dragging a number leaves its box without focus: that isn't typing.
  pop.hold('typing', pressed?.tagName === 'INPUT' && document.activeElement === pressed)
  pressed = null
  if (root.value?.matches(':hover')) pop.stay()
  else pop.leave()
}
function onType (e: KeyboardEvent) {
  if ((e.target as HTMLElement).tagName === 'INPUT') pop.hold('typing', true)
}
// A press anywhere else is done with the row. The list's own press keeps the focus where
// it was (paint-tick.ts), so the box is left here.
function onOutside (e: PointerEvent) {
  if (pop.key.value == null || root.value?.contains(e.target as Node)) return
  const at = document.activeElement
  if (at instanceof HTMLElement && at.closest('[data-tile-pop]')) at.blur()
  pop.close()
}
document.addEventListener('pointerdown', onOutside, true)
onUnmounted(() => {
  document.removeEventListener('pointerdown', onOutside, true)
  for (const type of UP) window.removeEventListener(type, onUp)
})

/** The keyboard's way into the open row, which comes after every tile. */
function onDown (e: KeyboardEvent) {
  if (inPop(e) || pop.key.value == null || keyAt(e) !== pop.key.value) return
  const box = root.value?.querySelector<HTMLElement>('[data-tile-pop] input')
  if (!box) return
  e.preventDefault()
  box.focus()
}

// The wheel over a searched tile steps its min, as over the box in its row. Only once the
// row is open: a scroll passing by carries on.
function onWheel (e: WheelEvent) {
  const el = inPop(e) ? null : (e.target as HTMLElement).closest('[data-cell], [data-item-chip]')
  if (!el || keyAt(e) !== pop.key.value) return
  const box = root.value?.querySelector<HTMLInputElement>('[data-tile-pop] input[type="number"]')
  if (box) wheelBox(box, e, el)
}

function onKey (e: KeyboardEvent) {
  const t = e.target as HTMLElement
  // A chip is a real button: its own click follows.
  if (inPop(e) || !t.closest('[data-cell]')) return
  e.preventDefault()
  onClick(e)
}

function onMenu (e: MouseEvent) {
  if (inPop(e)) return
  const key = keyAt(e)
  const c = key == null ? undefined : cells.value.get(key)
  const f = c ? c.filter : props.chips.find(x => x.key === key)?.filter
  if (f) emit('menu', e, f)
}

function onClick (e: MouseEvent | KeyboardEvent) {
  if (inPop(e)) return
  const key = keyAt(e)
  if (key == null) return
  const c = cells.value.get(key)
  if (c) {
    const f = c.filter
    if (!f) return
    // Ctrl + Click and Alt + Click, as on any line.
    if (e.ctrlKey && actions) {
      pickFixed(f)
      actions.searchOnly(f)
    } else if (e.altKey && actions?.canExclude(f)) {
      actions.toggleExclude(f)
    } else {
      if (f.disabled) pickFixed(f)
      f.disabled = !f.disabled
    }
  } else {
    const chip = props.chips.find(x => x.key === key)
    if (!chip) return
    emit('chip', e as MouseEvent, chip)
  }
  if (opens(key)) pop.open(key)
  else pop.close()
}
</script>

<style module>
.head {
  position: relative;
  user-select: none;
  margin: 0 6px 4px;
  padding: 0 0 6px;
  border-bottom: 1px solid var(--w-gold-fade, var(--w-line));
  color: var(--w-fg);
}
.tiles { display: flex; flex-wrap: wrap; gap: 4px; }
.solo { display: flex; flex: 1 1 auto; }
/* DPS with its damage types: one joined strip, on a line of its own (Guy, 23 Dec). */
.strip { display: flex; flex-wrap: wrap; flex: 1 1 100%; }
.strip > .tile + .tile { margin-left: -1px; }
.tile {
  position: relative;
  display: flex;
  flex: 1 1 auto;
  align-items: center;
  gap: 5px;
  min-height: calc(35px * var(--w-text-scale, 1));
  padding: 1px 7px 5px;
  border: 1px solid var(--w-chip-line);
  border-radius: var(--w-r-sm, 2px);
  background: rgba(255, 255, 255, .025);
  white-space: nowrap;
  text-align: left;
}
.strip > .tile { border-radius: 0; }
.ro { cursor: default; }
.hit { cursor: pointer; }
.hit:hover { background: var(--w-accent-soft); }
.sel, .sel:hover { z-index: 1; border-color: var(--w-gold-hi); background: var(--w-accent-soft); }
/* A tighter range that only filters the loaded listings, marked as its row is. */
.local { box-shadow: inset 2px 0 0 var(--w-info); }
.v {
  font: 500 calc(16px * var(--w-text-scale, 1)) var(--w-num);
  font-variant-numeric: tabular-nums;
  line-height: 1.1;
}
.sel .v, .top .v { color: var(--w-gold-hi); }
.k {
  font: 600 var(--w-fs-xs) var(--w-small);
  letter-spacing: .05em;
  text-transform: uppercase;
  color: var(--w-dim);
}
/* The label, with the least it searches under it. */
.side { display: flex; flex-direction: column; }
.side > * { line-height: 1.05; }
.side > .room { width: auto; height: 0; visibility: hidden; }
.ge {
  width: 0;
  min-width: 100%;
  font: 500 var(--w-fs-xs) var(--w-num);
  font-variant-numeric: tabular-nums;
  color: var(--w-gold-hi);
}
/* The tile's bottom edge is its roll bar. */
.track {
  position: absolute;
  inset: auto 0 0;
  height: 4px;
  background: #2a2114;
}
.track > b {
  position: absolute;
  inset: 0 auto 0 0;
  background: linear-gradient(90deg, #6b5636, var(--w-gold-hi));
}
/* Where the value sits, so a low roll doesn't read as an empty bar. */
.track > b::after {
  content: '';
  position: absolute;
  top: -2px;
  bottom: 0;
  right: 0;
  width: 2px;
  background: #f4ead2;
  box-shadow: 0 0 3px rgba(0, 0, 0, .9);
}
/* The least it searches for. */
.min {
  position: absolute;
  top: -3px;
  bottom: 0;
  width: 4px;
  margin-left: -2px;
  border: 1px solid var(--w-gold-hi);
  background: #0c0a07;
}
.icon {
  flex: 0 0 auto;
  gap: 4px;
  padding: 0 6px;
  font: 500 var(--w-fs-md) var(--w-num);
  font-variant-numeric: tabular-nums;
}
.icon img { width: 20px; height: 20px; object-fit: contain; border-radius: 50%; }
.noArt { font-size: var(--w-fs-sm); color: var(--w-mod-enchant); }
/* An excluded rune line (right-click Exclude it): the "not" colours, struck through. */
.not, .not:hover { color: var(--w-bad-fg); border-color: var(--w-bad-line); background: var(--w-bad-ground); }
.notWord { font: 600 var(--w-fs-xs) var(--w-small); }
.struck { text-decoration: line-through; }
/* A picked number's row, over the list: nothing under it moves. */
.pop { position: absolute; z-index: 20; left: 0; right: 0; top: 100%; margin-top: -6px; padding-top: 4px; }
.popBox {
  background: var(--w-pc-well);
  background-color: #14100b;
  border-radius: var(--w-r-sm, 2px);
  box-shadow: 0 6px 16px #000, 0 0 0 1px #000;
}
.popBox > :global(.w-poe-row) { margin: 0 !important; }
</style>
