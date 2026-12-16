<template>
  <div data-pc-mod :class="[$style.filter, { [$style.grouped]: grouped, [$style.splitChild]: splitChild, 'w-poe-row': poe, 'w-poe-off': poe && isDisabled, 'w-poe-hot': swapHot.on, 'w-poe-child': poe && (splitChild || hybridPart) }]"
    @mouseenter="swapHotSet($event, 'hover', true)" @mouseleave="swapHotSet($event, 'hover', false)"
    @focusin="swapHotSet($event, 'focus', true)" @focusout="swapHotSet($event, 'focus', false)">
    <div class="flex flex-col min-w-0 flex-1">
      <div class="flex items-baseline" :style="swapHot.height ? { height: `${swapHot.height}px` } : undefined">
        <div class="flex items-baseline min-w-0 mr-2">
          <button v-if="poe && canSplit" type="button" class="w-poe-tier w-poe-tier-open" :class="{ 'w-poe-t1': poeTierTop }"
            :title="isSplit ? 'Fold its mods back into the total' : `Show the mods behind this line${fracInside ? FRAC_INSIDE : ''}`"
            @click="actions!.toggleSplit(filter)">{{ poeTierText || `×${filter.sources.length}` }} {{ isSplit ? '▴' : '▾' }}</button>
          <span v-else-if="poe && poeEldritch" class="w-poe-tier" @mouseenter="modTipEnterNow" @mouseleave="modTipLeave"><component :is="poeEldritchMark" v-bind="poeEldritch" /></span>
          <span v-else-if="poe" class="w-poe-tier" :class="{ 'w-poe-t1': poeTierTop }" @mouseenter="modTipEnterNow" @mouseleave="modTipLeave">{{ poeTierText }}</span>
          <button :class="[$style.checkbox, { [$style.checked]: !isDisabled, [$style.uncheckedHint]: isDisabled && groupExpanded }, 'w-pc-check']"
            @click="toggleFilter" type="submit">
            <i :class="isDisabled ? 'far fa-square' : 'fas fa-check-square'" />
          </button>
          <!-- woke: a mercenary's skill row is a gem: its tooltip (Guy's rule, merc thread). -->
          <!-- woke: a tiered mod's ladder on hover (tooltip audit G5/I1, price-insight/mod-tip.ts). -->
          <!-- A PoE 2 granted skill's row shows its gem (filters/poe2/rows.ts). -->
          <button v-item-tip="filter.mercenary?.icon ? { name: filter.text } : filter.itemTip ? { name: filter.itemTip } : null" :class="$style.labelBtn" @click="smartToggle" type="submit"
            @mouseenter="e => { if (!poe) modTipEnter(e) }" @mouseleave="modTipLeave" :data-goto-spot="tierSpot">
            <img v-if="filter.mercenary?.icon"
              :src="filter.mercenary.icon">
            <span v-if="filter.not && miniFilter"
              :class="[$style.tag, $style['tag-not']]">{{ t('filters.tag_not') }}</span>
            <!-- woke: PoE mode wraps long mods in the game's colours, never cut short. -->
            <span v-if="poeKind" class="w-poe-row-text" :class="`w-poe-k-${poeKind.kind}`">
              <img v-if="poeKind.icon" class="w-poe-icon" :src="poeKind.icon" alt="">
              <span v-else-if="poeKind.corrupted" class="w-poe-corrupt" />
              <component :is="poeModText" class="w-pc-modtext" :text="text" :roll="roll?.value" :rolls="poePair" :ranges="poeRanges?.ranges" :top="poeRanges?.top" />
            </span>
            <div v-else class="search-text flex-1 relative flex min-w-0" style="line-height: calc(1rem * var(--w-text-user, 1));" :title="filter.itemTip ? undefined : (filter.tip ?? originTag?.label)">
              <span class="truncate"><item-modifier-text :text="text" :roll="roll?.value" /></span>
              <span class="search-text-full whitespace-pre-wrap"><item-modifier-text :text="text" :roll="roll?.value" /></span>
            </div>
          </button>
          <!-- woke: Tooltip lines (Guy's pick A, 2026-12-17): on hover, or a click into the row,
               a picked row's slider and Any / Near / Top take its text's place on this line,
               after the text's first words; nothing covers the next row. -->
          <div v-if="poe && !fracIds && !rollOptions && !filter.not && !isHidden && ((roll?.bounds && showSlider) || showRollPick)" class="w-poe-swap">
            <!-- Its first words still untick it on a click, as the whole text does. -->
            <button type="submit" class="w-poe-swap-name" :class="poeKind && `w-poe-k-${poeKind.kind}`" data-swap-name @click="smartToggle">
              <component :is="poeModText" class="w-pc-modtext" :text="text" :roll="roll?.value" :rolls="poePair" />
            </button>
            <stat-roll-slider v-if="roll && roll.bounds && showSlider"
              class="flex-1 min-w-0"
              v-model="sliderValue"
              :roll="roll.value"
              :dp="roll.dp"
              :bounds="roll.bounds"
              :plain="roll.plain"
            />
            <woke-roll-pick v-if="showRollPick" :filter="filter" />
          </div>
          <cluster-spot-tag v-if="filter.clusterSpot" :spot="filter.clusterSpot" />
          <button v-if="groupExpanded !== undefined"
            :class="$style.expandBtn" @click="toggleExpanded" type="button">
            <i :class="groupExpanded ? 'fas fa-chevron-down' : 'fas fa-chevron-right'" />
          </button>
        </div>
        <filter-modifier-tiers v-if="miniFilter && !showInputs && !poe"
          :filter="filter" :item="item" @mouseenter="modTipEnterNow" @mouseleave="modTipLeave"
          :class="{ 'mr-4': Boolean(rollOptions) }" />
        <slot name="inputs">
          <div v-if="showInputs"
            class="flex items-baseline gap-x-1 shrink-0 ml-auto">
            <!-- woke: Guy's pick B (12 Dec): a small Q20 tag; the words are on hover. -->
            <span v-if="showQ20Notice" data-q20-tag
              :class="$style.qualityLabel" :title="`Compared at ${calcQuality}% quality, as the trade site does.`">Q{{ calcQuality }}</span>
            <woke-swap-element v-if="hasSwap" :filter="filter" />
            <woke-swap-marker v-if="hasSwap" :filter="filter" />
            <woke-mod-worth-tag v-if="!filter.group" :stat-ref="filter.statRef" :item="item" />
            <button v-if="qTag != null" type="button" data-catalyst-tag
              class="w-num" :class="[$style.qTag, { [$style.qOn]: qOn }]"
              :title="qOn ? 'Only items with this catalyst quality or more. Click to search any quality.' : 'A catalyst raised this line. Click to only find items with the same catalyst quality.'"
              @click.stop="catalyst!.toggle()">Q{{ qTag }}</button>
            <img v-for="img of rollTags"
              :class="$style.rollTag" :src="img">
            <div class="flex gap-x-px" :class="$style.nums">
              <input :class="[$style['rollInput'], 'w-roll-input', { 'w-poe-drag': poe, [$style.catOnly]: catOnly === 'above', 'w-roll-cat': catOnly === 'above' }]" :placeholder="t('min')" :title="minTitle" :min="roll?.bounds?.min" :max="roll?.bounds?.max" :step="changeStep" type="number"
                ref="inputMinEl"
                v-model.number="inputMin" :data-wheel-from="roll?.default.min" @focus="inputFocus($event, 'min')" @input="wheeled"
                v-on="minDrag ?? {}">
              <input :class="[$style['rollInput'], 'w-roll-input', { [$style.catOnly]: catOnly === 'below', 'w-roll-cat': catOnly === 'below' }]" :placeholder="t('max')" :title="maxTitle" :min="roll?.bounds?.min" :max="roll?.bounds?.max" :step="changeStep" type="number"
                ref="inputMaxEl"
                v-model.number="inputMax" :data-wheel-from="roll?.default.max" @focus="inputFocus($event, 'max')" @input="wheeled">
              <!-- woke: keep the line, drop its numbers: one click on hover (Guy, timeless jewel thread).
                   Last in the box, so the inputs keep :first-of-type / :last-of-type. -->
              <button v-if="hasNumbers" type="button" :class="$style.clearNums" data-clear-nums
                title="Any value: empty both boxes" @click="clearNumbers">×</button>
            </div>
          </div>
          <filter-modifier-options v-else-if="miniFilter && rollOptions"
            :class="$style.miniRollOptions"
            show-checked="currentDisabled"
            :options="rollOptions"
            :filter="filter" />
        </slot>
      </div>
      <!-- woke: Tooltip lines keeps a picked row to one line; on hover or a click into it its
           slider and Any / Near / Top take the text's place on that line, after the text's first
           words (Guy's pick A, 2026-12-17). A fractured chip, options or a hidden-filter eye
           keep the line on show. -->
      <div class="flex pt-px" :class="poe && !fracIds && !rollOptions && !filter.not && !isHidden ? 'hidden' : ''" v-if="!miniFilter && !(poe && !fracIds && !rollOptions && !filter.not && !isHidden && ((roll?.bounds && showSlider) || showRollPick))">
        <div class="w-5 flex flex-shrink-0 items-start">
          <ui-popover v-if="isHidden" tag-name="div" class="flex" placement="right-start" boundary="#price-window" append-to="#price-window">
            <template #target>
              <span class="text-xs leading-none text-gray-600 cursor-pointer">
                <i class="fas fa-eye-slash" :class="{ 'faa-ring': !isDisabled }"></i>
              </span>
            </template>
            <template #content>
              <div style="max-width: 18.5rem;">{{ hiddenReason }}</div>
            </template>
          </ui-popover>
        </div>
        <div class="min-w-0 flex items-start gap-x-2" :class="showSlider ? 'flex-initial overflow-hidden' : 'flex-1'">
          <span v-if="filter.not"
            :class="[$style['tag'], $style['tag-not']]">{{ t('filters.tag_not') }}</span>
          <!-- woke (Guy's pick 2026-12-16): the chip reads "fractured", struck through when off. -->
          <button v-if="poe && fracIds" type="button" class="w-poe-chip w-poe-frac-chip" :class="{ on: fracOnly }" data-frac-chip
            :title="fracTitle"
            @click="toggleFractured">fractured</button>
          <template v-if="poe" />
          <!-- woke: a total's tag splits it; a fractured mod's tag switches only the
               fracture, the row keeping its tick and roll (Guy's pick 2026-12-16). -->
          <button v-else-if="showTag && (canSplit || fracToggle)" type="button" :data-frac-tag="fracToggle ? '' : null"
            :class="[$style['tag'], $style[`tag-${tag}`], $style.splitTag]"
            :title="fracToggle ? fracTitle : isSplit ? 'Fold its mods back into the total' : 'Split into the mods behind this total, each with its own min and ⇄'"
            @click="fracToggle ? toggleFractured() : actions!.toggleSplit(filter)">{{ t(`filters.tag_${tag.replace('-', '_')}`) }}<template v-if="!fracToggle">{{ filter.sources.length > 1 ? ` x ${filter.sources.length}` : '' }} <i :class="isSplit ? 'fas fa-caret-up' : 'fas fa-caret-down'" /></template></button>
          <!-- woke (PoE 2): a desecrated, crafted or rune row says so (filters/poe2/rows.ts). -->
          <span v-else-if="originTag" data-origin-tag
            :class="[$style['tag'], $style[`tag-${originTag.cls}`]]" :title="originTag.label">{{ originTag.word }}</span>
          <span v-else-if="showTag"
            :class="[$style['tag'], $style[`tag-${tag}`]]">{{ t(`filters.tag_${tag.replace('-', '_')}`) }}{{ (filter.sources.length > 1) ? ` x ${filter.sources.length}` : null }}</span>
          <filter-modifier-tiers v-if="!showBounds() && !poe"
            :filter="filter" :item="item" @mouseenter="modTipEnterNow" @mouseleave="modTipLeave" />
          <filter-modifier-options v-if="rollOptions"
            show-checked="always"
            :options="rollOptions"
            :poe="poe"
            :filter="filter" />
        </div>
        <stat-roll-slider v-if="roll && roll.bounds && showSlider"
          class="flex-1 min-w-0 mr-2" :class="{ 'ml-2': showBoundsTagGap }"
          v-model="sliderValue"
          :roll="roll.value"
          :dp="roll.dp"
          :bounds="roll.bounds"
          :plain="roll.plain"
        />
        <woke-roll-pick v-if="showRollPick" :filter="filter" />
        <div v-else style="width: calc(2*3rem + 1px)" />
      </div>
      <div v-if="filter.reminderText && !miniFilter" :class="$style.reminderText" data-reminder-text :data-layout-ok="filter.statRef.startsWith('Has Room: ') ? 'Temple room reminders are one line by design, the whole text shows on hover' : undefined">
        <div>{{ filter.reminderText }}</div>
      </div>
      <div v-if="catOnly && !miniFilter && roll?.plain" :class="$style.catHint" data-catalyst-hint>{{ catOnly === 'above'
        ? `Above ${roll.plain.max}: only catalysed items match.`
        : `Below ${roll.plain.min}: only catalysed items match.` }}</div>
    </div>
    <modifier-anointment v-if="filter.oils" class="self-center" :filter="filter" />
  </div>
</template>

<script lang="ts">
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'

// PoE 2 rows marked by where their mod comes from (filters/poe2/rows.ts).
const ORIGIN_TAGS = {
  desecrated: { word: 'Desecrated', cls: 'desecrated', label: 'Desecrated modifier' },
  crafted: { word: 'Crafted', cls: 'crafted', label: 'Crafted modifier' },
  rune: { word: 'Rune', cls: 'enchant', label: 'Rune or soul core modifier' }
} as const
import { mayHaveTiers, useModTipHover } from '@/web/woke/price-insight/mod-tip-hover'
import { defineAsyncComponent, defineComponent, PropType, computed, ref, nextTick, useCssModule, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { rowLabel } from './row-label'
import UiPopover from '@/web/ui/Popover.vue'
import StatRollSlider from '../../ui/StatRollSlider.vue'
import ItemModifierText from '../../ui/ItemModifierText.vue'
import FilterModifierOptions, { RollOption } from './FilterModifierOptions.vue'
import FilterModifierTiers from './FilterModifierTiers.vue'
import WokeModWorthTag from '@/web/woke/price-insight/ModWorthTag.vue'
import WokeRollPick from '@/web/woke/price-insight/RollPick.vue'
import { canPickRoll, isOpenBound } from '@/web/woke/price-insight/roll-presets'
import { useSwap } from '@/web/woke/harvest-swap/useSwap'
import { useStatActions } from '@/web/woke/price-insight/stat-actions'
import { fracturedOnlyIds, isFracturedOnly, setFracturedOnly } from '@/web/woke/price-insight/pseudo-split'
import { tagQuality, useCatalystFilter } from '@/web/woke/price-insight/catalyst-filter'
import { onlyCatalysed } from '@/web/ui/catalyst-zone'
import { AppConfig } from '@/web/Config'
import { ItemCategory, ItemRarity, ParsedItem } from '@/parser'
import { getTradeMaxQuality } from '@/parser/calc-q20.js'
import { FilterTag, StatFilter, INTERNAL_TRADE_IDS } from './interfaces'
import { SearchMode as MercSearchMode } from './pseudo/mercenary.js'
import { ModifierType } from '@/parser/modifiers'
import { poeKit } from '@/web/woke/price-insight/window-style'

export default defineComponent({
  directives: { ItemTip: vItemTip },
  components: { WokeModWorthTag, ClusterSpotTag: defineAsyncComponent(() => import('@/web/woke/cluster-type/ClusterSpotTag.vue')), WokeSwapMarker: defineAsyncComponent(() => import('@/web/woke/harvest-swap/SwapMarker.vue')), WokeSwapElement: defineAsyncComponent(() => import('@/web/woke/harvest-swap/SwapElementPick.vue')), WokeRollPick, ItemModifierText, ModifierAnointment: defineAsyncComponent(() => import('./FilterModifierAnointment.vue')), FilterModifierOptions, FilterModifierTiers, StatRollSlider, UiPopover },
  emits: ['update:groupExpanded'],
  props: {
    filter: {
      type: Object as PropType<StatFilter>,
      required: true
    },
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    },
    groupExpanded: {
      type: Boolean,
      default: undefined
    },
    grouped: {
      type: Boolean
    },
    // woke: PoE mode (price-insight/window-style.ts).
    poe: {
      type: Boolean
    }
  },
  setup (props, ctx) {
    // woke: the ⇄ marker's code only loads for a mod that can be swapped.
    const swap = useSwap()
    const hasSwap = computed(() => !props.filter.group && swap?.candidateFor(props.filter) != null)
    // woke: pseudo split and the right-click menu (price-insight/stat-actions.ts).
    const actions = useStatActions()
    // woke: the Q tag on rows a catalyst raised (price-insight/catalyst-filter.ts).
    const catalyst = useCatalystFilter()
    const qTag = computed(() => catalyst?.filter.value ? tagQuality(props.filter, catalyst.filter.value) : undefined)
    const qOn = computed(() => catalyst?.filter.value?.disabled === false)
    // woke: the search leaves out every item without catalyst quality (Guy's pick B).
    const catOnly = computed(() => props.filter.roll && !props.filter.disabled
      ? onlyCatalysed(props.filter.roll.min, props.filter.roll.max, props.filter.roll.plain, props.filter.roll.bounds)
      : undefined)
    const canSplit = computed(() => actions?.canSplit(props.filter) ?? false)
    // woke: a fractured mod folded into a total has no row of its own (one line
    // per mod); the split lists it, with PoE mode's "Fractured only".
    const fracInside = computed(() => props.poe && canSplit.value && props.filter.tag === FilterTag.Pseudo &&
      props.filter.sources.some(s => s.modifier.info.type === ModifierType.Fractured))
    const isSplit = computed(() => actions?.isSplit(props.filter) ?? false)
    const splitChild = computed(() => actions?.isChild(props.filter) ?? false)
    // A hybrid's other line, moved under its split row: indented with it.
    const hybridPart = computed(() => actions?.hybridPart(props.filter) != null)
    const $style = useCssModule()

    watch(() => props.filter.disabled && props.groupExpanded, (uncheckedHint) => {
      if (!uncheckedHint) return

      const animations = document.getAnimations().filter(animation =>
        animation instanceof CSSAnimation &&
        animation.animationName === $style.uncheckedHintAnim)
      const time = animations.find(animation =>
        animation.currentTime !== 0)?.currentTime ?? 0
      for (const animation of animations) {
        animation.currentTime = time
      }
    }, { flush: 'post' })

    const showTag = computed(() =>
      props.filter.tag !== FilterTag.Property &&
      props.filter.tag !== FilterTag.MercenarySupport &&
      props.filter.tradeId[0] !== 'item.has_empty_modifier' &&
      props.item.info.refName !== 'Chronicle of Atzoatl' &&
      props.item.info.refName !== 'Mirrored Tablet' &&
      props.item.info.refName !== 'Filled Coffin' &&
      props.item.category !== ItemCategory.Gem &&
      !(props.item.rarity === ItemRarity.Unique && props.filter.tag === FilterTag.Explicit && (props.filter.roll?.bounds || props.filter.hidden) && !props.grouped)
    )

    const showQ20Notice = computed(() => {
      return [
        'item.armour',
        'item.evasion_rating',
        'item.energy_shield',
        'item.ward',
        'item.total_dps',
        'item.physical_dps'
      ].includes(props.filter.tradeId[0])
    })

    const calcQuality = computed(() => getTradeMaxQuality(props.item))

    // woke: the boxes had no label once filled ("44" next to a grey "max").
    const minTitle = computed(() => {
      const v = props.filter.roll?.min
      if (typeof v !== 'number') return 'Search minimum: empty, so any value matches.'
      const own = props.filter.roll?.value
      const under = typeof own === 'number' && v < own ? ` It starts a little under this item's ${own} so close rolls show too.` : ''
      return `Search minimum: listings need at least ${v}.${under}`
    })
    const maxTitle = computed(() => {
      const v = props.filter.roll?.max
      return typeof v === 'number' ? `Search maximum: listings need at most ${v}.` : 'Search maximum: empty, so no upper limit.'
    })

    const inputMinEl = ref<HTMLInputElement | null>(null)
    const inputMaxEl = ref<HTMLInputElement | null>(null)

    const sliderValue = computed<Array<number | '' | undefined>>({
      get () {
        const roll = props.filter.roll!
        return [roll.min, roll.max]
      },
      set (value) {
        const roll = props.filter.roll!
        const editedEl = (typeof value[0] === 'number' && value[0] !== roll.min)
          ? inputMinEl
          : (typeof value[1] === 'number' && value[1] !== roll.max) ? inputMaxEl : null
        roll.min = value[0]
        roll.max = value[1]
        if (editedEl) {
          nextTick(() => {
            editedEl.value!.focus()
          })
        }
        props.filter.disabled = false
      }
    })

    // A number changed without focus (the mouse wheel) switches the row on, as
    // clicking into the box does.
    function wheeled (e: Event) {
      if (!document.hasFocus() || document.activeElement !== e.target) props.filter.disabled = false
    }

    function inputFocus (e: FocusEvent, type: 'min' | 'max') {
      const target = e.target as HTMLInputElement
      if (target.value === '') {
        if (type === 'max') {
          props.filter.roll!.max = props.filter.roll!.default.max
        } else if (type === 'min') {
          props.filter.roll!.min = props.filter.roll!.default.min
        }
        nextTick(() => {
          target.select()
        })
      } else {
        target.select()
      }
      props.filter.disabled = false
    }

    function modClick (e: MouseEvent): boolean {
      if (!actions || props.filter.group) return false
      if (e.ctrlKey) { actions.searchOnly(props.filter); return true }
      if (e.altKey && actions.canExclude(props.filter)) { actions.toggleExclude(props.filter); return true }
      return false
    }

    function toggleFilter (e: MouseEvent) {
      if (e.detail === 0) return
      e.preventDefault()
      // woke: Ctrl + Click ticks this row alone, Alt + Click excludes it (the right-click menu's lines).
      if (modClick(e)) return

      props.filter.disabled = !props.filter.disabled
    }

    function toggleExpanded () {
      ctx.emit('update:groupExpanded', !props.groupExpanded)
    }

    // woke: Tooltip lines (Guy, 2026-12-17): a hover never moves the UI around it. Before a
    // picked row's slider takes its text's place, its line's height is held, so the row,
    // and every row under it, stays put however the hidden text would reflow.
    const swapHot = ref({ on: false, height: 0, hover: false, focus: false })
    function swapHotSet (e: Event, why: 'hover' | 'focus', on: boolean) {
      if (!props.poe) return
      const row = e.currentTarget as HTMLElement
      if (why === 'focus' && !on && row.contains((e as FocusEvent).relatedTarget as Node | null)) return
      const next = { ...swapHot.value, [why]: on }
      const want = next.hover || next.focus
      if (want && !swapHot.value.on) {
        const line = row.querySelector<HTMLElement>(':scope > div > div:first-child')
        if (!line || !row.querySelector('.w-poe-swap')) { swapHot.value = next; return }
        swapHot.value = { ...next, on: true, height: line.getBoundingClientRect().height }
      } else if (!want) {
        swapHot.value = { ...next, on: false, height: 0 }
      } else {
        swapHot.value = next
      }
    }

    function smartToggle (e: MouseEvent) {
      if (e.detail === 0) return
      e.preventDefault()
      if (modClick(e)) return

      if (!props.filter.disabled && props.groupExpanded === true) {
        ctx.emit('update:groupExpanded', false)
      } else {
        props.filter.disabled = !props.filter.disabled

        if (!props.filter.disabled && props.groupExpanded === false) {
          ctx.emit('update:groupExpanded', true)
        }
      }
    }

    const { t, te } = useI18n()

    // woke: PoE mode's "Fractured only": the row searches the fractured copy of its mod.
    // The chip sits on a fractured mod's row, and on any row the menu switched.
    // PoE mode's code (poe-kit.ts) is loaded before a PoE row is drawn.
    const kit = props.poe ? poeKit.value : null
    const fracOnly = computed(() => !props.filter.group && isFracturedOnly(props.filter, props.item))
    // None on a Harvest swap pick: its search would mix fractured and any-copy ids.
    const fracIds = computed(() => props.filter.swapPick ? undefined : kit?.fracturedIds(props.filter) ?? (fracOnly.value ? props.filter.tradeId : undefined))
    // Standard mode: the tag of a fractured mod's row (or a row the menu made
    // fractured only) is the switch, as PoE mode's chip is.
    const fracToggle = computed(() => !props.poe && !props.filter.group && !props.filter.swapPick && (fracOnly.value ||
      (props.filter.sources.length === 1 && props.filter.sources[0].modifier.info.type === ModifierType.Fractured &&
        fracturedOnlyIds(props.filter, props.item) != null)))
    const fracTitle = computed(() => fracOnly.value ? 'Fractured copies only: click for any copy' : 'Any copy: click for fractured only')
    function toggleFractured () {
      setFracturedOnly(props.filter, props.item, !fracOnly.value)
    }

    // Only PoE rows listen for the drag.
    const drag = kit?.useDragNumber({
      get: () => {
        const roll = props.filter.roll!
        return typeof roll.min === 'number' ? roll.min : roll.value
      },
      set: (v) => {
        const max = props.filter.roll!.max
        props.filter.roll!.min = (typeof max === 'number') ? Math.min(v, max) : v
        props.filter.disabled = false
      },
      step: () => {
        const roll = props.filter.roll!
        if (roll.dp) return 0.1
        const b = roll.bounds
        return (b && b.max - b.min > 50) ? 5 : 1
      }
    })
    const minDrag = drag && {
      mousedown: drag.onMouseDown,
      pointerdown: drag.onPointerDown,
      pointermove: drag.onPointerMove,
      pointerup: drag.onPointerUp,
      pointercancel: drag.onPointerUp
    }

    // woke: the mod's tier tooltip (price-insight/mod-tip-hover.ts).
    const { enter: modTipEnter, enterNow: modTipEnterNow, leave: modTipLeave } = useModTipHover(() => props)
    const tierSpot = computed(() => props.filter.tradeId[0] === 'item.base_percentile' ? 'base-percentile' : mayHaveTiers(props.filter) ? 'mod-tiers' : undefined)

    return {
      swapHot,
      swapHotSet,
      modTipEnter,
      modTipEnterNow,
      modTipLeave,
      tierSpot,
      catalyst,
      qTag,
      qOn,
      catOnly,
      fracIds,
      fracOnly,
      toggleFractured,
      fracToggle,
      fracTitle,
      minDrag,
      poeKind: computed(() => kit?.poeLook(props.filter)),
      originTag: computed(() => props.filter.origin ? ORIGIN_TAGS[props.filter.origin] : undefined),
      poeTierText: computed(() => kit?.poeTier(props.filter) ?? ''),
      // A unique's ranges in the line, as the game's Alt view shows them (pick C, WOKEPOET-420).
      poeRanges: computed(() => kit?.uniqueLineRanges(props.filter, props.item)),
      poePair: computed(() => kit?.rollPair(props.filter)),
      poeModText: kit?.PoeModText,
      poeEldritch: computed(() => kit?.eldritchMark(props.filter) ?? null),
      poeEldritchMark: kit?.EldritchMark,
      poeTierTop: computed(() => kit?.isTopTier(kit.poeTier(props.filter)) ?? false),
      actions,
      canSplit,
      fracInside,
      FRAC_INSIDE: '. One of them is fractured: its row has the fractured switch.',
      isSplit,
      splitChild,
      hybridPart,
      hasSwap,
      t,
      showTag,
      showQ20Notice,
      calcQuality,
      minTitle,
      maxTitle,
      inputMinEl,
      inputMaxEl,
      sliderValue,
      inputMin: computed({
        get () { return props.filter.roll!.min },
        set (value: '' | number | undefined) { props.filter.roll!.min = value }
      }),
      inputMax: computed({
        get () { return props.filter.roll!.max },
        set (value: '' | number | undefined) { props.filter.roll!.max = value }
      }),
      // A fractured item's fractured row searches the fractured copy under its explicit tag.
      tag: computed(() => (props.filter.tradeId[0]?.startsWith('fractured.') && String(props.filter.tag).startsWith('explicit'))
        ? FilterTag.Fractured
        : props.filter.tag),
      miniFilter: computed(() => !props.filter.hidden && (
        props.filter.tag === FilterTag.MercenarySupport ||
        (props.filter.tag === FilterTag.Property && props.item.info.refName === 'Mercenary Warrant') ||
        props.item.info.refName === 'Mirrored Tablet' ||
        props.item.info.refName === 'Filled Coffin' ||
        props.item.category === ItemCategory.Gem
      )),
      // TODO: change
      changeStep: computed(() => props.filter.roll!.dp ? 0.01 : 1),
      showInputs: computed(() => props.filter.roll != null && !props.filter.oils),
      rollOptions: computed<RollOption[] | undefined>(() => {
        if (props.filter.tag === FilterTag.MercenarySupport && props.filter.option) {
          return [
            { text: t('filters.option_merc_required'), value: MercSearchMode.Required },
            { text: t('filters.option_merc_optional'), value: MercSearchMode.Optional }
          ]
        }
        // The open-affix rows are one per side (the Prefixes / Suffixes heading's
        // "1 empty" chip adds each), so they offer no side to pick.
      }),
      fontSize: computed(() => AppConfig().fontSize),
      isDisabled: computed(() => props.filter.disabled),
      text: computed(() => {
        if (!INTERNAL_TRADE_IDS.includes(props.filter.tradeId[0])) {
          // woke: a swap pick searches other elements: the row says which.
          const pick = props.filter.swapPick
          if (pick) {
            const words = pick.keys.map(k => k.label)
            const said = words.length > 1 ? `${words.slice(0, -1).join(', ')} or ${words[words.length - 1]}` : words[0]
            return props.filter.text.replace(pick.own, said)
          }
          return props.filter.text
        } else {
          // woke: PoE 2's own rows (Spirit, Augmentable Sockets, Gem Sockets) have no app
          // string: their own text, never the raw key (ITEM.RUNE_SOCKETS).
          return rowLabel({ t, te }, props.filter.tradeId[0], props.filter.text, props.filter.roll)
        }
      }),
      roll: computed(() => props.filter.roll),
      isHidden: computed(() => props.filter.hidden != null),
      rollTags: computed(() => {
        const out: string[] = []
        for (const source of props.filter.sources) {
          // Mercenary gems' sources have no stat (the types can't say so).
          if (!source.stat) return []
          if (source.stat.roll?.generation === 'volatile') {
            out.push('/images/VolatileVaalOrb.png'); break
          } else if (source.stat.roll?.generation === 'reflecting') {
            out.push('/images/ReflectingMist.png'); break
          }
        }
        const increased = props.filter.sources.some(source =>
          source.modifier.info.rollIncr &&
          source.stat.roll && !source.stat.roll.unscalable)
        if (increased && qTag.value == null) {
          out.push('/images/increased.png')
        }
        return out
      }),
      hiddenReason: computed(() => t(props.filter.hidden!)),
      showBounds: () => props.item.rarity === ItemRarity.Unique,
      // Map and heist stats have no real range to draw, only a placeholder top.
      showSlider: computed(() => {
        const bounds = props.filter.roll?.bounds
        return Boolean(bounds && bounds.max > bounds.min && !isOpenBound(bounds.min) && !isOpenBound(bounds.max))
      }),
      showBoundsTagGap: computed(() => Boolean(showTag.value || props.filter.not)),
      showRollPick: computed(() => canPickRoll(props.filter) && props.item.category !== ItemCategory.Map),
      hasNumbers: computed(() => {
        const roll = props.filter.roll
        return roll != null && (typeof roll.min === 'number' || typeof roll.max === 'number')
      }),
      clearNumbers () {
        const roll = props.filter.roll
        if (!roll) return
        roll.min = ''
        roll.max = ''
        props.filter.disabled = false
      },
      inputFocus,
      wheeled,
      toggleFilter,
      toggleExpanded,
      smartToggle
    }
  }
})
</script>

<style lang="postcss" module>
.filter.splitChild {
  padding-left: theme('spacing.5');
  border-bottom-style: dashed;
}

.splitTag {
  cursor: pointer;
  &:hover { filter: brightness(1.25); }
}

.filter {
  padding: theme('spacing.2') 0;
  border-bottom: 1px solid theme('colors.gray.700');
  display: flex;
  align-items: baseline;
  position: relative;
}
.filter.grouped {
  padding-left: theme('spacing.5');
}

.checkbox {
  display: flex;
  min-width: theme('width.5');
  margin-top: -99px; /* not allowed to extend baseline */

  &:not(.checked) {
    color: theme('colors.gray.500');
  }

  &.uncheckedHint {
    animation: uncheckedHintAnim 0.5s ease-out infinite alternate;
  }
}

@keyframes uncheckedHintAnim {
  from {
    color: theme('colors.gray.700');
  }
  to {
    color: theme('colors.gray.500');
  }
}

.labelBtn {
  display: flex;
  align-items: baseline;
  min-width: 0;
  text-align: left;

  & > img {
    width: theme('width.4');
    margin-right: theme('spacing.1');
    position: relative;
    top: 0.125rem;
    margin-top: -99px; /* not allowed to extend baseline */
  }

  & > .tag {
    margin-right: theme('spacing.1');
  }
}

.expandBtn {
  display: flex;
  min-width: theme('width.5');
  padding-left: theme('spacing[1.5]');
  color: theme('colors.gray.500');
  margin-top: -99px; /* not allowed to extend baseline */
}

.rollInput {
  background: var(--w-pc-well, theme('colors.gray.900'));
  @apply text-gray-300;
  @apply text-center;
  width: calc(3rem * (1 + (var(--w-text-user, 1) - 1) / 2)); /* half the text growth: mod names need the room */
  @apply px-1;
  @apply border border-transparent;

  &:first-of-type { @apply rounded-l; }
  &:last-of-type { @apply rounded-r; }

  &::placeholder {
    @apply text-gray-700;
    font-size: calc(0.8125rem * var(--w-text-user, 1));
  }

  /* &:not(:placeholder-shown) { @apply border-gray-600; } */

  &:focus {
    @apply border-gray-500;
    cursor: none;
  }
}

/* woke: the × that empties both boxes, on hover only. It sits just left of the
   min box, over the end of the mod's text, so it never covers a box you type in. */
.nums { position: relative; }
.clearNums {
  display: none;
  position: absolute;
  top: 0;
  bottom: 0;
  right: 100%;
  width: 1.2rem;
  align-items: center;
  justify-content: center;
  background: rgba(10, 8, 6, 0.9);
  color: var(--w-accent, theme('colors.gray.300'));
  border: 1px solid var(--w-line, theme('colors.gray.700'));
  @apply rounded-l;
  line-height: 1;
}
.nums:hover .clearNums { display: flex; }
.clearNums:hover { color: #fff; }

.qualityLabel {
  margin: 0 theme('spacing.1') 0 theme('spacing.2');
  padding: 0 4px;
  border: 1px solid var(--w-line);
  border-radius: 2px;
  color: var(--w-dim);
  font-family: var(--w-body);
  font-size: var(--w-fs-xs);
  line-height: 1.3;
  white-space: nowrap;
  font-variant: normal;
  text-transform: none;
  cursor: help;
}

.miniRollOptions {
  margin: -99px 0; /* not allowed to extend baseline */
  margin-left: auto;
}

.tag {
  padding: 0 theme('spacing.1');
  border-radius: theme('borderRadius.DEFAULT');
  font-size: theme('fontSize.xs');
  line-height: 1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: clip;
}
.tag-variant {
  @apply bg-yellow-700 text-yellow-100; }
.tag-eldritch {
  background: linear-gradient(to right, theme('colors.red.700'), theme('colors.blue.700'));
}
.tag-explicit-shaper,
.tag-explicit-elder,
.tag-explicit-crusader,
.tag-explicit-hunter,
.tag-explicit-redeemer,
.tag-explicit-warlord,
.tag-explicit-delve,
.tag-explicit-veiled,
.tag-explicit-incursion,
.tag-explicit-infamous,
.tag-explicit-essence,
.tag-explicit-rareonly {
  display: flex;
  align-items: center;
  @apply -mx-1 pl-0.5 gap-x-0.5 text-gray-600;
  text-shadow: 0 0 4px var(--w-pc-well, theme('colors.gray.900'));
  overflow: clip visible;
  min-width: 0;

  &::before {
    background-size: contain;
    @apply w-5 h-5 -my-5;
    content: '';
    flex-shrink: 0;
  }
}
.tag-explicit-shaper::before {
  background-image: url('/images/influence-Shaper.png'); }
.tag-explicit-elder::before {
  background-image: url('/images/influence-Elder.png'); }
.tag-explicit-crusader::before {
  background-image: url('/images/influence-Crusader.png'); }
.tag-explicit-hunter::before {
  background-image: url('/images/influence-Hunter.png'); }
.tag-explicit-redeemer::before {
  background-image: url('/images/influence-Redeemer.png'); }
.tag-explicit-warlord::before {
  background-image: url('/images/influence-Warlord.png'); }
.tag-explicit-delve::before {
  background-image: url('/images/delve.png'); }
.tag-explicit-veiled::before {
  background-image: url('/images/veiled.png'); }
.tag-explicit-incursion::before {
  background-image: url('/images/incursion.png'); }
.tag-explicit-infamous::before {
  background-image: url('/images/mercenary.png'); }
.tag-explicit-essence::before {
  background-image: url('/images/essence.png'); }
.tag-explicit-rareonly::before {
  background-image: url('/images/rareonly.png'); }

.tag-corrupted,
.tag-brick {
  @apply bg-red-700 text-red-100; }
.tag-fractured {
  @apply bg-orange-300 text-black; }
.tag-desecrated {
  background: var(--w-mod-desecrated); color: #10180a; }
.tag-crafted, .tag-synthesised {
  @apply bg-blue-600 text-blue-100; }
.tag-implicit,
.tag-explicit,
.tag-mercenary-primary,
.tag-mercenary-secondary,
.tag-mercenary-utility,
.tag-filter-group {
  @apply -mx-1 text-gray-600;
  text-shadow: 0 0 4px var(--w-pc-well, theme('colors.gray.900'));
}
.tag-scourge {
  @apply bg-orange-600 text-white; }
.tag-foulborn {
  @apply bg-pink-700 text-white; }
/* The game's light purple for a Vestigial implicit. */
.tag-vestigial {
  background: var(--w-mod-vestigial); color: #1d1228; }
.tag-enchant {
  @apply bg-indigo-200 text-black; }
.tag-pseudo,
.tag-not {
  @apply bg-gray-700 text-black; }

/* The catalyst's tag: blue like the game's quality, filled while it filters. */
/* woke: a min (or max) only catalysed items reach. */
.rollInput.catOnly {
  color: var(--w-r-magic);
  border-color: color-mix(in srgb, var(--w-r-magic) 55%, transparent);
}
/* Room reminder text (temple rooms): one line, full text on hover. */
.reminderText {
  font-style: italic;
  white-space: pre;
  cursor: default;
  position: relative;
  margin-left: 1.25rem;

  & > div {
    color: var(--w-dim);
    background: var(--w-pc-window);
    min-width: min-content;
    box-sizing: content-box;
    padding-right: theme('spacing.2');
  }

  &::after {
    position: absolute;
    inset: 0;
    content: '';
    pointer-events: none;
    background: linear-gradient(to left, var(--w-pc-window), transparent 6rem);
  }

  .filter:not(:hover) & {
    overflow: hidden;
  }
  .filter:hover &::after {
    opacity: 0;
  }
}
.catHint {
  font-size: var(--w-fs-xs);
  color: var(--w-r-magic);
  padding-left: 1.25rem;
}
.qTag {
  font-size: var(--w-fs-xs); font-weight: 700; line-height: 1; align-self: center;
  padding: 1px 3px; border-radius: 2px;
  color: var(--w-r-magic); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--w-r-magic) 45%, transparent);
}
.qTag:hover { box-shadow: inset 0 0 0 1px var(--w-r-magic); }
.qOn { color: #fff; background: color-mix(in srgb, var(--w-r-magic) 45%, transparent); box-shadow: inset 0 0 0 1px var(--w-r-magic); }

.rollTag {
  width: theme('width.5');
  position: relative;
  top: 0.3125rem;
  margin-top: -99px; /* not allowed to extend baseline */
}
</style>

<style lang="postcss">
.search-text-full {
  position: absolute;
  left: 0px;
  right: 0px;
  top: -2px;
  padding-top: 2px;
  padding-bottom: 1px;
  z-index: 10;

  .search-text:not(:hover) & {
    display: none;
  }

  .search-text:hover & {
    @apply bg-gray-700;
  }
}
</style>
