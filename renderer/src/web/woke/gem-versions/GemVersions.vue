<template>
  <div v-if="versions.length > 1" :class="$style.wrap" data-gem-versions>
    <button type="button" :class="$style.fold" :aria-expanded="open" @click="open = !open">
      <WFoldCaret :open="open" />
      <span :class="$style.count">{{ versions.length }} versions</span>
      <!-- Folded (Guy's pick A, 2026-12-20): low, a range bar with a tick where
           your gem's price sits, high, then your price. -->
      <span v-if="!open && range" :class="$style.span" data-version-range>
        <w-price :chaos="range.low" :divine="divine" />
        <span :class="$style.rbar" :title="rangeTitle" aria-hidden="true"><i v-if="range.at != null" :style="{ left: `${range.at * 100}%` }" data-own-tick /></span>
        <w-price :chaos="range.high" :divine="divine" />
        <span v-if="range.own != null" class="w-faint" :class="$style.yours">yours <w-price :chaos="range.own" :divine="divine" /></span>
        <span class="sr-only">{{ rangeTitle }}</span>
      </span>
    </button>
    <table v-if="open" :class="$style.table">
      <thead>
        <tr>
          <th>Lv / Q</th>
          <th :class="$style.r">Clean</th>
          <th :class="$style.r">Corrupted</th>
          <th v-if="hasVaal" :class="$style.r">Vaal</th>
          <!-- Only the difference from your gem: the head names it on hover. -->
          <th :class="$style.r" :title="hasOwnPrice ? 'vs yours: the row\'s best price minus your gem\'s' : undefined" :aria-label="hasOwnPrice ? 'vs yours' : undefined" />
        </tr>
      </thead>
      <tbody>
        <!-- Your row: the gold edge of a picked row. The version you searched:
             the gold box. Both words stay on hover and for screen readers. -->
        <tr v-for="r of rows" :key="`${r.level}/${r.quality}`" :class="{ [$style.newLevel]: r.firstOfLevel, [$style.ownRow]: r.own }"
          :data-version-row="`${r.level}/${r.quality}`" :data-own="r.own || undefined" :data-searched="rowSearched(r) || undefined">
          <td :class="$style.lq" :title="lqTitle(r)" :aria-label="lqTitle(r) ? `${r.level}/${r.quality}, ${lqTitle(r)}` : undefined">{{ r.level }}/{{ r.quality }}</td>
          <template v-for="col of cols" :key="col">
            <WItemRow v-if="r[col]" as="td" :item="tipOf(r[col]!)" :art="false" action="pick"
              :class="[$style.cell, $style[col], { [$style.own]: r[col]!.own }]"
              :data-version="rowKey(r[col]!)"
              :aria-current="isSearched(r[col]!) ? 'true' : undefined"
              @pick="search(r[col]!)">
              <span :class="{ [$style.on]: isSearched(r[col]!) }"><w-price :chaos="r[col]!.chaos" :divine="divine" /></span>
            </WItemRow>
            <td v-else :class="$style.none" />
          </template>
          <td :class="[$style.r, $style.note]">
            <span v-if="!r.own && r.delta != null" :class="r.delta > 0 ? 'w-up' : r.delta < 0 ? 'w-down' : 'w-faint'">{{ signed(r.delta) }}</span>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script setup lang="ts">
import { computed, inject, shallowRef, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import type { ItemFilters } from '@/web/price-check/filters/interfaces'
import { AppConfig } from '@/web/Config'
import WPrice from '@/web/woke/ui/WPrice.vue'
import WItemRow from '@/web/woke/ui/WItemRow.vue'
import type { ItemTipRef } from '@/web/woke/ui/tooltip/item-tip'
import { versionFilters, type GemForms, type GemVersion } from './versions'
import { useGemVersions } from './useVersions'
import { versionRange, versionRows, type VersionRow } from './table'
import { formatChaos, formatSigned } from '../ui/format'
import { gemVersionsOpen as open } from './open'
import { rawClone } from '@/web/woke/raw-clone'
import WFoldCaret from '../ui/WFoldCaret.vue'

const props = defineProps<{
  item: ParsedItem
  filters: ItemFilters
}>()

// The price check's own search: runs on the next tick, with the filters a click set.
const runSearch = inject<() => void>('price-check-search', () => {})

const { forms, versions, divine } = useGemVersions(() => props.item, () => props.filters.trade.league)
const rows = computed(() => versionRows(versions.value))
const hasVaal = computed(() => versions.value.some(v => v.vaal))
const hasOwnPrice = computed(() => versions.value.some(v => v.own))
const cols = computed<Array<'clean' | 'corrupted' | 'vaal'>>(() => hasVaal.value ? ['clean', 'corrupted', 'vaal'] : ['clean', 'corrupted'])

function signed (n: number): string {
  return formatSigned(n, x => formatChaos(x, divine.value))
}

function rowSearched (r: VersionRow): boolean {
  return [r.clean, r.corrupted, r.vaal].some(v => v != null && isSearched(v))
}

const range = computed(() => versionRange(versions.value))
const rangeTitle = computed(() => {
  const r = range.value
  if (!r) return ''
  const span = `${formatChaos(r.low, divine.value)} to ${formatChaos(r.high, divine.value)}`
  return r.own != null ? `${span}, yours ${formatChaos(r.own, divine.value)}` : span
})

// The words the marks stand for, on hover and for screen readers.
function lqTitle (r: VersionRow): string | undefined {
  const words = [r.own ? 'yours' : '', rowSearched(r) ? 'searched' : ''].filter(Boolean)
  return words.length ? words.join(', ') : undefined
}

// The version as poe.ninja lists it, for its tooltip and item menu; the
// click's meaning goes at the bottom of the tooltip.
function tipOf (v: GemVersion): ItemTipRef | null {
  const gem = v.vaal ? forms.value?.vaal : forms.value?.base
  if (!gem) return null
  const note = isSearched(v) ? 'The search below'
    : v.own ? 'Click to search your gem again (1 trade search)'
      : 'Click to search this version (1 trade search)'
  return { name: gem.refName, type: 'SkillGem', variant: v.key, note }
}

function rowKey (v: GemVersion): string {
  return `${v.vaal ? 'V' : ''}${v.key}`
}

// The filters a row click sets. The copied gem's own row puts back the
// filters it was copied with (corrupted any, imbued, quality waiting at 20).
type VersionFields = Pick<ItemFilters, 'searchExact' | 'searchRelaxed' | 'gemLevel' | 'quality' | 'corrupted' | 'imbuedGem'>
function fieldsOf (f: ItemFilters): VersionFields {
  return rawClone({
    searchExact: f.searchExact,
    searchRelaxed: f.searchRelaxed,
    gemLevel: f.gemLevel,
    quality: f.quality,
    corrupted: f.corrupted,
    imbuedGem: f.imbuedGem
  })
}

let copied: VersionFields | null = null
// The row last clicked and what it set: "searched" while the filters stay so.
const clicked = shallowRef<{ key: string, set: string } | null>(null)
watch(() => props.item, () => {
  copied = fieldsOf(props.filters)
  clicked.value = null
}, { immediate: true })

function isSearched (v: GemVersion): boolean {
  const c = clicked.value
  return c != null && c.key === rowKey(v) && c.set === JSON.stringify(fieldsOf(props.filters))
}

function fieldsFor (v: GemVersion, gem: GemForms): VersionFields {
  if (v.own && copied) return rawClone(copied)
  const next = fieldsOf(versionFilters(props.filters, v, gem, AppConfig().useIntlSite))
  // Empower, Enlighten and Enhance have no quality box: don't add one.
  if (!props.filters.quality && v.quality <= 0) next.quality = undefined
  return next
}

// A click sets the price check's level, quality, corrupted and Vaal filters
// to the version and runs its search: one trade search, only on a click.
function search (v: GemVersion) {
  const f = forms.value
  if (!f || isSearched(v)) return
  Object.assign(props.filters, fieldsFor(v, f))
  clicked.value = { key: rowKey(v), set: JSON.stringify(fieldsOf(props.filters)) }
  runSearch()
}
</script>

<style module>
.wrap { display: grid; gap: 2px; font-size: var(--w-fs-sm); }
.fold {
  display: inline-flex; align-items: center; gap: 5px; justify-self: start;
  background: none; border: 0; padding: 1px 0; color: var(--w-dim); cursor: pointer;
}
.fold:hover, .fold:focus-visible { color: var(--w-fg); outline: none; }
.count { color: var(--w-fg); }
.table { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
.table th {
  text-align: left; font-weight: 400; color: var(--w-faint); padding: 1px 6px;
  border-bottom: 1px solid var(--w-line);
  font-size: var(--w-fs-caps); text-transform: var(--w-caps-case); letter-spacing: 0.06em; font-family: var(--w-caps-face);
}
.table td { padding: 2px 6px; border-bottom: 1px solid var(--w-line-soft); }
.table .r { text-align: right; }
.table tr.newLevel td { border-top: 1px solid var(--w-line); }
.lq { color: var(--w-fg); }
.table td.cell { width: auto; text-align: right; cursor: pointer; border-radius: 2px; }
.table td.cell > * { justify-content: flex-end; }
.table td.cell:hover { background: var(--w-chip-ground); box-shadow: inset 0 0 0 1px var(--w-line-strong); }
.corrupted, .vaal { color: var(--w-mod-corrupted); }
.none { color: var(--w-faint); opacity: 0.5; }
.span { display: inline-flex; align-items: center; gap: 6px; }
/* The range bar: low to high, a lit tick where your gem sits. */
.rbar { position: relative; display: block; width: 72px; height: 4px; border-radius: 2px; background: linear-gradient(90deg, #3d3220, #8a6d36); }
.rbar > i { position: absolute; top: -3px; bottom: -3px; width: 2px; margin-left: -1px; border-radius: 1px; background: var(--w-gold-hi); box-shadow: 0 0 4px var(--w-accent); }
.yours { display: inline-flex; align-items: center; gap: 3px; font-size: var(--w-fs-xs); }
/* Your row: the gold edge of a picked row. */
.table tr.ownRow td.lq { box-shadow: inset 2px 0 0 var(--w-accent); color: var(--w-gold-hi); }
.table td.own { color: var(--w-gold-hi); }
/* The version you searched: the gold box (as on Craft's tiers). */
.on { display: inline-flex; padding: 0 4px; border-radius: 2px; box-shadow: inset 0 0 0 1px var(--w-frame-hi); background: rgba(212, 166, 74, 0.12); color: var(--w-gold-hi); }
.note { font-size: var(--w-fs-xs); white-space: nowrap; }
</style>
