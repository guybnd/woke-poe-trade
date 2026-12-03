<template>
  <!-- woke: what each version of this unique is worth against a plain copy (WOKEPOET-901).
       One chip row under the verdict (Guy's pick A): each version's price, orange above the plain
       copy's and blue below, its multiplier dim after it; only versions there is data for; this copy's lit.
       A click searches that version with the check's own filters; again, back to the item's. -->
  <div v-if="list.length" :class="$style.line" data-unique-premiums data-goto-spot="unique-premiums" :title="tip">
    <span :class="$style.head">Worth vs plain</span>
    <button v-for="p in list" :key="p.key" type="button" :class="[$style.chip, lit(p) && $style.on]" :data-premium="p.key"
      :data-applies="p.applies || undefined" :data-active="active === p.key || undefined" :data-lit="lit(p) || undefined" :aria-pressed="active === p.key"
      :disabled="!canSearch(p)" @click="toggle(p)">
      {{ p.label }} <b :class="tone(p)" data-premium-price>{{ premiumPrice(p, fmt) }}</b> <span v-if="p.low != null" :class="$style.mult">{{ premiumText(p) }}</span>
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, shallowRef, useCssModule, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import type { ItemFilters, FilterOrGroup } from '@/web/price-check/filters/interfaces'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { isPoe2Data } from '@/assets/data'
import { agoPhrase, formatChaos, nowMinute } from '../ui/format'
import { priceLog } from './price-log'
import { searchLogKey } from './useCheckLog'
import {
  applyVariant, canSearchVariant, classifySearch, foulbornRows, premiumPrice, premiumsFor, premiumText, restoreVariant, snapshotVariant, unlinkedVariant,
  type Premium, type PremiumKey, type VariantSnapshot
} from './unique-premiums'
import { addUniqueRead, loadUniqueReads, readsOf, uniqueReads } from './unique-reads'

const props = defineProps<{
  item: ParsedItem
  league: string
  /** The price check's own filters and rows, which a chip's click sets. */
  filters: ItemFilters
  stats: FilterOrGroup[]
  /** What the listings on screen were searched with. */
  searched: { filters: ItemFilters, stats: FilterOrGroup[] } | null
}>()
const emit = defineEmits<{ (e: 'search'): void }>()

const { findPriceByQuery, findPricesByName, updatedAt, xchgRate } = usePoeninja()
const { selectedId } = useLeagues()
const game = isPoe2Data() ? 'poe2' : 'poe1'

// The app's price format: "45 c", "7.7 div" (PoE 2: exalts under a divine).
const style = useCssModule()
const fmt = (chaos: number) => formatChaos(chaos, xchgRate.value)

// The version a click searched, and the item's own filters to put back.
const active = shallowRef<PremiumKey | null>(null)
let own: VariantSnapshot | null = null
watch(() => props.item, () => { active.value = null; own = null })

// Orange above the plain copy, blue below, by the range's middle; plain colour at ×1 or with no plain price.
const tone = (p: Premium) => {
  if (p.low == null || p.high == null) return undefined
  const mid = (p.low + p.high) / 2
  return mid > 1 ? style.higher : mid < 1 ? style.lower : undefined
}
const lit = (p: Premium) => active.value ? active.value === p.key : p.applies
const canSearch = (p: Premium) => canSearchVariant(p, props.filters, props.stats)

function toggle (p: Premium) {
  if (active.value === p.key) {
    if (own) restoreVariant(props.filters, props.stats, own)
    active.value = null
    own = null
  } else {
    own ??= snapshotVariant(props.filters, props.stats)
    restoreVariant(props.filters, props.stats, own)
    applyVariant(p, props.filters, props.stats)
    active.value = p.key
  }
  emit('search')
}

onMounted(() => { loadUniqueReads().catch(() => {}) })

const ninja = computed(() => {
  // Read first, so the line fills in once prices load after the item opened.
  if (updatedAt.value == null || props.league !== selectedId.value) return null
  const id = getDetailsId(props.item)
  if (!id) return null
  const baseVariant = unlinkedVariant(id.variant)
  const row = (variant: string | undefined) => findPriceByQuery({ ns: id.ns, name: id.name, variant })
  const linked = (n: number) => row(baseVariant ? `${baseVariant}, ${n}L` : `${n}L`)
  return {
    baseVariant,
    plain: row(baseVariant),
    l6: game === 'poe1' ? linked(6) : null,
    l5: game === 'poe1' ? linked(5) : null,
    foulborn: game === 'poe1' ? findPricesByName(id.ns, `Foulborn ${id.name}`) : []
  }
})

const list = computed(() => {
  const it = props.item
  const n = ninja.value
  return premiumsFor({
    game,
    plain: n?.plain ?? null,
    l6: n?.l6 ?? null,
    l5: n?.l5 ?? null,
    foulborn: n?.foulborn ?? [],
    baseVariant: n?.baseVariant,
    reads: readsOf(it.info.refName, props.league, game, uniqueReads.value),
    item: {
      links: it.sockets?.linked ?? 0,
      corrupted: it.isCorrupted,
      foil: Boolean(it.isFoil),
      foulborn: Boolean(it.isFoulborn),
      sockets: it.runeSockets ?? 0
    },
    now: nowMinute.value,
    divine: xchgRate.value
  }, agoPhrase)
})

const tip = computed(() => {
  const lines = ['What each version of this unique sells for, against a plain copy (no 5 or 6 links, not corrupted, foil or Foulborn).']
  for (const p of list.value) lines.push(`${p.label} ${premiumPrice(p, fmt)}${p.low != null ? `, ${premiumText(p)} the plain price` : ''}: ${p.why}.`)
  if (list.value.some(p => p.source === 'ninja') && updatedAt.value) {
    const n = ninja.value
    const rows = [n?.plain, n?.l6, n?.l5].filter(Boolean).length + (n ? foulbornRows(n.foulborn, n.baseVariant).length : 0)
    lines.push(`poe.ninja: ${rows} rows of this unique, loaded ${agoPhrase(updatedAt.value)}.`)
  }
  if (list.value.some(p => p.applies)) lines.push('Lit: what this copy is.')
  lines.push("Click one to search that version; click it again for your item's own search. A search with no mods ticked adds that version's price here.")
  return lines.join('\n')
})

// A finished search of this unique by name with one property asked for: saved as
// that version's price (the price log has its verdict under the search's key).
watch(() => {
  const s = props.searched
  if (!s) return null
  const key = searchLogKey(s.filters.trade.league, s.filters, s.stats)
  const g = game === 'poe2' ? 'poe2' : undefined
  for (let i = priceLog.value.length - 1; i >= 0; i--) {
    const e = priceLog.value[i]
    if (e.key === key && e.game === g) return { e, s }
  }
  return null
}, (hit) => {
  if (!hit) return
  const what = classifySearch(hit.s.filters, hit.s.stats, game)
  if (!what) return
  addUniqueRead({
    ...(game === 'poe2' ? { g: 'poe2' as const } : {}),
    league: hit.e.league,
    name: props.item.info.refName,
    tag: what.tag,
    ...(what.s != null ? { s: what.s } : {}),
    fair: hit.e.fair,
    n: hit.e.n,
    ts: hit.e.ts
  })
})
</script>

<style lang="postcss" module>
.line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  font-size: calc(12.5px * var(--w-text-scale, 1));
  font-variant-numeric: tabular-nums;
  cursor: default;
}
.head {
  font-family: var(--w-head);
  letter-spacing: var(--w-head-track);
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-dim);
  margin-right: 2px;
}
.chip {
  white-space: nowrap;
  cursor: pointer;
  padding: 1px 7px;
  border: 1px solid var(--w-line-soft);
  border-radius: var(--w-radius-sm);
  background: var(--w-panel-2, transparent);
  color: var(--w-fg);

  & b { font-weight: 600; font-size: calc(12px * var(--w-text-scale, 1)); }
}
.higher { color: var(--w-higher); }
.lower { color: var(--w-lower); }
.mult { color: var(--w-dim); }
.chip:hover:not(:disabled) { border-color: var(--w-line); }
.chip:disabled { cursor: default; }
/* The version this copy is, or the one a click searched. */
.on {
  border-color: var(--w-gold);
  background: var(--w-panel-3);
}
</style>
