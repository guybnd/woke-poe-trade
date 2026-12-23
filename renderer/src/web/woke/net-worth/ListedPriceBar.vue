<template>
  <!-- PoE 2's place text is longer: there the item, the suggestions and
       your own price each get a line (PoE 1: one row, its groups flat). -->
  <div v-if="listing" :class="[$style.bar, poe2 && $style.lines]" data-listed-bar>
    <div :class="poe2 ? $style.line : $style.flat">
    <span class="w-dim text-xs" data-listed-bar-where>{{ poe2 ? 'Listed in your public tab' : 'Listed at Faustus' }}</span>
    <span :class="$style.item" data-listed-bar-item>
      <img v-if="listing.icon" :src="listing.icon" alt="" :class="$style.icon">
      <span v-item-tip="saleTip(listing)" class="w-trunc">{{ saleName(listing) }}</span>
    </span>
    <span v-if="listing.tab" class="w-dim text-xs" :title="tabTitle(listing)" data-listed-bar-tab>in {{ listing.tab.name }}<template v-if="listing.tab.x != null && listing.tab.y != null"> · col {{ listing.tab.x + 1 }}, row {{ listing.tab.y + 1 }}</template></span>
    <template v-if="matches.length > 1">
      <WChip v-for="l in shownChips" :key="l.id" clickable :active="l.id === listing.id" :title="l.tab ? `In tab ${l.tab.name}${l.tab.x != null && l.tab.y != null ? `, col ${l.tab.x + 1}, row ${l.tab.y + 1}` : ''}` : undefined" @click="picked = l.id">{{ label(l.price) }}<template v-if="l.tab"> · {{ l.tab.name }}</template></WChip>
      <WChip v-if="moreChips" clickable :title="`${moreChips} more of your listings with this name. The price check can't tell which copy this is`" data-listed-bar-more @click="allChips = true">+{{ moreChips }} more</WChip>
    </template>
    <span v-else class="w-num" :class="$style.ask" data-listed-bar-ask>{{ label(listing.price) }}</span>
    <span v-if="target" class="w-warn text-xs" data-listed-bar-target>set {{ label(target) }}</span>
    </div>
    <span v-if="!poe2" :class="$style.sep" />
    <div :class="poe2 ? $style.line : $style.flat">
    <span v-if="suggest && !showUnder && !showMatch" class="w-dim text-xs" data-listed-bar-cheapest>Already the cheapest</span>
    <template v-if="suggest">
      <WButton v-if="showUnder" size="sm" :title="`Saves ${label(suggest.under)}, one step under the cheapest other listing, as this listing's new price on Net worth › Listed. ${changeIt}`" data-listed-bar-under @click="save(suggest.under)">Set {{ label(suggest.under) }} {{ poe2 ? '(under)' : '(under cheapest)' }}</WButton>
      <WButton v-if="showMatch" size="sm" :title="`Saves ${label(suggest.match)}, the cheapest other listing here, as this listing's new price on Net worth › Listed. ${changeIt}`" data-listed-bar-match @click="save(suggest.match)">Set {{ label(suggest.match) }} {{ poe2 ? '(match)' : '(match cheapest)' }}</WButton>
    </template>
    <span v-else class="w-dim text-xs">Search to get suggestions</span>
    </div>
    <div :class="poe2 ? [$style.line, $style.fields] : $style.flat">
    <input v-model.number="typed" type="number" min="0" step="any" :class="$style.input" aria-label="Your price" placeholder="Your price" @keydown.enter="saveTyped">
    <select v-model="typedCurrency" :class="$style.input" aria-label="Your price's currency">
      <option v-if="exalt" value="exalted">ex</option>
      <option v-else value="chaos">chaos</option>
      <option value="divine">div</option>
    </select>
    <WButton size="sm" :disabled="!((typed ?? 0) > 0)" title="Saves the price you typed as this listing's new price on Net worth › Listed" @click="saveTyped">Save</WButton>
    <WButton v-if="target" size="sm" variant="ghost" title="Clear the price you set" @click="clear">Clear</WButton>
    </div>
  </div>
</template>

<script setup lang="ts">
// The price check's foot when the checked item is one you have listed at
// Faustus (Guy's R1, 2026-11-24): set a new price from what the check found,
// or your own. It lands on the Listed row as a to-do; reprice in game.
// PoE 2: your listings are the public-tab items with a price note (stash
// sync, poe2-stash-store.ts), and prices under a divine are in exalts.
import { computed, shallowRef, watch } from 'vue'
import { AppConfig } from '@/web/Config'
import type { ParsedItem } from '@/parser'
import { WButton, WChip, vItemTip } from '../ui'
import { saleTip } from './sale-tip'
import { saleName } from './sales'
import type { Listing } from './faustus'
import { lastAsks } from '../price-insight/last-asks'
import { loadPending, pendingDoc } from './pending-store'
import { soldIds } from './pending'
import { cheapestDoc, loadCheapest, repricing, saveCheck, setTarget } from './cheapest-store'
import { checkFromAsks } from './cheapest'
import { saleChaos } from './sales'
import { asksAtMost, listingsFor, namesOfText, priceLabel, sameCopies, suggestions, targetOpen } from './listed-target'
import type { TargetPrice, TradeCurrency } from './listed-target'
import { isPoe2Data } from '@/assets/data'
import { isWarmItem } from '@/web/price-check/warm-state'
import { exaltChaos, exaltRateRaw } from '../ui/small-unit'
import { loadPoe2SaleTags, rates, saleUnit, sales } from './sales-store'
import { loadPoe2Stash, poe2Stash, poe2StashOn } from './poe2-stash-store'

const props = defineProps<{ item: ParsedItem }>()

// PoE 2 keeps its own league pick (woke.poe2).
const league = computed(() => (isPoe2Data() ? AppConfig().woke?.poe2?.leagueId : AppConfig().leagueId) ?? '')
const poe2 = isPoe2Data()
// PoE 2's small unit (exalts), unless the player shows chaos; PoE 1: none.
const exalt = computed(() => poe2 ? exaltChaos.value ?? null : null)
// An exalt in chaos whatever unit is shown, for comparing prices (PoE 1: none).
const exaltRate = computed(() => poe2 ? exaltRateRaw.value ?? null : null)
const label = (p: { amount: number, currency: string }) => priceLabel(p, saleUnit)
const changeIt = poe2 ? 'Change its note in your public tab in game' : 'Change it at Faustus in game'
watch(league, (l) => {
  if (!l) return
  loadPending(l).catch(() => {})
  loadCheapest(l)
  // The stash file (no site call): its finished sync feeds the listings.
  // Known off: nothing asked (unknown: main answers "off" from its prefs alone).
  if (poe2 && poe2StashOn.value !== false && poe2Stash.value?.league !== l) loadPoe2Stash(l).catch(() => {})
  // PoE 2's own orb tags (greater-exalted-orb...): their units and rates.
  if (poe2) loadPoe2SaleTags().catch(() => {})
}, { immediate: true })

const listings = computed(() => {
  const doc = pendingDoc.value
  if (!doc || doc.league !== league.value) return []
  const sold = soldIds(doc, sales.value)
  return doc.listings.filter(l => !sold.has(l.id))
})
// A Listed row's Reprice: the listing it opened this check for. Bound to the
// first item shown after the click; any later item clears it.
const REPRICE_MS = 10_000
const repricedFor = shallowRef<{ id: string, item: unknown } | null>(null)
watch(() => props.item, (item) => {
  // The price check's warm-up sample (warm-check.ts) isn't the check Reprice asked for.
  if (isWarmItem(item as object)) return
  const r = repricing.value
  if (r && r.league === league.value && Date.now() - r.at < REPRICE_MS) repricedFor.value = { id: r.id, item }
  else if (repricedFor.value?.item !== item) repricedFor.value = null
  repricing.value = null
}, { immediate: true })

// Your listings of the checked item. A check opened by name (a gem, a rolled
// unique) has no game text to match: Reprice's listing stands alone then.
const matches = computed(() => {
  const r = repricedFor.value?.item === props.item ? repricedFor.value.id : null
  const own = r ? listings.value.find(l => l.id === r) : undefined
  if (own) return [own]
  const names = namesOfText(props.item.rawText)
  if (!names) return []
  return sameCopies(props.item.rawText, listingsFor({ ...names, rarity: props.item.rarity, mapTier: props.item.mapTier, gemLevel: props.item.gemLevel }, listings.value))
})
const picked = shallowRef<string | null>(null)
// Copies the check can't tell apart: a few chips, the rest behind "+N more",
// so the listings above stay in view.
const CHIPS = 4
const allChips = shallowRef(false)
watch(() => props.item, () => { picked.value = null; typed.value = null; allChips.value = false })
const listing = computed(() => matches.value.find(l => l.id === picked.value) ?? matches.value[0] ?? null)
const shownChips = computed(() => {
  const m = matches.value
  if (allChips.value || m.length <= CHIPS + 1) return m
  const first = m.slice(0, CHIPS)
  const l = listing.value
  return l && !first.includes(l) ? [...first, l] : first
})
const moreChips = computed(() => matches.value.length - shownChips.value.length)

const target = computed(() => {
  const l = listing.value
  const t = l && cheapestDoc.value?.league === league.value ? cheapestDoc.value.targets?.[l.id] : undefined
  return l && targetOpen(t, l) ? t : null
})

const suggest = computed(() => {
  const a = lastAsks.value
  const l = listing.value
  if (!a || a.for !== props.item || !l || !a.chaos.length) return null
  return suggestions(a.chaos[0] * Math.max(1, l.stack), a.divine, a.cheapest, l.stack, exalt.value)
})
// Your listing already asks it (or less): no button for it.
const showUnder = computed(() => suggest.value != null && listing.value != null && !asksAtMost(listing.value, suggest.value.under, lastAsks.value?.divine ?? null, exaltRate.value, rates.value))
const showMatch = computed(() => suggest.value != null && listing.value != null && !asksAtMost(listing.value, suggest.value.match, lastAsks.value?.divine ?? null, exaltRate.value, rates.value))

// The listings this check loaded rank your price: Listed's Cheapest? column
// shows it (Guy, 2026-11-24: a search by name can't price rolls). Only for a
// listing this check is surely of: Reprice's, or one picked on a chip. A match
// by name alone may be another copy (other rolls, corrupted).
let ranked = ''
watch([lastAsks, listing], ([a, l]) => {
  if (!a || a.for !== props.item || !l || (a.total == null && !a.all)) return
  // Nothing loaded yet: no rank to give (a failed fetch would leave "1st").
  if (!a.loaded && !a.all) return
  if (!(repricedFor.value?.item === props.item || picked.value === l.id)) return
  // PoE 2 asks in exalts or other orbs: valued at today's rates (sales-store).
  const mine = saleChaos(l, poe2 ? { ...rates.value, ...(a.divine ? { divine: a.divine } : {}) } : a.divine ? { divine: a.divine } : {})
  if (mine == null) return
  const key = JSON.stringify([l.id, l.price, a.total, a.all, a.mine, a.chaos])
  if (key === ranked) return
  ranked = key
  const byName = props.item.rawText === 'VIRTUAL_ITEM'
  saveCheck(league.value, l.id, checkFromAsks(l, mine / Math.max(1, l.stack), a.chaos, a.mine, a.total, a.all, Date.now(), byName)).catch(() => {})
}, { immediate: true }) // this bar loads after the listings it ranks

// Empty until you type, so the box shows its hint.
const typed = shallowRef<number | null>(null)
const typedCurrency = shallowRef<TradeCurrency>('divine')
const small = computed<TradeCurrency>(() => exalt.value ? 'exalted' : 'chaos')
watch(listing, (l) => { if (l) typedCurrency.value = l.price.currency === small.value ? small.value : 'divine' }, { immediate: true })

function save (p: { amount: number, currency: TradeCurrency }) {
  const l = listing.value
  if (!l || !(p.amount > 0)) return
  const t: TargetPrice = { amount: p.amount, currency: p.currency, at: Date.now() }
  setTarget(league.value, l.id, t).catch(() => {})
}
function tabTitle (l: Listing) {
  const t = l.tab!
  const at = t.x != null && t.y != null ? `, column ${t.x + 1} and row ${t.y + 1} from the top left` : ''
  return poe2 ? `Your public stash tab "${t.name}"${at}. Stash sync reads it at most every hour` : `Your merchant tab "${t.name}"${at}, at Faustus`
}
function saveTyped () { save({ amount: typed.value ?? 0, currency: typedCurrency.value }) }
function clear () {
  const l = listing.value
  if (l) setTarget(league.value, l.id, null).catch(() => {})
}
</script>

<style module>
.bar { display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; padding: 6px var(--w-pad); border-top: 1px solid var(--w-line); background: var(--w-panel-solid); }
.ask { color: var(--w-gold); }
.item { display: inline-flex; align-items: center; gap: 4px; min-width: 0; max-width: 14em; }
.icon { width: 18px; height: 18px; object-fit: contain; flex: none; }
.sep { flex: 1; }
.lines { flex-direction: column; align-items: stretch; }
.line { display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; min-width: 0; }
.flat { display: contents; }
/* The field, its currency and Save the same height, so one line reads as one. */
.fields { align-items: stretch; }
.input { width: 6em; background: var(--w-panel-2); border: 1px solid var(--w-line); color: var(--w-fg); font: inherit; font-size: var(--w-fs-sm); padding: 1px 4px; }
select.input { width: auto; }
</style>
