<template>
  <!-- woke: the guess from the art, with a way to change it (WOKEPOET-481). -->
  <!-- One slim line: the unique's name, a * whose hover says it was guessed (Guy, 2026-11-24), and Change. -->
  <div v-if="strip" :class="$style.strip" data-testid="unid-guess">
    <img :src="strip.icon" :class="$style.stripIcon" alt="" />
    <span v-item-tip="{ name: strip.refName }" :class="$style.stripName">{{ strip.name }}</span>
    <span v-if="!strip.byYou" :class="$style.star" tabindex="0" data-testid="unid-guess-star"
      :title="strip.why">*</span>
    <span v-else :class="$style.star" :title="strip.why">✓</span>
    <span class="flex-1" />
    <button type="button" :class="$style.change" data-testid="unid-guess-change" @click="listOpen = !listOpen">
      {{ listOpen ? 'Close' : 'Change' }}
    </button>
  </div>
  <div v-if="pickerShown" class="layout-column" data-testid="unid-picker">
    <div class="m-4 mb-2 py-1 px-2 bg-gray-900 rounded">
      {{ t('item.identification', [baseType]) }}
    </div>
    <div v-if="note" :class="$style.note" data-testid="unid-guess-note">{{ note }}</div>
    <div class="grid grid-cols-2 gap-2 overflow-auto pb-4 px-4">
      <div v-for="row in rows" :key="row.info.refName" class="flex">
        <button type="button" :class="[$style.tile, row.best && $style.best]" class="bg-gray-700 rounded flex gap-x-3 items-center p-2 w-full" @click="select(row.info, true)">
          <img :src="row.info.icon" class="w-12" alt="" />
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
import { defineComponent, PropType, computed, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { BaseType, ITEMS_ITERATOR, isPoe2Data } from '@/assets/data'
import { ItemRarity, ParsedItem, makeIdentifiedUnique } from '@/parser'
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'
import { usePoeninja, displayRounding } from '@/web/background/Prices'
import { exactDetailsId } from '../trends/getDetailsId'
import { hostRequest } from '@/web/woke/shared/host'
import { useUnidPrice } from '@/web/woke/shared/price'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
import { narrowByInfluence } from '@/web/woke/shared/unique-influences'
import { noteUnid, type UnidLast } from '@/web/woke/shared/unid-last'
import type { Poe2UnidRules } from './poe2/rules'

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
  const sizes = list.map(c => iconCells(c.icon))
  const first = sizes[0]
  if (!first || !sizes.every(z => z != null && z.w === first.w && z.h === first.h)) return null
  if (first.w === 1 && first.h === 1) return first
  return poe2 && first.w <= 2 && first.h <= 4 ? first : null
}

// 'unsure': the art was read but named no unique clearly (a chat link, art
// half off the slot): the picker, dearest first, with no best match.
type Guess = { state: 'reading' } | { state: 'none' } | { state: 'unsure' } | { state: 'ranked', order: string[] }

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
    const { findPriceByQuery, autoCurrency } = usePoeninja()
    const unidOf = useUnidPrice()
    // The unidentified item this check started from, and what was made of it.
    const origin = shallowRef<ParsedItem | null>(null)
    const made = shallowRef<{ item: ParsedItem, byYou: boolean } | null>(null)
    const guess = ref<Guess>({ state: 'none' })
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

    // For Ctrl+Space's "unid" card (shared/unid-last.ts).
    function record (how: UnidLast['how'], picked: string | null, order?: string[]) {
      const fits = candidates.value.map(c => c.refName)
      const rank = (n: string) => { const i = order?.indexOf(n) ?? -1; return i < 0 ? 999 : i }
      noteUnid({
        base: baseType.value,
        candidates: order ? [...fits].sort((a, b) => rank(a) - rank(b)) : fits,
        ruledOut: onBase.value.map(c => c.refName).filter(n => !fits.includes(n)),
        picked,
        how
      })
    }

    function select (info: BaseType, byYou: boolean) {
      if (!origin.value) return
      const item = makeIdentifiedUnique(info, origin.value)
      // A guess still on its way mustn't replace the user's own pick.
      if (byYou) {
        ask++
        record('you', info.refName)
      }
      made.value = { item, byYou }
      listOpen.value = false
      ctx.emit('identify', item)
    }

    function start (item: ParsedItem, id: number) {
      origin.value = item
      const list = candidates.value
      if (list.length === 1) {
        guess.value = { state: 'none' }
        record('only-one', list[0].refName)
        select(list[0], false)
        return
      }
      // Art it can't read (PoE 1 armour and weapons) gets the list.
      const cells = artCells(list, poe2)
      if (!cells) {
        guess.value = { state: 'none' }
        record('list', null)
        return
      }
      guess.value = { state: 'reading' }
      hostRequest('unid-art-guess', { itemText: item.rawText, candidates: list.map(c => ({ name: c.refName, icon: c.icon })), size: cells }, 10_000)
        .then(res => {
          if (id !== ask || origin.value !== item || props.item !== item) return
          if (!res.ranked) {
            guess.value = { state: 'none' }
            record('list', null)
            return
          }
          // A weak guess is no guess: a wrong "best match" misleads more than none.
          const order = res.ranked.map(r => r.name)
          const best = list.find(c => c.refName === order[0])
          if (!res.sure || !best) {
            guess.value = { state: 'unsure' }
            record('unsure', null)
            return
          }
          guess.value = { state: 'ranked', order }
          record('art', best.refName, order)
          select(best, false)
        })
        .catch(() => {
          if (id === ask && origin.value === item) guess.value = { state: 'none' }
        })
    }

    watch(() => props.item, (item) => {
      if (made.value && item === made.value.item) return
      made.value = null
      listOpen.value = false
      if (!isUnidUnique(item)) {
        origin.value = null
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

    // Best match first when the art was read, else the dearest first.
    const rows = computed(() => {
      const g = guess.value
      // Ruled out by influence: still in the Change list, last.
      const fits = new Set(candidates.value)
      const list = onBase.value.map(info => {
        const p = price(info)
        return { info, chaos: p?.chaos ?? 0, price: p?.text ?? null, best: false }
      })
      const out = (info: BaseType) => fits.has(info) ? 0 : 1
      if (g.state === 'ranked') {
        const rank = (name: string) => { const i = g.order.indexOf(name); return i < 0 ? 999 : i }
        list.sort((a, b) => out(a.info) - out(b.info) || rank(a.info.refName) - rank(b.info.refName))
        if (list.length) list[0].best = true
      } else {
        list.sort((a, b) => out(a.info) - out(b.info) || b.chaos - a.chaos)
      }
      return list
    })

    const pickerShown = computed(() => isUnidUnique(props.item) && origin.value === props.item && candidates.value.length > 1)

    const strip = computed(() => {
      const m = made.value
      if (!m || m.item !== props.item || onBase.value.length < 2) return null
      const byInfluence = candidates.value.length === 1
      const why = m.byYou
        ? `Your pick of ${onBase.value.length} ${baseType.value} uniques`
        : byInfluence
          ? (poe2 ? `The only ${baseType.value} unique that can drop` : `The only ${baseType.value} unique with this influence`)
          : `Guessed from the art: ${candidates.value.length} ${baseType.value} uniques compared`
      return { icon: m.item.info.icon, name: m.item.info.name, refName: m.item.info.refName, byYou: m.byYou, why }
    })

    const note = computed(() => {
      const g = guess.value
      if (g.state === 'reading') return 'Reading the art…'
      if (g.state === 'unsure') return 'Not clear from the art: pick one.'
      return null
    })

    const { t } = useI18n()

    return {
      t,
      candidates,
      rows,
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
.star { flex: none; margin-left: -4px; color: var(--w-dim); cursor: help; }
.change { flex: none; color: var(--w-dim); font-size: var(--w-fs-sm); text-decoration: underline; text-underline-offset: 2px; }
.change:hover { color: var(--w-accent); }
.note { margin: 0 1rem 0.5rem; color: var(--w-dim); font-size: var(--w-fs-sm); }
.tile { border: 1px solid transparent; }
.best { border-color: var(--w-accent); }
.sub { display: flex; gap: 6px; color: var(--w-dim); font-size: var(--w-fs-sm); font-variant-numeric: tabular-nums; }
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
