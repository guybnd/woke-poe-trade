<template>
  <div>
    <!-- The roll presets stay mounted without stats: they ask poeprices for the item. -->
    <div :class="hasStats ? [$style.statHead, { [$style.open]: !statsVisibility.disabled }] : 'hidden'">
      <w-segmented v-if="presets.length > 1" data-trade-presets
        :model-value="activePreset" :options="presetOptions"
        @update:model-value="selectPreset" />
      <!-- woke: one box for every row. Unticks all; again brings back the picks it cleared. Never searches. -->
      <button v-if="stats.some(s => !isSocketBoxRow(s))" type="button" role="checkbox" :aria-checked="allState === 'mixed' ? 'mixed' : allState === 'all'"
        :class="[$style.allBox, { [$style.allOn]: allState !== 'none' }]" data-all-box
        :title="(allState !== 'none') ? 'Untick every mod. Searches only when you press Search.' : 'Tick the mods back. Searches only when you press Search.'"
        aria-label="All mods"
        @click="toggleAll">
        <i :class="(allState === 'none') ? 'far fa-square' : (allState === 'all') ? 'fas fa-check-square' : 'fas fa-minus-square'" />
        <span :class="$style.allWord">All</span>
      </button>
      <!-- woke: a map whose numbers and mods all sit on the strip has no rows here: just the presets. -->
      <button v-if="!(onStrip && !stats.length)" type="button" :class="$style.statBtn" :aria-expanded="!statsVisibility.disabled"
        @click="statsVisibility.disabled = !statsVisibility.disabled">
        <span>{{ countedRows
          ? t((presets.length > 1) ? 'filters.selected_some_short' : 'filters.selected_some', [totalSelectedMods, countedRows])
          : t('filters.selected_none') }}</span>
        <i class="pl-1 text-xs" :class="statsVisibility.disabled ? 'fas fa-chevron-down' : 'fas fa-chevron-up'" />
      </button>
      <!-- woke: up here, not under the list, so it stays in reach however long the details make it. -->
      <ui-toggle v-if="!statsVisibility.disabled && hasAnySources" data-mods-toggle title="Under each total, show the mods it adds up: prefix or suffix, name, tier and what each adds. Doesn't change the search."
        v-model="showFilterSources" :class="$style.headToggle">{{ t('filters.mods_toggle') }}</ui-toggle>
      <slot name="rolls" />
      <!-- woke: the filters kept out of the way, counted up here; a click fades them in among the
           rest (Guy's compact pick A, Dec 12: one collapse, no bar under the list). -->
      <button v-if="!statsVisibility.disabled && hiddenCount > 0" type="button" data-hidden-toggle
        :class="[$style.hiddenBtn, { [$style.hiddenOn]: showHidden }]" :aria-pressed="showHidden"
        title="The filters the price check keeps out of the way, such as rolls that can't vary. Click to show them faded in among the others. Doesn't change the search."
        @click="showHidden = !showHidden">{{ showHidden ? `Hide ${hiddenCount}` : `+${hiddenCount} hidden` }}</button>
    </div>
    <div v-if="!statsVisibility.disabled && hasStats && !(onStrip && !stats.length)" class="mb-3">
      <!-- woke: one right-click listener for every row (price-insight/stat-actions.ts). -->
      <!-- woke: paint to tick (paint-tick.ts) listens on the form: a wrapper would break `form > row` rules. -->
      <form ref="paintRoot" data-tour="mods" @submit.prevent="handleStatsSubmit" @contextmenu="openRowMenu" :class="{ 'w-poe-well': poeMode }"
        @mousedown="paint.down" @mouseover="paint.over" @click.capture="paint.click">
        <!-- woke: weapon/armour numbers (stat-header.ts) with sockets, runes and a granted skill as
             chips beside them (item-chips.ts). A picked number or chip is a one-line row at the top of
             the list, like any picked mod (Guy's picks 2026-12-16 and 17). -->
        <div v-if="statHeader || chips.length" :class="$style.top" data-pc-top>
          <component :is="poeKit!.StatHeader" v-if="statHeader" :model="statHeader">
            <button v-for="(c, k) of chips" :key="c.key" type="button" data-item-chip :data-chip="c.key" :data-goto-spot="k === 0 ? 'item-chips' : undefined"
              :class="['w-poe-chip', $style.itemChip, { on: !c.filter.disabled && !c.filter.not, [$style.chipNot]: c.filter.not && !c.filter.disabled }]" :aria-pressed="!c.filter.disabled"
              :title="c.itemTip ? undefined : chipTitle(c)" v-item-tip="c.itemTip ? { name: c.itemTip } : null"
              data-layout-ok="a rune's chip is cut short by design; its whole line shows on hover"
              @click="chipClick($event, c)" @contextmenu="chipMenu($event, c)"><span v-if="c.kind" :class="$style.chipKind">{{ c.kind }}</span><span :class="{ [$style.chipStruck]: c.filter.not && !c.filter.disabled }">{{ c.text }}</span></button>
          </component>
          <div v-else :class="$style.chipStrip">
            <button v-for="(c, k) of chips" :key="c.key" type="button" data-item-chip :data-chip="c.key" :data-goto-spot="k === 0 ? 'item-chips' : undefined"
              :class="['w-poe-chip', $style.itemChip, { on: !c.filter.disabled && !c.filter.not, [$style.chipNot]: c.filter.not && !c.filter.disabled }]" :aria-pressed="!c.filter.disabled"
              :title="c.itemTip ? undefined : chipTitle(c)" v-item-tip="c.itemTip ? { name: c.itemTip } : null"
              data-layout-ok="a rune's chip is cut short by design; its whole line shows on hover"
              @click="chipClick($event, c)" @contextmenu="chipMenu($event, c)"><span v-if="c.kind" :class="$style.chipKind">{{ c.kind }}</span><span :class="{ [$style.chipStruck]: c.filter.not && !c.filter.disabled }">{{ c.text }}</span></button>
          </div>
        </div>
        <!-- woke (PoE 2): the Mageblood lookup in place of its legacy rows (poe2/mageblood.ts). -->
        <mageblood-lookup v-if="filters.mageblood" :filter="filters.mageblood" />
        <!-- woke: an item picker in place of its rows (pickers/pickers.ts): a ring, a keystone, notables, mods. -->
        <item-picker v-if="filters.picker" :filter="filters.picker" :item="item" />
        <template v-for="{ filter, i, fold, head, sideHead, sepAt } of foldRows">
          <!-- woke: PoE mode's gold lines between properties, enchants, implicits and the rest. -->
          <div v-if="poeMode && (sideHead ? sepBefore.has(sepAt!) : (sepBefore.has(i) && !afterHead.has(i)))" :key="`sep_${sideHead ?? ''}${i}`" class="w-poe-sep" />
          <!-- woke: a folding section's heading (folds.ts), with how many of its rows search. -->
          <button v-if="head" :key="`fold_${fold}`" type="button" :class="$style.foldHead" :data-fold="fold"
            :data-goto-spot="fold === 'skill' ? 'skill-fold' : undefined"
            :aria-expanded="isOpen(fold)" @click="toggleFold(fold)">
            <i :class="isOpen(fold) ? 'fas fa-chevron-down' : 'fas fa-chevron-right'" />
            <span>{{ FOLD_LABEL[fold] }}</span>
            <span :class="$style.foldCount">{{ foldCount(fold) }}</span>
          </button>
          <template v-if="!isOpen(fold)" />
          <!-- woke: a rare's mods under Prefixes and Suffixes (Guy's pick 2026-12-16); a side
               with room has a "1 empty" chip that adds or takes off its open-affix row. -->
          <div v-else-if="sideHead" :key="`side_${sideHead}`" :class="$style.sideHead" :data-side-head="sideHead">
            <span>{{ SIDE_LABEL[sideHead] }}</span>
            <span v-if="sideHead !== 'both' && slots" :class="$style.sideCount">{{ slots[sideHead].used }}/{{ slots[sideHead].max }}</span>
            <span :class="$style.sideLine" />
            <button v-if="sideHead !== 'both' && emptyRowOf(sideHead)" type="button" data-empty-chip
              :data-goto-spot="sideHead === firstOpenSide ? 'empty-chip' : undefined"
              :class="[$style.emptyChip, { [$style.emptyOn]: !emptyRowOf(sideHead)!.disabled }]"
              :aria-pressed="!emptyRowOf(sideHead)!.disabled"
              :title="emptyChipTitle(sideHead)"
              @click="toggleEmpty(sideHead)">{{ emptyRowOf(sideHead)!.disabled ? '+' : '✓' }} {{ slots![sideHead].open }} empty</button>
          </div>
          <filter-group v-else-if="filter.group" :key="`group_${filter.meta.tag}_${filter.meta.text}`"
            :class="{ [$style.hiddenRow]: isHiddenRow(filter) }"
            :group="filter"
            :item="item" />
          <component :is="poeKit!.FilterLinePoe" v-else-if="poeMode && filter.disabled" :key="`line_${filter.tag}_${filter.text}`"
            :class="{ [$style.hiddenRow]: isHiddenRow(filter), 'w-pc-local-row': isLocalRow(filter) }"
            :data-stat-row="i"
            :filter="filter"
            :item="item" />
          <filter-modifier v-else :key="`${filter.tag}_${filter.text}_${poeMode}`"
            :class="{ [$style.hiddenRow]: isHiddenRow(filter), 'w-pc-local-row': isLocalRow(filter) }"
            :data-stat-row="i"
            :filter="filter"
            :item="item"
            :poe="poeMode" />
          <filter-sources v-if="isOpen(fold) && filter && !filter.group && sourcesShown.has(filter)"
            :key="`src_${filter.tag}_${filter.text}`"
            :class="{ [$style.hiddenRow]: isHiddenRow(filter) }"
            :filter="filter"
            :sources="sourcesShown.get(filter)!" />
        </template>
        <div v-if="!filteredStats.length && !showUnknownMods && !(onStrip && !stats.length) && !filters.mageblood && !filters.picker"
          class="border-b border-gray-700 py-2">{{ t('filters.empty') }}</div>
        <template v-if="showUnknownMods">
          <unknown-modifier v-for="stat of item.unknownModifiers" :key="stat.type + '/' + stat.text"
            :stat="stat" :plain="isKnownNoTrade(item, stat, noTradeList())" />
        </template>
        <!-- woke: mods the item doesn't have, to search for on top of its own. -->
        <!-- woke: on a map the strip's mod list holds this (MapModStrip.vue). -->
        <filter-add-mod v-if="canAddMods && !onStrip" :filters="filters" :map="isMap" :category="item.category" :item="item" />
        <input type="submit" class="hidden" />
      </form>
      <!-- woke: teaches the row keys until one is used (shared/hints.ts). -->
      <w-tip-line v-if="hasActions && filteredStats.length > 1" :id="MOD_KEYS_HINT">
        <w-kbd keys="Ctrl + Click" /> a mod: search only it<template v-if="anyExcludable"> · <w-kbd keys="Alt + Click" /> leave it out</template> · <w-kbd keys="Right-click" /> tiers and more
      </w-tip-line>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent, defineAsyncComponent, watch, ref, shallowRef, shallowReactive, computed, PropType, toRaw } from 'vue'
import { useI18n } from 'vue-i18n'
import UiToggle from '@/web/ui/UiToggle.vue'
import FilterModifier from './FilterModifier.vue'
import FilterGroup from './FilterGroup.vue'
import FilterSources, { hasSourceInfo } from './FilterSources.vue'
import FilterAddMod from './FilterAddMod.vue'
import { poeOn as poeMode, poeKit } from '@/web/woke/price-insight/window-style'
import type { PoeSection } from '@/web/woke/price-insight/poe-kind'
import UnknownModifier from './UnknownModifier.vue'
import { WSegmented, WKbd } from '@/web/woke/ui'
import WTipLine from '@/web/woke/ui/WTipLine.vue'
import { ItemFilters, FilterOrGroup, StatFilter } from './interfaces'
import { ParsedItem, ItemRarity, ItemCategory } from '@/parser'
import { isKnownNoTrade, noTradeList } from './unique-no-trade'
import { useStatActions, MOD_KEYS_HINT } from '@/web/woke/price-insight/stat-actions'
import { usePaintTick } from '@/web/woke/price-insight/paint-tick'
import { folded, foldOf, autoOpen, FOLD_LABEL, type FoldKey } from './folds'
import { affixSlots } from './create-stat-filters'
import { sideOf, groupBySide, isEmptyRow, removedModCount, SIDE_LABEL, type Side } from './affix-sides'
import { isPoe2Data } from '@/assets/data'
import { isChipRow, itemChip, type ItemChip } from './item-chips'
import { isSocketBoxRow } from './socket-box'
import { augmentTip } from '@/web/woke/price-insight/augment-runes'
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'

export default defineComponent({
  name: 'FiltersBlock',
  emits: ['submit', 'preset'],
  directives: { itemTip: vItemTip },
  components: {
    FilterModifier,
    FilterGroup,
    FilterSources,
    FilterAddMod,
    UnknownModifier,
    WSegmented,
    WKbd,
    WTipLine,
    UiToggle,
    // PoE 2 only, so PoE 1 never loads it.
    MagebloodLookup: defineAsyncComponent(() => import('./poe2/MagebloodLookup.vue')),
    // Only for the few items with a picker, so loaded when one shows.
    ItemPicker: defineAsyncComponent(() => import('./pickers/ItemPicker.vue'))
  },
  props: {
    presets: {
      type: Array as PropType<Array<{ id: string, active: boolean }>>,
      required: true
    },
    filters: {
      type: Object as PropType<ItemFilters>,
      required: true
    },
    stats: {
      type: Array as PropType<FilterOrGroup[]>,
      required: true
    },
    // woke: the map strip holds the map's numbers and mods (MapModStrip.vue).
    onStrip: {
      type: Boolean,
      default: false
    },
    // woke: rows whose tighter range filters the loaded listings (local-filter.ts).
    localRows: {
      type: Array as PropType<readonly object[]>,
      default: () => []
    },
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    }
  },
  setup (props, ctx) {
    const statsVisibility = shallowReactive({ disabled: false })
    const showHidden = shallowRef(false)
    // Off by default (Guy's call): the toggle opens each total's mods.
    const showFilterSources = shallowRef(false)

    // The picks the box last cleared, per preset's list, so a second click brings them back.
    let clearedPicks = new WeakMap<FilterOrGroup[], FilterOrGroup[]>()
    const isTicked = (s: FilterOrGroup) => s.group ? !s.meta.disabled : !s.disabled
    const setTicked = (s: FilterOrGroup, on: boolean) => {
      if (s.group) s.meta.disabled = !on
      else s.disabled = !on
    }
    // An open split's total stays off while its parts are listed.
    const isSplitTotal = (s: FilterOrGroup) => !s.group && Boolean(actions?.isSplit(s))
    // PoE 2's Mageblood lookup and an item picker count as one more row each (poe2/mageblood.ts, pickers/pickers.ts).
    // A picker with nothing picked searches nothing: not counted.
    const lookups = () => [props.filters.mageblood, props.filters.picker?.picks.length ? props.filters.picker : undefined].filter(<T>(x: T | undefined): x is T => Boolean(x))
    const lookupOn = () => lookups().some(l => !l.disabled)
    let clearedLookup = false
    function toggleAll () {
      const list = toRaw(props.stats)
      const ticked = props.stats.filter(s => isTicked(s) && !isSocketBoxRow(s))
      if (ticked.length || lookupOn()) {
        clearedPicks.set(list, ticked)
        ticked.forEach(s => { setTicked(s, false) })
        clearedLookup = lookupOn()
        lookups().forEach(l => { l.disabled = true })
      } else {
        if (clearedLookup || !clearedPicks.get(list)) lookups().forEach(l => { l.disabled = false })
        clearedLookup = false
        // Nothing cleared by the box: tick the rows on show, never a mod already in a total.
        const saved = clearedPicks.get(list)
        const back = saved
          ? saved.filter(s => props.stats.includes(s))
          : props.stats.filter(s => !isHiddenFilter(s) && !(!s.group && s.inTotal) && !isEmptyRow(s) && !isSocketBoxRow(s))
        back.filter(s => !isSplitTotal(s)).forEach(s => { setTicked(s, true) })
        clearedPicks.delete(list)
      }
    }
    // Judged on the rows on show: a hidden constant roll doesn't make it "some".
    const allState = computed(() => {
      const shown = listed.value.filter(s => !isHiddenFilter(s) && !isSplitTotal(s))
      const on = props.stats.filter(s => isTicked(s) && !isSocketBoxRow(s)).length + lookups().filter(l => !l.disabled).length
      if (!on) return 'none'
      return shown.every(isTicked) && lookups().every(l => !l.disabled) ? 'all' : 'mixed'
    })

    watch(() => props.item, () => {
      clearedPicks = new WeakMap()
      showHidden.value = false
      statsVisibility.disabled = false
    })

    // woke: a captured beast's mods (Farric Presence, Extra Life...) have no
    // trade filter at all, so they're neither listed nor offered in Add a mod.
    const isBeast = computed(() => props.item.category === ItemCategory.CapturedBeast)
    const showUnknownMods = computed(() =>
      props.item.unknownModifiers.length &&
      !isBeast.value &&
      props.item.category !== ItemCategory.Sentinel &&
      props.item.category !== ItemCategory.Map
    )

    // woke: gear, jewels, flasks, maps: anything with rarity has mods the trade site
    // can search for. Gems, currency, cards and the like don't.
    // A map's Add a mod offers map mods only.
    const isMap = computed(() => props.item.category === ItemCategory.Map)
    const canAddMods = computed(() =>
      !isBeast.value &&
      (Object.values(ItemRarity) as string[]).includes(props.item.rarity as string) &&
      !props.presets.some(p => p.active && p.id === 'filters.preset_bulk'))

    const { t } = useI18n()
    const actions = useStatActions()
    // woke: hold and sweep down the rows to tick or untick them all (paint-tick.ts, WOKEPOET-1039).
    const paintRoot = ref<HTMLElement | null>(null)
    const paint = usePaintTick(paintRoot, (i) => {
      const f = foldRows.value.find(r => r.i === i && !r.head && !r.sideHead)?.filter
      if (!f || ('group' in f && f.group)) return undefined
      const sf = f as StatFilter
      if (actions?.hybridPart(sf) || actions?.isSplit(sf) || actions?.isChild(sf)) return undefined
      return sf
    })
    // woke: a rare's prefix and suffix slots (affixSlots); null leaves the list ungrouped.
    // A mod taken off by "Remove from item" frees its slot (Guy, 2026-12-17).
    const slots = computed(() => {
      const s = affixSlots(props.item)
      if (!s) return s
      for (const side of ['prefix', 'suffix'] as const) {
        const n = removedModCount(props.stats, side)
        s[side] = { ...s[side], used: s[side].used - n, open: s[side].open + n }
      }
      return s
    })

    // PoE mode's weapon/armour header (stat-header.ts) and the property filters it draws.
    const statHeader = computed(() => (poeMode.value && poeKit.value)
      ? poeKit.value.buildStatHeader(props.item, props.stats)
      : null)
    const headerOwned = computed(() => poeKit.value?.headerFilters(statHeader.value) ?? new Set<StatFilter>())
    const headerPicks = computed(() => poeKit.value?.headerCellFilters(statHeader.value) ?? new Set<StatFilter>())
    const headerPickOrder = (s: FilterOrGroup) => (!s.group && headerOwned.value.has(s)) ? poeKit.value!.pickOrder(s) : 0
    // Tooltip lines: sockets, runes and a granted skill are chips (item-chips.ts), not rows.
    const isChip = (s: FilterOrGroup): s is StatFilter => poeMode.value && isChipRow(s)
    const atTop = (s: FilterOrGroup) => !s.group && (headerOwned.value.has(s) || isChip(s))

    // A filter the price check keeps out of the way. The box that ticks every row skips these.
    function isHiddenFilter (s: FilterOrGroup): boolean {
      if (s.group) return Boolean(s.meta.hidden)
      // A local mod already in a property total is a hidden row in Standard only.
      return Boolean(s.hidden || (s.inTotal && !poeMode.value))
    }
    // The header shows every DPS part, so a part's row is never hidden once picked there.
    function isHiddenRow (s: FilterOrGroup): boolean {
      if (!s.group && (headerOwned.value.has(s) || (!s.disabled && headerPicks.value.has(s)))) return false
      return isHiddenFilter(s)
    }
    // An unticked open-affix row isn't listed: its side's heading chip stands for it.
    // PoE 2's sockets row is the Sockets box beside iLvl (socket-box.ts), not a row or chip.
    const listed = computed(() => props.stats.filter(s => !(isEmptyRow(s) && s.disabled) && !isSocketBoxRow(s)))
    const hiddenCount = computed(() => listed.value.filter(isHiddenRow).length)
    // What "Mods 0 of 2" counts: the rows on show (hidden ones while they're faded in, or ticked,
    // as they search too), and not a header number left unpicked, which the header draws instead.
    const countedStats = computed(() => listed.value.filter(s =>
      (showHidden.value || isTicked(s) || !isHiddenRow(s)) && (s.group || !s.disabled || !atTop(s))))
    // "Hidden filters" shows the hidden rows faded in their place among the rest.
    const filteredStats = computed(() => showHidden.value
      ? listed.value
      : listed.value.filter(s => !isHiddenRow(s)))

    // PoE mode lists rows in the tooltip's order: properties, enchants, implicits, the rest.
    // `i` stays the row's place in filteredStats, which the right-click menu reads.
    const SECTION_ORDER = { property: 0, enchant: 1, implicit: 2, explicit: 3 }
    const shownStats = computed(() => {
      let parent: PoeSection = 'explicit'
      const rows = filteredStats.value.map((filter, i) => {
        // A split total's mods stay under it, whatever kind each one is.
        const kit = poeKit.value
        if (!kit) return { filter, i, section: parent }
        const section = (!filter.group && actions?.isChild(filter))
          ? parent
          : (parent = kit.poeSection(filter.group ? filter.meta : filter))
        return { filter, i, section }
      })
      if (!poeMode.value) return groupBySide(rows, Boolean(slots.value))
      // The header and its chips stand for their unpicked rows; picked ones are rows at the top,
      // those picked by default first, then the clicked ones in the order they were clicked.
      const sorted = rows
        .filter(r => !(atTop(r.filter) && (r.filter as StatFilter).disabled))
        .sort((a, b) => Number(atTop(b.filter)) - Number(atTop(a.filter)) ||
          SECTION_ORDER[a.section] - SECTION_ORDER[b.section] ||
          headerPickOrder(a.filter) - headerPickOrder(b.filter) || a.i - b.i)
      return groupBySide(sorted, Boolean(slots.value))
    })
    // The chips beside the header.
    const chips = computed<ItemChip[]>(() => poeMode.value ? listed.value.filter(isChip).map(itemChip) : [])
    function chipTitle (c: ItemChip): string {
      // An excluded rune line names the runes the Not leaves out (Guy's pick 2026-12-19).
      if (c.filter.not && !c.filter.disabled) return `${c.full}\n${augmentTip(c.filter.statRef, props.item, true)}\nClick or Alt + Click to search with it again.`
      const more = actions?.canExclude(c.filter) ? ' Alt + Click or right-click: exclude it.' : ''
      return `${c.full}. ${c.filter.disabled ? 'Click to search for it' : 'Click to stop searching for it'}. Searches when you press Search.${more}`
    }
    // A left click turns the chip on or off; on an excluded one it ends the Not.
    // Alt + Click and the right-click menu's Exclude it, as on mod rows.
    function chipClick (e: MouseEvent, c: ItemChip) {
      const f = c.filter
      // Unticked as a row ("Search only this" on another row too): no longer a Not.
      if (actions && f.not && f.disabled) {
        actions.toggleExclude(f)
        if (e.altKey) actions.toggleExclude(f)
        else f.disabled = false
        return
      }
      if (actions && (f.not || (e.altKey && actions.canExclude(f)))) {
        const was = f.not
        actions.toggleExclude(f)
        if (was && !e.altKey) f.disabled = true
        return
      }
      f.disabled = !f.disabled
    }
    function chipMenu (e: MouseEvent, c: ItemChip) {
      if (!actions || !actions.canExclude(c.filter)) return
      e.preventDefault()
      e.stopPropagation()
      actions.menu(e, c.filter).catch(() => {})
    }
    // "Mod details": each mod once, under the first line it feeds, so a hybrid
    // or a mod in a total isn't listed again under every line it adds to.
    const sourcesFound = computed(() => {
      const out = new Map<StatFilter, StatFilter['sources']>()
      const seen = new Set<object>()
      // Visible lines claim their mods first; a faded hidden line only gets what's left.
      const rows = shownStats.value.map(r => r.filter)
      for (const filter of [...rows.filter(f => !isHiddenRow(f)), ...rows.filter(isHiddenRow)]) {
        // A split total already lists its mods as their own rows.
        if (filter.group || !hasSourceInfo(filter) || actions?.isSplit(filter)) continue
        const fresh = filter.sources.filter(s => !seen.has(s.modifier))
        for (const s of fresh) seen.add(s.modifier)
        if (fresh.length) out.set(filter, fresh)
      }
      return out
    })
    // Folding sections (folds.ts). Headings only when the list has more than one section,
    // so an item with just mods looks as it did.
    const foldRows = computed(() => {
      type Row = { filter: FilterOrGroup, i: number, fold: FoldKey, head: boolean, sideHead?: Side, sepAt?: number }
      const rows: Row[] = shownStats.value.map((r, k, all) => {
        const fold = foldOf(r.filter)
        return { filter: r.filter, i: r.i, fold, head: foldHeads.value && (k === 0 || foldOf(all[k - 1].filter) !== fold) }
      })
      if (!slots.value) return rows
      // Prefixes and Suffixes always get their heading (counts, the chip), a total
      // of both sides only when it has rows. A heading goes before its first row,
      // or where its rows would be when it has none.
      const out: Row[] = []
      // Only the first of headings in a row takes the gold line above it.
      const heading = (side: Side, at: Row | undefined): Row =>
        ({ filter: null as unknown as FilterOrGroup, i: -1, fold: 'mods', head: false, sideHead: side, sepAt: out.at(-1)?.sideHead ? undefined : at?.i })
      const RANK: Side[] = ['prefix', 'suffix', 'both']
      let done = -1
      const headsUpTo = (rank: number, at: Row | undefined) => {
        for (let r = done + 1; r <= rank; r++) {
          if (r === rank || RANK[r] !== 'both') out.push(heading(RANK[r], at))
        }
        done = Math.max(done, rank)
      }
      let lastSide = -1
      for (const row of rows) {
        const side = row.filter.group ? null : sideOf(row.filter as StatFilter)
        const rank = side ? RANK.indexOf(side) : -1
        if (rank >= 0 && rank !== lastSide) headsUpTo(rank, row)
        // The block has ended: the sides still without a heading go here.
        if (rank < 0 && lastSide >= 0 && done < 1) headsUpTo(1, row)
        if (rank >= 0) lastSide = rank
        out.push(row)
      }
      // No side rows on show, or the block was last: the rest at the end of the mods.
      if (done < 1) {
        const lastMods = out.map(r => r.fold).lastIndexOf('mods')
        const tail = out.splice(lastMods + 1)
        headsUpTo(1, undefined)
        out.push(...tail)
      }
      return out
    })
    // Rows right after a side heading: the gold line goes above the heading instead.
    const afterHead = computed(() => new Set(foldRows.value.filter((r, k, all) => k > 0 && all[k - 1].sideHead).map(r => r.i)))
    const foldHeads = computed(() => !poeMode.value && new Set(shownStats.value.map(r => foldOf(r.filter))).size > 1)
    // Sections with a row ticked: open, whatever was left folded. Set when the item (or preset)
    // loads, and grown when a row gets ticked later (a stat header click); never shrunk by an
    // untick, so a row doesn't vanish under the pointer. Folding by the heading takes it off.
    const forcedOpen = shallowRef(new Set<FoldKey>())
    watch(() => props.stats, stats => { forcedOpen.value = autoOpen(stats) }, { immediate: true })
    watch(() => [...autoOpen(props.stats)].sort().join(), (now, before) => {
      const was = new Set((before ?? '').split(','))
      const fresh = now.split(',').filter(k => k && !was.has(k)) as FoldKey[]
      if (fresh.length) forcedOpen.value = new Set([...forcedOpen.value, ...fresh])
    })
    const isOpen = (key: FoldKey) => !foldHeads.value || !folded.value[key] || forcedOpen.value.has(key)
    function toggleFold (key: FoldKey) {
      const open = isOpen(key)
      folded.value = { ...folded.value, [key]: open }
      if (open && forcedOpen.value.has(key)) {
        const next = new Set(forcedOpen.value)
        next.delete(key)
        forcedOpen.value = next
      }
    }
    // "1/3": rows that search, of the section's rows on show.
    function foldCount (key: FoldKey): string {
      const rows = shownStats.value.filter(r => foldOf(r.filter) === key).map(r => r.filter)
      return `${rows.filter(isTicked).length}/${rows.length}`
    }

    // The rows a gold separator goes above.
    const sepBefore = computed(() => {
      const out = new Set<number>()
      const rows = shownStats.value
      for (let k = 1; k < rows.length; k++) {
        if (rows[k].section !== rows[k - 1].section) out.add(rows[k].i)
      }
      return out
    })

    const emptyRowOf = (side: 'prefix' | 'suffix') =>
      props.stats.find((s): s is StatFilter => isEmptyRow(s) && sideOf(s) === side)
    function toggleEmpty (side: 'prefix' | 'suffix') {
      const row = emptyRowOf(side)
      if (row) row.disabled = !row.disabled
    }
    function emptyChipTitle (side: 'prefix' | 'suffix'): string {
      const n = slots.value?.[side].open ?? 1
      const what = isPoe2Data() ? `open ${side}` : `open (or crafted) ${side}`
      return `This item has ${n} ${what}${n > 1 ? ' slots' : ' slot'}. Click to search for copies with room for a ${side} too; click again to take that line off.`
    }

    return {
      paintRoot,
      paint,
      t,
      MOD_KEYS_HINT,
      slots,
      SIDE_LABEL,
      emptyRowOf,
      toggleEmpty,
      emptyChipTitle,
      afterHead,
      firstOpenSide: computed(() => (['prefix', 'suffix'] as const).find(side => emptyRowOf(side))),
      hasActions: !!actions,
      anyExcludable: computed(() => !!actions && filteredStats.value.some(f => !f.group && actions.canExclude(f))),
      poeMode,
      poeKit,
      statHeader,
      chips,
      chipTitle,
      chipClick,
      chipMenu,
      shownStats,
      foldRows,
      isOpen,
      toggleFold,
      foldCount,
      FOLD_LABEL,
      sepBefore,
      openRowMenu (e: MouseEvent) {
        const row = (e.target as HTMLElement).closest<HTMLElement>('[data-stat-row]')
        const filter = row && filteredStats.value[Number(row.dataset.statRow)]
        if (!actions || !filter || filter.group) return
        // Typing in a min or max keeps the usual text menu; the roll bar's
        // right button sets the max.
        if ((e.target as HTMLElement).closest('input, [data-roll-slider]')) return
        e.preventDefault()
        actions.menu(e, filter).catch(() => {})
      },
      statsVisibility,
      toggleAll,
      allState,
      showHidden,
      showFilterSources,
      isHiddenRow,
      isLocalRow: (filter: object) => props.localRows.includes(toRaw(filter)),
      hiddenCount,
      sourcesShown: computed(() => showFilterSources.value ? sourcesFound.value : new Map<StatFilter, StatFilter['sources']>()),
      // No toggle when it would list nothing, a split total's mods being their own rows.
      hasAnySources: computed(() => sourcesFound.value.size > 0),
      // "Mods 0 of 2": the lines on show, never the hidden ones (Guy's compact pick A, Dec 12).
      totalSelectedMods: computed(() => countedStats.value.filter(isTicked).length),
      countedRows: computed(() => countedStats.value.length),
      filteredStats,
      activePreset: computed(() => props.presets.find(preset => preset.active)?.id ?? ''),
      presetOptions: computed(() => props.presets.map(preset => ({ value: preset.id, label: t(preset.id) }))),
      showUnknownMods,
      isKnownNoTrade,
      noTradeList,
      canAddMods,
      isMap,
      isSocketBoxRow,
      hasStats: computed(() =>
        props.stats.length ||
        (canAddMods.value && !props.onStrip) ||
        (showUnknownMods.value && props.item.rarity === ItemRarity.Unique) ||
        props.presets.length > 1),
      handleStatsSubmit () {
        ctx.emit('submit')
      },
      selectPreset (id: string) {
        ctx.emit('preset', id)
      }
    }
  }
})
</script>

<style module>
.statHead {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 8px;
  min-height: calc(32px * var(--w-text-scale, 1));
  padding-bottom: 4px;
  margin-bottom: 8px;
}
.statHead.open {
  margin-bottom: 0;
  border-bottom: 1px solid var(--w-line);
}
.statBtn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  white-space: nowrap;
  color: var(--w-fg);
}
.statBtn i { color: var(--w-dim); }
.allBox { display: flex; color: var(--w-dim); }
.allBox.allOn { color: var(--w-fg); }
.allBox:hover { color: var(--w-fg); }
.statBtn:hover i { color: var(--w-fg); }
.allBox { align-items: center; gap: 5px; }
.allWord { font-size: .85em; }
.hiddenBtn {
  margin-left: auto;
  font-size: .85em;
  white-space: nowrap;
  color: var(--w-dim);
}
.hiddenBtn:hover, .hiddenOn { color: var(--w-fg); }
.headToggle {
  font-size: .85em;
  white-space: nowrap;
  color: var(--w-dim);
}
/* A folding section's heading (folds.ts). */
.foldHead {
  display: flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  padding: 3px 2px;
  font-size: var(--w-fs-xs);
  letter-spacing: .04em;
  text-transform: uppercase;
  color: var(--w-dim);
  border-bottom: 1px solid var(--w-line);
}
.foldHead:hover { color: var(--w-fg); }
.foldHead i { width: 10px; font-size: .9em; }
.foldCount { margin-left: auto; text-transform: none; }
/* A rare's Prefixes / Suffixes heading, with its "1 empty" chip at the far end. */
.sideHead {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 4px 1px;
  font-family: var(--w-caps-face, inherit);
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
}
.sideCount { font-family: var(--w-num-face, inherit); opacity: .8; }
.sideLine { flex: 1; border-top: 1px solid var(--w-line); }
.emptyChip {
  font-family: var(--w-caps-face, inherit);
  line-height: 1.35;
  padding: 0 6px;
  border-radius: 2px;
  border: 1px dashed var(--w-frame-hi, var(--w-line-strong));
  color: var(--w-gold, var(--w-fg));
  white-space: nowrap;
}
.emptyChip:hover { color: var(--w-gold-hi, var(--w-fg)); background: var(--w-chip-on, var(--w-accent-soft)); }
.emptyChip.emptyOn { border-style: solid; color: var(--w-gold-hi, var(--w-fg)); background: var(--w-chip-on, var(--w-accent-soft)); }
/* The header with its chips. */
.top { position: relative; }
.chipStrip { display: flex; flex-wrap: wrap; gap: 4px 6px; margin: 2px 6px 4px; padding-bottom: 6px; border-bottom: 1px solid var(--w-gold-fade, var(--w-line)); }
.itemChip {
  min-width: 3em;
  flex-shrink: 1;
  /* Sockets and a skill keep their words; only a long rune line gives way. */
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding: 1px 7px;
  border: 1px solid var(--w-chip-line);
  border-radius: 2px;
  font-family: var(--w-caps-face, inherit);
  font-size: var(--w-fs-sm, .85em);
  color: var(--w-dim);
}
.itemChip:hover { color: var(--w-fg); }
.chipKind { margin-right: 4px; opacity: .75; }
/* An excluded rune line (right-click Exclude it): the "not" colours, struck through. */
.itemChip.chipNot { color: var(--w-bad-fg); border-color: var(--w-bad-line); background: var(--w-bad-ground); }
.chipStruck { text-decoration: line-through; text-decoration-thickness: 1px; }
/* A row "Hidden filters" brought back: faded until pointed at. */
.hiddenRow { opacity: .5; transition: opacity .1s; }
.hiddenRow:hover { opacity: .85; }
</style>
