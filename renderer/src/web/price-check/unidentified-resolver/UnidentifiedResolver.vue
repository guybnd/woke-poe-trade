<template>
  <!-- woke: one slim line: the unique you picked (or the only one it can be), why on hover, and Change. -->
  <div v-if="strip" :class="$style.strip" data-testid="unid-guess">
    <img :src="strip.icon" :class="$style.stripIcon" alt="" />
    <span v-item-tip="{ name: strip.refName }" :class="$style.stripName">{{ strip.name }}</span>
    <span :class="$style.why" tabindex="0" data-testid="unid-guess-why" :title="strip.why">✓</span>
    <span class="flex-1" />
    <button type="button" :class="$style.change" data-testid="unid-guess-change" @click="listOpen = !listOpen">
      {{ listOpen ? 'Close' : 'Change' }}
    </button>
  </div>
  <div v-if="pickerShown" class="layout-column" data-testid="unid-picker">
    <div class="m-4 mb-2 py-1 px-2 bg-gray-900 rounded">
      {{ t('item.identification', [baseType]) }}
    </div>
    <!-- Always one line, empty when there's nothing to say, so the tiles never move under the mouse. -->
    <div :class="$style.note" data-testid="unid-guess-note" :aria-hidden="note ? undefined : 'true'">{{ note ?? '' }}</div>
    <!-- Empty tiles while the art is read: nothing to click until the order is final. -->
    <div v-if="!rows.length" class="grid grid-cols-2 gap-2 overflow-auto pb-4 px-4" data-testid="unid-picker-wait" aria-hidden="true">
      <div v-for="n in tileCount" :key="n" :class="$style.tile" class="bg-gray-700 rounded p-2"><div class="w-12" :style="iconBox" /></div>
    </div>
    <div v-else class="grid grid-cols-2 gap-2 overflow-auto pb-4 px-4">
      <div v-for="row in rows" :key="row.info.refName" class="flex">
        <button type="button" :class="[$style.tile, row.best && $style.best]" class="bg-gray-700 rounded flex gap-x-3 items-center p-2 w-full" @click="select(row.info, true)">
          <img :src="row.info.icon" class="w-12" :style="iconBox" alt="" />
          <div class="leading-tight text-left min-w-0 flex-1">
            <div v-item-tip="{ name: row.info.refName }">{{ row.info.name }}</div>
            <div :class="$style.sub">
              <span v-if="row.best">best match</span>
              <span v-if="row.price" class="ml-auto">{{ row.price }}</span>
            </div>
          </div>
        </button>
      </div>
    </div>
  </div>
  <div v-else-if="strip && listOpen" :class="$style.list" data-testid="unid-guess-list">
    <button v-for="row in rows" :key="row.info.refName" type="button"
      :class="[$style.row, row.info.refName === currentRef && $style.on]" @click="select(row.info, true)">
      <img :src="row.info.icon" alt="" />
      <span v-item-tip="{ name: row.info.refName }" class="flex-1 min-w-0 truncate text-left">{{ row.info.name }}</span>
      <span v-if="row.price">{{ row.price }}</span>
      <span :class="$style.tag">{{ row.best ? 'match' : '' }}</span>
    </button>
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType, computed, onScopeDispose, ref, shallowRef, watch } from 'vue'
import { useI18n } from '@/web/i18n'
import { BaseType, ITEMS_ITERATOR, isPoe2Data } from '@/assets/data'
import { ItemRarity, ParsedItem, makeIdentifiedUnique } from '@/parser'
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'
import { usePoeninja, displayRounding } from '@/web/background/Prices'
import { exactDetailsId } from '../trends/getDetailsId'
import { hostRequest } from '@/web/woke/shared/host'
import { useUnidPrice } from '@/web/woke/shared/price'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
import { narrowByInfluence } from '@/web/woke/shared/unique-influences'
import type { Poe2UnidRules } from './poe2/rules'

const isLocalArt = (icon: string) => icon.startsWith('/images/poe2-art/')
// Main reads the art by url: a bundled picture needs this page's address.
const artUrl = (icon: string) => isLocalArt(icon) ? new URL(icon, location.href).href : icon

// poecdn icon links carry the item's size: /gen/image/<base64 of [.., .., { w, h }]>/...
function iconCells (url: string): { w: number, h: number } | null {
  const m = /\/gen\/image\/([A-Za-z0-9_-]+)/.exec(url)
  if (!m) return null
  try {
    const opts = (JSON.parse(atob(m[1].replace(/-/g, '+').replace(/_/g, '/'))) as unknown[])[2] as { w?: number, h?: number }
    return typeof opts.w === 'number' && typeof opts.h === 'number' ? { w: opts.w, h: opts.h } : null
  } catch {
    return null
  }
}

// The size the art is read at, or null for the plain list. PoE 1 reads one-slot
// items only (sockets and links are drawn over bigger art); PoE 2 also reads
// belts, armour and weapons up to 2x4. The candidates share a base, so a size.
function artCells (list: BaseType[], poe2: boolean): { w: number, h: number } | null {
  // Art shipped with the app (/images/poe2-art) has no size in its path: the item's.
  const sizes = list.map(c => iconCells(c.icon) ?? (isLocalArt(c.icon) && c.w && c.h ? { w: c.w, h: c.h } : null))
  const first = sizes[0]
  if (!first || !sizes.every(z => z != null && z.w === first.w && z.h === first.h)) return null
  if (first.w === 1 && first.h === 1) return first
  return poe2 && first.w <= 2 && first.h <= 4 ? first : null
}

// The art only suggests: the player picks, however clear the match (Guy, 24 Dec).
// 'unsure': the art was read but fits no unique clearly (a chat link, art half
// off the slot): no best match. 'best': the unique it shows, more than one when
// they share the same art.
type Guess = { state: 'reading' } | { state: 'none' } | { state: 'unsure' } | { state: 'best', names: string[] }

// How long the tiles wait for the art and the prices. An answer after that marks its tile where it is.
const HOLD_MS = 1500

export default defineComponent({
  directives: { itemTip: vItemTip },
  emits: ['identify'],
  props: {
    item: {
      type: Object as PropType<ParsedItem | null>,
      default: null
    }
  },
  setup (props, ctx) {
    const { findPriceByQuery, autoCurrency, initialLoading } = usePoeninja()
    const unidOf = useUnidPrice()
    // The unidentified item this check started from, and what was made of it.
    const origin = shallowRef<ParsedItem | null>(null)
    const made = shallowRef<{ item: ParsedItem, byYou: boolean } | null>(null)
    const guess = ref<Guess>({ state: 'none' })
    // The list's order (refNames), set once per item so no tile moves under the mouse. Null: not shown yet.
    const order = shallowRef<string[] | null>(null)
    let holdTimer: ReturnType<typeof setTimeout> | undefined
    const listOpen = ref(false)
    const baseType = computed(() => origin.value?.info.name ?? '')
    let ask = 0
    // PoE 2's ruling out (poe2/rules.ts), loaded the first time it's needed.
    const poe2 = isPoe2Data()
    const poe2Rules = shallowRef<Poe2UnidRules | null>(null)

    function isUnidUnique (item: ParsedItem | null): item is ParsedItem {
      return item != null && item.rarity === ItemRarity.Unique && item.isUnidentified && !item.info.unique
    }

    // Every unique on the base, for the Change list.
    const onBase = computed<BaseType[]>(() => {
      const from = origin.value
      if (!from) return []
      const baseType = from.info.refName
      const possible: BaseType[] = []
      for (const match of ITEMS_ITERATOR(JSON.stringify(baseType))) {
        if (match.namespace === 'UNIQUE' && match.unique!.base === baseType && !poe2Rules.value?.hidden(match.refName)) {
          // TODO currently ignoring variants
          if (!possible.some(unique => unique.refName === match.refName)) {
            possible.push(match)
          }
        }
      }
      return possible
    })
    // The ones it can be: "Shaper Item" and the like rule out the uniques that never carry it.
    // In PoE 2, the ones that can't drop are ruled out the same way. All ruled out: all stay.
    const candidates = computed<BaseType[]>(() => {
      const rules = poe2Rules.value
      const canDrop = rules ? onBase.value.filter(c => !rules.ruledOut(c.refName)) : onBase.value
      return narrowByInfluence(canDrop.length ? canDrop : onBase.value, origin.value?.influences ?? [])
    })

    function select (info: BaseType, byYou: boolean) {
      if (!origin.value) return
      const item = makeIdentifiedUnique(info, origin.value)
      made.value = { item, byYou }
      listOpen.value = false
      ctx.emit('identify', item)
    }

    function start (item: ParsedItem, id: number) {
      origin.value = item
      const list = candidates.value
      holdTimer = setTimeout(() => { if (id === ask) setOrder(true) }, HOLD_MS)
      if (list.length === 1) {
        setGuess({ state: 'none' })
        select(list[0], false)
        return
      }
      // Art it can't read (PoE 1 armour and weapons) gets the list.
      const cells = artCells(list, poe2)
      if (!cells) {
        setGuess({ state: 'none' })
        return
      }
      setGuess({ state: 'reading' })
      hostRequest('unid-art-guess', { itemText: item.rawText, candidates: list.map(c => ({ name: c.refName, icon: artUrl(c.icon) })), size: cells }, 10_000)
        .then(res => {
          if (id !== ask || origin.value !== item) return
          if (!res.ranked) {
            setGuess({ state: 'none' })
            return
          }
          // A weak match is no match: a wrong "best match" misleads more than none.
          const best = res.sure ? list.find(c => c.refName === res.ranked[0].name) : undefined
          const names = best ? list.filter(c => c.icon === best.icon).map(c => c.refName) : []
          // All of them share one art: marking every tile says nothing.
          setGuess(names.length && names.length < list.length ? { state: 'best', names } : { state: 'unsure' })
        })
        .catch(() => {
          if (id === ask && origin.value === item) setGuess({ state: 'none' })
        })
    }

    function priceText (chaos: number) {
      const p = autoCurrency(chaos)
      return `${displayRounding(p.min)}${p.currency === 'div' ? ' div' : p.currency === 'ex' ? ' ex' : 'c'}`
    }

    // poe.ninja's price, or for a unique whose hidden roll sets its price,
    // its saved unid trade price and none until checked: poe.ninja's one
    // price for it misleads (unid-prices.ts). That one still orders the list.
    function price (info: BaseType): { chaos: number, text: string | null } | null {
      if (!origin.value) return null
      const q = exactDetailsId(makeIdentifiedUnique(info, origin.value))
      const ninja = q ? findPriceByQuery(q)?.chaos : null
      if (VARIABLE_ITEMS.has(info.refName)) {
        const unid = unidOf(info.refName)
        return { chaos: unid?.chaos ?? ninja ?? 0, text: unid ? `${priceText(unid.chaos)} unid` : null }
      }
      if (!ninja) return null
      return { chaos: ninja, text: priceText(ninja) }
    }

    function isBest (info: BaseType): boolean {
      return guess.value.state === 'best' && guess.value.names.includes(info.refName)
    }

    // Best match first, then the priciest. Ruled out by influence: last.
    function setOrder (late = false) {
      if (order.value || !origin.value) return
      if (!late && (guess.value.state === 'reading' || initialLoading())) return
      const fits = new Set(candidates.value)
      order.value = onBase.value
        .map(info => ({ name: info.refName, out: fits.has(info) ? 0 : 1, best: isBest(info) ? 0 : 1, chaos: price(info)?.chaos ?? 0 }))
        .sort((a, b) => a.out - b.out || a.best - b.best || b.chaos - a.chaos)
        .map(r => r.name)
    }

    function setGuess (g: Guess) {
      guess.value = g
      setOrder()
    }

    const rows = computed(() => (order.value ?? []).flatMap(name => {
      const info = onBase.value.find(c => c.refName === name)
      return info ? [{ info, price: price(info)?.text ?? null, best: isBest(info) }] : []
    }))

    const pickerShown = computed(() => isUnidUnique(props.item) && origin.value === props.item && candidates.value.length > 1)

    const strip = computed(() => {
      const m = made.value
      if (!m || m.item !== props.item || onBase.value.length < 2) return null
      const why = m.byYou
        ? `Your pick of ${onBase.value.length} ${baseType.value} uniques`
        : (poe2 ? `The only ${baseType.value} unique that can drop` : `The only ${baseType.value} unique with this influence`)
      return { icon: m.item.info.icon, name: m.item.info.name, refName: m.item.info.refName, why }
    })

    const note = computed(() => {
      const g = guess.value
      if (g.state === 'reading') return 'Reading the art…'
      // The answer came after the tiles: its tile stays put, so say which.
      if (g.state === 'best' && rows.value.length && !rows.value[0].best) return `Best match: ${rows.value.filter(r => r.best).map(r => r.info.name).join(' or ')}`
      if (g.state === 'unsure') return 'Not clear from the art: pick one.'
      return null
    })

    watch(() => props.item, (item) => {
      if (made.value && item === made.value.item) return
      made.value = null
      listOpen.value = false
      origin.value = null
      order.value = null
      clearTimeout(holdTimer)
      if (!isUnidUnique(item)) {
        guess.value = { state: 'none' }
        return
      }
      const id = ++ask
      if (!poe2 || poe2Rules.value) {
        start(item, id)
        return
      }
      // PoE 2: its rules first (one fetch, the first time), then the same steps.
      guess.value = { state: 'reading' }
      import('./poe2/rules')
        .then(m => m.loadPoe2UnidRules())
        .then(r => { poe2Rules.value = r }, () => {})
        .finally(() => { if (id === ask && props.item === item) start(item, id) })
    }, { immediate: true })
    // Prices that finish loading during the wait: the order can be set.
    watch(() => initialLoading(), () => { setOrder() })
    onScopeDispose(() => { clearTimeout(holdTimer) })

    const { t } = useI18n()

    return {
      t,
      rows,
      // The icons' shape, held while they download.
      iconBox: computed(() => {
        const first = onBase.value[0]
        const cells = first && (iconCells(first.icon) ?? (first.w && first.h ? { w: first.w, h: first.h } : null))
        return { aspectRatio: cells ? `${cells.w} / ${cells.h}` : '1' }
      }),
      tileCount: computed(() => onBase.value.length),
      pickerShown,
      strip,
      note,
      listOpen,
      currentRef: computed(() => props.item?.info.refName),
      baseType,
      select
    }
  }
})
</script>

<style module>
.strip {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 3px 1rem;
  background: var(--w-pc-well, var(--w-panel-solid));
  border-bottom: 1px solid var(--w-line);
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
}
.stripIcon { width: 22px; height: 22px; }
.stripName { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--w-r-unique); font-family: var(--w-head); }
.why { flex: none; margin-left: -4px; color: var(--w-dim); cursor: help; }
.change { flex: none; color: var(--w-dim); font-size: var(--w-fs-sm); text-decoration: underline; text-underline-offset: 2px; }
.change:hover { color: var(--w-accent); }
/* One fixed line: the same height empty, reading or unsure. */
.note { margin: 0 1rem 0.5rem; height: calc(1.25rem * var(--w-text-scale, 1)); line-height: calc(1.25rem * var(--w-text-scale, 1)); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; color: var(--w-dim); font-size: var(--w-fs-sm); }
.tile { border: 1px solid transparent; }
.best { border-color: var(--w-accent); }
.sub { display: flex; min-height: 1.25em; line-height: 1.25; gap: 6px; color: var(--w-dim); font-size: var(--w-fs-sm); font-variant-numeric: tabular-nums; }
.list { display: flex; flex-direction: column; max-height: 16rem; overflow-y: auto; border-bottom: 1px solid var(--w-line); }
.row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 3px 1rem;
  border-bottom: 1px solid var(--w-line-soft);
  color: var(--w-fg);
  font-size: var(--w-fs-md);
  font-variant-numeric: tabular-nums;
}
.row:hover { background: var(--w-accent-soft); }
.row img { width: 24px; height: 24px; }
.on { box-shadow: inset 3px 0 0 var(--w-accent); }
.tag { width: 3rem; text-align: right; color: var(--w-dim); font-size: var(--w-fs-sm); }
</style>
