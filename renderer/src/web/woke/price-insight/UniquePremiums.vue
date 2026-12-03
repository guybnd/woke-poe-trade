<template>
  <!-- woke: what each version of this unique is worth against a plain copy (WOKEPOET-901).
       One chip row under the verdict (Guy's pick A): each version's price in gold with its currency icon,
       its multiplier dim after it; only versions there is data for; this copy's lit.
       A click searches that version with the check's own filters; again, back to the item's. -->
  <div v-if="list.length" ref="row" :class="[$style.line, !open && $style.shut]" data-unique-premiums data-goto-spot="unique-premiums" :data-open="open || undefined" :title="tip">
    <span ref="head" :class="$style.head">Worth vs plain</span>
    <!-- One line: the lit chip first, the rest that fit, then +N for the others (Guy, Dec 3). -->
    <button v-for="(p, i) in ordered" :key="p.key" ref="chips" type="button" :class="[$style.chip, lit(p) && $style.on, !open && i >= fit && $style.gone]" :data-premium="p.key"
      :data-applies="p.applies || undefined" :data-active="active === p.key || undefined" :data-lit="lit(p) || undefined" :aria-pressed="active === p.key"
      :aria-hidden="!open && i >= fit || undefined" :tabindex="!open && i >= fit ? -1 : undefined"
      :disabled="!canSearch(p)" @click="toggle(p)">
      {{ p.label }} <b :class="$style.price" data-premium-price><w-price :chaos="p.price" :divine="xchgRate" /><template v-if="fmt(p.priceHigh) !== fmt(p.price)">–<w-price :chaos="p.priceHigh" :divine="xchgRate" /></template></b> <span v-if="p.low != null" :class="$style.mult">{{ premiumText(p) }}</span>
    </button>
    <button v-if="open || fit < ordered.length" ref="more" type="button" :class="[$style.chip, $style.more, !open && fit >= ordered.length && $style.gone]" data-premium-more
      :aria-expanded="open" :title="open ? 'Back to one line' : 'Show all versions'" @click="open = !open">{{ open ? 'Less' : `+${ordered.length - fit}` }}</button>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import type { ItemFilters, FilterOrGroup } from '@/web/price-check/filters/interfaces'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { isPoe2Data } from '@/assets/data'
import { agoPhrase, formatChaos, nowMinute } from '../ui/format'
import { WPrice } from '../ui'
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
const fmt = (chaos: number) => formatChaos(chaos, xchgRate.value)

// The version a click searched, and the item's own filters to put back.
const active = shallowRef<PremiumKey | null>(null)
let own: VariantSnapshot | null = null
watch(() => props.item, () => { active.value = null; own = null; open.value = false })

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
  // The lit chip moves first; a keyed move drops keyboard focus, so put it back.
  const el = document.activeElement as HTMLElement | null
  if (el?.dataset.premium === p.key) void nextTick(() => chips.value.find(c => c.dataset.premium === p.key)?.focus())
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

// One line: the chip this copy is (or the one a click searched) first, then the rest in order.
// Chips that don't fit fold behind a +N chip; a click on it opens the row, Less closes it.
const ordered = computed(() => {
  const l = list.value
  const i = l.findIndex(lit)
  return i > 0 ? [l[i], ...l.slice(0, i), ...l.slice(i + 1)] : l
})
const open = shallowRef(false)
const fit = shallowRef(Infinity)
const row = ref<HTMLElement | null>(null)
const head = ref<HTMLElement | null>(null)
const chips = ref<HTMLElement[]>([])
const more = ref<HTMLElement | null>(null)
const GAP = 4
function measure () {
  const r = row.value
  if (!r || open.value) return
  const room = r.clientWidth
  // Natural widths: a chip squeezed by flex-shrink (scrollWidth is its content) plus its border.
  const natural = (el: HTMLElement) => el.scrollWidth + el.offsetWidth - el.clientWidth
  const byKey = new Map(chips.value.map(el => [el.dataset.premium, natural(el)]))
  const widths = ordered.value.map(p => byKey.get(p.key) ?? 0)
  const headW = head.value ? natural(head.value) + 2 + GAP : 0
  const all = widths.reduce((a, w) => a + w + GAP, headW) - GAP
  if (all <= room) { fit.value = widths.length; return }
  // Room for the +N chip, sized for the widest count it can show.
  const moreW = (more.value?.offsetWidth ?? 32) + GAP
  let used = headW
  let k = 0
  while (k < widths.length && used + widths[k] + moreW <= room) { used += widths[k] + GAP; k++ }
  fit.value = Math.max(1, k)
}
let ro: ResizeObserver | null = null
watch([row, head], ([r, h]) => {
  ro?.disconnect()
  if (!r) return
  ro ??= new ResizeObserver(() => measure())
  ro.observe(r)
  if (h) ro.observe(h)
  void nextTick(measure)
})
watch([ordered, open, more, () => fmt(1)], () => { void nextTick(measure) })
onBeforeUnmount(() => ro?.disconnect())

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
  border: 1px solid var(--w-chip-line);
  border-radius: var(--w-radius-sm);
  background: var(--w-chip-ground);
  color: var(--w-fg);
}
/* The price in gold with the game's currency icon (WPrice), like every price in the app. */
.price {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  font-weight: 600;
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-gold);
  vertical-align: middle;
  & img { width: calc(14px * var(--w-text-scale, 1)); height: calc(14px * var(--w-text-scale, 1)); }
}
.mult { color: var(--w-dim); }
.chip:hover:not(:disabled) { border-color: var(--w-frame-hi); }
.chip:disabled { cursor: default; }
/* One line until opened: chips past the fold stay laid out (to measure) but unseen. */
.line { position: relative; }
.shut { flex-wrap: nowrap; overflow: hidden; }
.gone {
  position: absolute;
  left: 0;
  top: 0;
  visibility: hidden;
  pointer-events: none;
}
.more { color: var(--w-dim); flex: none; }
/* Too narrow even for the lit chip: the head and that chip give way (ellipsis) so +N stays in reach. */
.shut .head, .shut .chip:not(.more) { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
/* The version this copy is, or the one a click searched. */
.on {
  border-color: var(--w-gold);
  background: var(--w-chip-on);
}
</style>
