// What the Loot tab does with one of its rows: the step it lands on, and why,
// in a few words. The Alt+F card and the Loot tab's row panel both say it.
import { computed, ref } from 'vue'
import type { Ref } from 'vue'
import { CSTEP_NAMES } from './currency-settings'
import type { CStep, CurrencySettings, ItemEdit, SectionMode } from './currency-settings'
import { ALL_CATEGORIES, kindOf, sectionMode } from './loot-sections'
import { faintOn, scaled, startCapped } from './loot-strictness'
import { fixedOf, forcedHidden, kindMin, normalMapFrom, normalMapOn, offSteps, pileWorth, sizeCutNow, slotWeight, stacksFor, startShows, stepOfPile, stepStarts } from './loot-steps'
import { isPoe2Loot, lootPriceText } from './loot-game'
import { withEdit } from './loot-item'
import type { CurrencyItem } from './loot-item'
import { NORMAL_MAP_CAT } from './map-classes'
import { PAGE_LABEL_FULL } from './page-names'
import { MODE_WORDS } from './section-modes'
import type { LootFilterStore } from './store'

type Get<T> = Readonly<Ref<T>>

// `raw`: the row with none of your edits. `stackN`: the pile it answers for.
// `drag`: a price bias being dragged, the item's and its section's, in %.
export function useLootAnswer (store: LootFilterStore, cfg: Get<CurrencySettings>, raw: Get<CurrencyItem | null>, stackN: Get<number>, drag = { item: ref<number | null>(null), sec: ref<number | null>(null) }) {
  const edit = computed<ItemEdit>(() => (raw.value && cfg.value.items[raw.value.name]) || {})
  const it = computed(() => raw.value && withEdit(raw.value, edit.value))
  const base = computed(() => edit.value.price ?? raw.value?.chaos ?? 0)
  const strictness = computed(() => store.doc.value?.strictness ?? null)
  const eff = computed(() => scaled(store.liveCurrency.value, strictness.value))
  const itemPct = computed(() => Math.round((edit.value.mult ?? 1) * 100))
  const secPct = computed(() => cfg.value.bias[it.value?.cat ?? ''] ?? 100)
  const ownRuler = computed(() => !!cfg.value.rulers[it.value?.cat ?? ''])
  const dragging = computed(() => drag.item.value != null || drag.sec.value != null)
  // What the price counts for: the item's bias, and while the section's drags,
  // the change from where its steps are now (a bias moves them the other way).
  const liveMult = computed(() => (drag.item.value ?? itemPct.value) / 100 * (drag.sec.value != null ? drag.sec.value / secPct.value : 1))
  const catName = computed(() => ALL_CATEGORIES.find(x => x.id === it.value?.cat)?.name ?? 'Other')
  // Its section's mode, its default included (boss-only uniques, Exceptional
  // gems: Always), as the Loot tab shows it.
  const secMode = computed(() => it.value ? sectionMode(cfg.value, it.value.cat) : 'auto')
  // A jewel row's fixed step (no price) reads as Always, or Off for step 0.
  const fixed = computed(() => it.value ? fixedOf(it.value, edit.value, secMode.value as SectionMode) : undefined)
  // A step set by hand (1 to 5) is Always show at that step.
  const mode = computed(() => edit.value.step === 0 || fixed.value === 0 ? 'off' : (edit.value.supply === 1 && edit.value.step == null) || (edit.value.step ?? 0) > 0 || fixed.value != null ? 'always' : 'auto')
  // The layer that decides this item: the item when it has its own say, else
  // its section when that has, else All loot.
  const layer = computed(() => {
    const cat = it.value?.cat ?? ''
    const e = edit.value
    if (e.mult != null || e.price != null || e.look || e.step != null || mode.value === 'always' || e.min) return 'item'
    const c = cfg.value
    if (c.catMode[cat] != null || sectionMode(c, cat) !== 'auto' || c.rulers[cat] || c.bias[cat] != null || c.offBy[cat] != null) return 'sec'
    return 'all'
  })
  const stacks = computed(() => it.value ? stacksFor(it.value, eff.value) : [null, null, null, null, null])
  const off = computed(() => it.value ? offSteps(it.value, eff.value) : [])
  const now = computed<CStep>(() => stepOfPile(stacks.value, stackN.value, off.value))
  const starts = computed(() => stepStarts(eff.value, it.value?.cat ?? ''))
  // The size cut in force (Strict and up, or set on): a big base counts for
  // less, so the steps here and the filter's agree.
  const cut = computed(() => it.value && edit.value.step == null && fixed.value == null ? sizeCutNow(it.value, eff.value) : 1)
  // Who turns a step off for this item: its section, its page, or All loot.
  const offWho = computed(() => {
    const c = it.value?.cat ?? ''
    if (cfg.value.offBy[c]) return catName.value
    const k = kindOf(c)
    return cfg.value.offBy[k] ? PAGE_LABEL_FULL[k] : 'All loot'
  })
  // Per slot: under Small's price times its slots, nothing shows.
  const slotFloor = computed(() => eff.value.slotV === 1 && it.value && it.value.type !== 'gold' ? starts.value[0] * slotWeight(it.value) : 0)
  // The step its worth reaches, turned off or not.
  function rawStepAt (v: number): CStep {
    for (let s = 5; s >= 1; s--) if (v >= starts.value[s - 1]) return s as CStep
    return 0
  }
  // The step a worth gets by price alone (a step turned off hides it).
  function stepAt (v: number): CStep {
    const s = v < slotFloor.value ? 0 : rawStepAt(v)
    return off.value.includes(s) ? 0 : s
  }
  // Drops never stack past a full stack; a stash pile can, and the rules
  // count it as a full stack.
  const pile = computed(() => Math.max(1, Math.min(stackN.value, it.value?.full ?? 1)))
  // What this pile counts for, with the bias being dragged.
  const liveWorth = computed(() => {
    const i = it.value
    return i ? pileWorth({ chaos: base.value * liveMult.value * sizeCutNow(i, eff.value), full: i.full }, pile.value, eff.value.from[1]) : 0
  })
  // While the bias drags, the step its price would get; else what the rules give it.
  const shown = computed<CStep>(() => dragging.value && mode.value === 'auto' && secMode.value !== 'off' && edit.value.step == null ? stepAt(liveWorth.value) : now.value)
  const pileStep = computed<CStep>(() => dragging.value ? rawStepAt(liveWorth.value) : stepOfPile(stacks.value, stackN.value))
  const isFaint = computed(() => !!it.value && faintOn(startCapped(store.liveCurrency.value, strictness.value), strictness.value) && !forcedHidden(it.value, cfg.value))
  const secHides = computed(() => secMode.value === 'off' && stacks.value.every(k => k == null))
  // A normal map row follows the Maps slider.
  const normalMap = computed(() => it.value?.cat === NORMAL_MAP_CAT)

  const verdict = computed(() => {
    const s = shown.value
    if (normalMap.value) return s !== 0 ? 'Shows' : 'Hidden'
    if (mode.value === 'off' || secHides.value) return 'Hidden'
    if (s !== 0) return `Shows · ${CSTEP_NAMES[s]}`
    return pileStep.value === 0 && isFaint.value ? 'Faint' : 'Hidden'
  })
  const names = (xs: number[]) => xs.map(n => CSTEP_NAMES[n]).join(xs.length === 2 ? ' and ' : ', ')
  const biased = computed(() => liveMult.value !== 1 || secPct.value !== 100)
  // A normal map the Maps slider hides, not its own switch or price.
  const underSlider = computed(() => normalMap.value && edit.value.step == null && cfg.value.mapNormal !== 'auto' && !!it.value && !normalMapOn(it.value.name, cfg.value))
  // Why it lands where it does, terse.
  const whyLine = computed(() => {
    const i = it.value
    if (!i) return ''
    if (mode.value === 'off') return 'Always hide'
    if (secHides.value) return `${catName.value}: Always hide`
    const s = shown.value
    if (fixed.value != null) return s ? `Set step: ${CSTEP_NAMES[s]} (no price can judge it)` : ''
    if (edit.value.step != null) return s ? `Set to ${CSTEP_NAMES[s]}` : ''
    const w = `Counts ${lootPriceText(liveWorth.value)}${[biased.value ? 'bias' : '', cut.value < 1 ? `${i.size} size cut` : ''].filter(Boolean).map((x, n) => n ? ` and ${x}` : ` with ${x}`).join('')}`
    const byPrice = rawStepAt(liveWorth.value)
    if (s !== 0 && (byPrice === 0 || off.value.includes(byPrice))) return `${startShows(i, eff.value) ? 'League start' : 'Always show'}: at least ${CSTEP_NAMES[s]}`
    if (s !== 0) return `${w} → ${CSTEP_NAMES[s]}`
    const p = pileStep.value
    if (p !== 0) return `${w} → ${CSTEP_NAMES[p]}, which ${offWho.value} turns off`
    if (underSlider.value) {
      const from = normalMapFrom(cfg.value)
      return `${isPoe2Loot() ? 'Waystones' : 'Normal maps'} ${from > 16 ? 'are all hidden' : `show from tier ${from}`}`
    }
    if (forcedHidden(i, eff.value)) return 'Hidden unless you turn it on'
    // Clears Small's price, but not what its size, or a card or unique, needs.
    const least = kindMin(i, eff.value)
    const over = byPrice === 0 ? 0 : Math.max(slotFloor.value, least)
    const need = over <= liveWorth.value ? `Small (${lootPriceText(starts.value[0])})` : over === least ? `the ${lootPriceText(least)} ${kindOf(i.cat) === 'uniques' ? 'a unique' : 'a card'} needs at this Strictness` : `Small for its size (${lootPriceText(over)})`
    return `${w}, under ${need}${isFaint.value ? ': faint' : ''}`
  })
  // What decides it: the item's own say, its section's, or All loot.
  const decides = computed(() => {
    const i = it.value
    if (!i) return ''
    const e = edit.value
    if (underSlider.value) return `the ${isPoe2Loot() ? 'Waystones' : 'Maps'} slider`
    if (layer.value === 'item') {
      const bits = [mode.value === 'always' && e.supply === 1 ? 'Always show' : '', e.price != null ? `your ${lootPriceText(e.price)} price` : '', e.mult != null ? `your ${itemPct.value}% bias` : '',
        e.step != null && e.step !== 0 ? `set to ${CSTEP_NAMES[e.step]}` : '', e.step === 0 ? 'Always hide' : '', e.min ? 'Collecting' : '', e.supply != null && e.supply > 1 ? `always from a stack of ${e.supply}` : '', e.look ? 'a custom look' : '']
      return `${i.name} (${bits.filter(Boolean).join(', ') || 'your settings'})`
    }
    if (layer.value === 'sec') {
      const c = cfg.value
      const offBy = c.offBy[i.cat] ?? []
      const bits = [secMode.value !== 'auto' ? MODE_WORDS[secMode.value as keyof typeof MODE_WORDS] : '', ownRuler.value ? 'custom step prices' : '', c.bias[i.cat] != null ? `a ${secPct.value}% bias` : '', offBy.length ? `${names(offBy)} off` : '']
      return `${catName.value} (${bits.filter(Boolean).join(', ') || 'custom settings'})`
    }
    const offs = off.value.filter(x => x > 0)
    return shown.value === 0 && offs.length ? `${offWho.value} (${names(offs)} off)` : 'All loot'
  })

  return { edit, it, base, eff, itemPct, secPct, ownRuler, dragging, liveMult, catName, secMode, fixed, mode, layer, stacks, off, now, starts, cut, offWho, slotFloor, stepAt, pile, liveWorth, shown, pileStep, isFaint, normalMap, verdict, whyLine, decides }
}
