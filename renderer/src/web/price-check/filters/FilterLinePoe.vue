<template>
  <!-- woke: PoE mode (window-style.ts). An unpicked stat row drawn as a tooltip line;
       clicking anywhere on it, empty space too, picks it, and FiltersBlock then draws it as a FilterModifier row. -->
  <div class="w-poe-line" @click="onClick">
    <span v-if="eldritch" class="w-poe-tier" @mouseenter="modTip.enterNow" @mouseleave="modTip.leave"><EldritchMark v-bind="eldritch" /></span>
    <span v-else class="w-poe-tier" :class="{ 'w-poe-t1': isTopTier(tier) }" @mouseenter="modTip.enterNow" @mouseleave="modTip.leave">{{ tier || modCount }}</span>
    <!-- woke: a tiered mod's ladder opens from its tier only (Guy, 2026-12-17): hovering a row
         opens its slider, and two things at once felt awkward (price-insight/mod-tip-hover.ts). -->
    <button type="button" class="w-poe-line-text" :class="`w-poe-k-${look.kind}`" v-item-tip="filter.itemTip ? { name: filter.itemTip } : null">
      <span v-if="look.corrupted" class="w-poe-corrupt" />
      <img v-else-if="look.icon" class="w-poe-icon" :src="look.icon" alt="">
      <img v-if="filter.mercenary?.icon" class="w-poe-icon" :src="filter.mercenary.icon" alt="">
      <span v-if="filter.not" class="w-poe-not">{{ t('filters.tag_not') }}</span>
      <poe-mod-text class="w-pc-modtext" :text="text" :roll="filter.roll?.value" :rolls="pair" :ranges="ranges?.ranges" :top="ranges?.top" />
    </button>
    <cluster-spot-tag :spot="filter.clusterSpot" />
    <!-- The catalyst's Q tag, as on the picked row: it switches the catalyst quality filter, not the line. -->
    <button v-if="qTag != null" type="button" data-catalyst-tag
      class="w-poe-qtag" :class="{ on: qOn }"
      :title="qOn ? 'Only items with this catalyst quality or more. Click to search any quality.' : 'A catalyst raised this line. Click to only find items with the same catalyst quality.'"
      @click="catalyst!.toggle()">Q{{ qTag }}</button>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from '@/web/i18n'
import { rowLabel } from './row-label'
import PoeModText from '@/web/woke/price-insight/PoeModText.vue'
import { useStatActions } from '@/web/woke/price-insight/stat-actions'
import { poeLook, poeTier, poeModCount, isTopTier, eldritchMark } from '@/web/woke/price-insight/poe-kind'
import EldritchMark from '@/web/woke/price-insight/EldritchMark.vue'
import { tagQuality, useCatalystFilter } from '@/web/woke/price-insight/catalyst-filter'
import { rollPair } from '@/web/woke/price-insight/roll-pair'
import { uniqueLineRanges } from '@/web/woke/price-insight/unique-roll'
import type { ParsedItem } from '@/parser'
import { INTERNAL_TRADE_IDS, StatFilter } from './interfaces'
import ClusterSpotTag from '@/web/woke/cluster-type/ClusterSpotTag.vue'
import { useModTipHover } from '@/web/woke/price-insight/mod-tip-hover'
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'

const props = defineProps<{ filter: StatFilter, item?: ParsedItem }>()
const { t, te } = useI18n()
const actions = useStatActions()
const modTip = useModTipHover(() => props)

const catalyst = useCatalystFilter()
const qTag = computed(() => catalyst?.filter.value ? tagQuality(props.filter, catalyst.filter.value) : undefined)
const qOn = computed(() => catalyst?.filter.value?.disabled === false)
const look = computed(() => poeLook(props.filter))
const tier = computed(() => poeTier(props.filter))
const modCount = computed(() => poeModCount(props.filter))
// A unique's ranges in the line, as the game's Alt view shows them (pick C, WOKEPOET-420).
const ranges = computed(() => props.item ? uniqueLineRanges(props.filter, props.item) : undefined)
const eldritch = computed(() => eldritchMark(props.filter))
const pair = computed(() => rollPair(props.filter))
// PoE 2's own rows (Spirit, Augmentable Sockets, Gem Sockets) have no app string: their own text.
const text = computed(() => INTERNAL_TRADE_IDS.includes(props.filter.tradeId[0])
  ? rowLabel({ t, te }, props.filter.tradeId[0], props.filter.text, props.filter.roll)
  : props.filter.text)

// Anywhere on the line picks it, apart from its own Q tag.
// No stopPropagation on that: the overlay's own click listeners must still see every click.
function onClick (e: MouseEvent) {
  const btn = (e.target as HTMLElement).closest('button')
  if (btn && !btn.classList.contains('w-poe-line-text')) return
  // woke: Ctrl+click searches this mod alone, as on a picked row (WOKEPOET-1039).
  if (e.ctrlKey && actions) {
    actions.searchOnly(props.filter)
    return
  }
  props.filter.disabled = false
}
</script>
