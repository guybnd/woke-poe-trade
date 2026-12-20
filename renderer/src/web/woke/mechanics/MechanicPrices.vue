<template>
  <div>
    <template v-for="g in shownGroups" :key="g.label">
      <div class="w-group-label">{{ g.label }}</div>
      <div v-if="g.kinds && top == null && items.length" :class="$style.kinds">
        <WChip v-for="k in g.kinds" :key="k.id" clickable :active="picked === k.id" :title="picked === k.id ? 'Show all' : `Show only ${k.label}`" @click="picked = picked === k.id ? null : k.id">
          <WIcon :src="k.icon" />{{ k.label }}
        </WChip>
      </div>
      <WSkeleton v-if="!items.length" :rows="Math.min(top ?? 4, 4)" />
      <div v-else-if="g.thinOnly" class="w-faint text-xs" style="padding: 2px var(--w-pad) 6px;">Only thin-market prices here, and Skip low confidence hides them.</div>
      <div v-else-if="!g.rows.length" class="w-faint text-xs" style="padding: 2px var(--w-pad) 6px;">{{ g.picked ? `Nothing priced from ${g.picked.label}.` : 'poe.ninja has no prices for these.' }}</div>
      <div v-for="row in g.rows" :key="row.item.name" class="w-row" :class="$style.priceGrid">
        <!-- The value bar is the row's ground: its share of the group's top price. -->
        <span :class="$style.fill" :style="{ width: barWidth(row.chaos, g.max) }" aria-hidden="true" />
        <span v-item-tip="row.item" class="flex items-center gap-1" :class="$style.name">
          <WIcon v-if="row.kind" :src="row.kind.icon" :title="`The ${row.kind.label}`" />
          <WIcon v-else :src="rowIcon(row.item)" fallback="fas fa-coins" /><span :class="$style.label">{{ row.rowName ?? row.item.name }}</span><span v-if="row.tag" class="w-faint ml-1 text-xs" :class="$style.tag">{{ row.tag }}</span>
          <span v-if="row.item.day1" class="w-faint ml-1 text-xs" :class="$style.tag" :title="EST_TITLE" data-est>est.</span>
          <span v-if="rankTag(row, g)" class="ml-1" :class="[$style.rank, rankTag(row, g) === 'best' ? 'w-up' : 'w-faint']" :data-rank="rankTag(row, g)">{{ rankTag(row, g) }}</span>
        </span>
        <WPrice :bulk="!g.unit" :chaos="row.chaos" :divine="divine" :thin="isThin(row.item) && thinTitle(row.item)" class="justify-end" />
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { WChip, WPrice, WIcon, WSkeleton, vItemTip } from '../ui'
import { ninjaIcon } from '../ui/game-icons'
import { ninjaArt } from '../market/ninja-icons'
import { priceGroup } from './data'
import { barWidth, rankTag } from './price-rows'
import type { Mechanic, PriceGroup } from './data'
import { isThin, thinTitle } from '../market/types'
import type { PriceItem } from '../market/types'

const props = withDefaults(defineProps<{
  mech: Mechanic
  items: PriceItem[]
  divine: number | null
  // Glance mode: only the first group (every group with glanceAll), this many rows.
  top?: number
  // Thin-market prices leave the lists and can't be best.
  skipThin?: boolean
}>(), { top: undefined, skipThin: false })

// A kind chip (beast family) narrows the groups that have kinds, before their limit.
const picked = ref<string | null>(null)
watch(() => props.mech.id, () => { picked.value = null })
const offKind = (g: PriceGroup) => (item: PriceItem) => picked.value != null && g.kindOf != null && g.kindOf(item) !== picked.value
// Thin is judged on the row priceGroup picked for a name (plain before 5L/6L),
// so a thin plain row drops the name rather than promoting a linked one.
const groups = computed(() => props.mech.groups.map(g => {
  const off = offKind(g)
  const rows = priceGroup(g, props.items, item => off(item) || (props.skipThin && isThin(item)))
  const thinOnly = props.skipThin && !rows.length && priceGroup(g, props.items, off).length > 0
  const pickedKind = g.kindOf ? g.kinds?.find(k => k.id === picked.value) : undefined
  // A day-one stand-in is listed (marked est.) but is never Best.
  const live = rows.filter(r => !r.item.day1)
  return { label: g.unit ? `${g.label} (per ${g.unit})` : g.label, unit: g.unit, rows, best: live[0], next: live[1], max: Math.max(0, ...(live.length ? live : rows).map(r => r.chaos)), unranked: g.unranked, thinOnly, kinds: g.kinds, picked: pickedKind }
}))
const shownGroups = computed(() => props.top == null
  ? groups.value
  : (props.mech.glanceAll ? glanceGroups() : groups.value.slice(0, 1)).map(g => ({ ...g, rows: g.rows.slice(0, props.top) })))
// Every group on the card, less the ones poe.ninja has no prices for yet
// (thin-only ones stay, with their note, as Best stops there): the first
// stays so the card never goes blank.
function glanceGroups () {
  const shown = props.items.length ? groups.value.filter(g => g.rows.length || g.thinOnly) : []
  return shown.length ? shown : groups.value.slice(0, 1)
}
// Thaumaturgic Flux levels 1 to 7 have no art in the item data: they borrow level 20's.
function rowIcon (item: PriceItem): string | undefined {
  return ninjaIcon(item.type, item.name) ?? ninjaArt(item.type, item.name) ??
    (/ \(Level \d+\)$/.test(item.name) ? ninjaIcon(item.type, item.name.replace(/\(Level \d+\)$/, '(Level 20)')) ?? undefined : undefined)
}
const EST_TITLE = "Estimate: poe.ninja has no price yet, so this is the last league's first-days price (or a guess from its filter tier)."
</script>

<style module>
.priceGrid { grid-template-columns: minmax(0, 1fr) minmax(68px, max-content); position: relative; isolation: isolate; }
/* The row's value fill: faint, behind the name and price, never over them. */
.fill { position: absolute; inset: 1px auto 1px 0; z-index: -1; background: linear-gradient(90deg, color-mix(in srgb, var(--w-accent) 16%, transparent), color-mix(in srgb, var(--w-accent) 7%, transparent)); border-right: 1px solid color-mix(in srgb, var(--w-accent) 30%, transparent); pointer-events: none; }
/* Long names ("Greater Incarnation of Dread's Head") wrap to a second line instead of being cut. */
.name { min-width: 0; }
.label { min-width: 0; overflow: hidden; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; line-height: 1.2; }
/* A tag ("Arachnid") stays on one line; the name gives way. */
.tag { flex-shrink: 0; white-space: nowrap; }
.kinds { display: flex; flex-wrap: wrap; gap: 4px; padding: 4px var(--w-pad) 6px; }
.kinds :global(.w-chip) { display: inline-flex; align-items: center; gap: 4px; }
.rank { flex-shrink: 0; font-size: var(--w-fs-caps); letter-spacing: 0.06em; text-transform: var(--w-caps-case); font-family: var(--w-caps-face); }
</style>
