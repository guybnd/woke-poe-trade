// Shadow mode at run time: our own PoE 2 filter built from the item data and
// today's poe.ninja prices at your strictness, with your PoE 2 changes on top
// (Guy's pick A: they apply to both), judged beside NeverSink's as loaded in
// the Loot filter tool. NeverSink stays the filter the game reads; nothing
// here writes a file.
import { computed, shallowRef, watch } from 'vue'
import { ITEMS_ITERATOR } from '@/assets/data'
import { usePoeninja } from '@/web/background/Prices'
import { parseFilter } from '../../parse'
import type { FilterDoc } from '../../parse'
import { applyEdits2 } from '../edits'
import type { Poe2LootState } from '../edits'
import { matchItem2 } from '../match'
import type { ItemFacts2 } from '../match'
import type { Loot2Store } from '../store'
import { readLists2 } from './lists2'
import type { Lists2, Poe2DataItem } from './lists2'
import { ownFilter2Text } from './own2'
import { judge2 } from './judge'
import type { Verdict2 } from './judge'
import { foldSweep, sweepSamples } from './sweep'
import type { Sample2, SweepRow } from './sweep'
import { recordLive } from './log'
import type { Judged, ShadowState } from './log'
import { liveKey } from './keys'

let lists: Lists2 | null = null
function readLists (): Lists2 | null {
  if (!lists) {
    const got = readLists2(ITEMS_ITERATOR('"namespace":"') as Iterable<Poe2DataItem>)
    // The data isn't in yet: try again next time.
    if (got.currency.length) lists = got
  }
  return lists
}

// Items judged per slice of the sweep, so the overlay never stalls.
const SLICE = 150

export function useShadow2 (main: Loot2Store, state: () => Poe2LootState, shadow: () => ShadowState) {
  const ninja = usePoeninja()

  // One price look per name for each price download.
  let memo = new Map<string, number | null>()
  let memoAt: number | null | undefined
  function priceOf (name: string): number | null {
    if (memoAt !== ninja.updatedAt.value) { memo = new Map(); memoAt = ninja.updatedAt.value }
    let p = memo.get(name)
    if (p === undefined) {
      p = ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ??
        ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: undefined })?.chaos ?? null
      memo.set(name, p)
    }
    return p
  }

  // Ours at your strictness: rebuilt when the level or prices change.
  const source = computed<FilterDoc | null>(() => {
    const l = readLists()
    if (!l) return null
    // Read so a new price download rebuilds it.
    void ninja.updatedAt.value
    return parseFilter(ownFilter2Text({ level: state().ns.level, lists: l, price: priceOf, divine: ninja.xchgRate.value ?? null }))
  })
  const doc = computed<FilterDoc | null>(() => source.value ? applyEdits2(source.value, state()) : null)

  function judge (facts: ItemFacts2): Verdict2 | null {
    const a = main.doc.value
    const b = doc.value
    if (!a || !b) return null
    return judge2(matchItem2(a, facts), matchItem2(b, facts))
  }

  // An item you checked in game (price check, Alt+F): judged and recorded.
  function logLive (facts: ItemFacts2, chaos: number | null, item?: { name: string, type?: string }): Verdict2 | null {
    const v = judge(facts)
    if (!v) return null
    const k = liveKey(facts, item)
    const row: Judged = { ...k, ns: v.ns, own: v.own, nsStep: v.nsStep, ownStep: v.ownStep, diff: v.diff }
    // Alt+F has no price of its own: stackables and waystones go by their name.
    const known = chaos ?? (facts.rarity === 'Normal' && facts.baseType && !k.key.startsWith('gear|') ? priceOf(facts.baseType) : null)
    recordLive(shadow(), row, known, Date.now())
    return v
  }

  // ---- sweep ----
  const sweep = shallowRef<SweepRow[] | null>(null)
  const sweepDone = shallowRef(0)
  const sweepTotal = shallowRef(0)
  const sweeping = shallowRef(false)
  let runId = 0
  let wanted = false

  // The area level the sweep judges at: the map you're in, or a T15's.
  const SWEEP_AREA = 80

  function runSweep (): void {
    wanted = true
    const a = main.doc.value
    const b = doc.value
    const l = readLists()
    if (!a || !b || !l) return
    const id = ++runId
    const samples = sweepSamples(l)
    const area = main.areaLevel.value ?? SWEEP_AREA
    const judged: Array<{ sample: Sample2, verdict: Verdict2 }> = []
    sweeping.value = true
    sweepDone.value = 0
    sweepTotal.value = samples.length
    let i = 0
    const step = () => {
      if (id !== runId) return
      const end = Math.min(samples.length, i + SLICE)
      for (; i < end; i++) {
        const s = samples[i]
        const facts = { ...s.facts, areaLevel: area }
        judged.push({ sample: s, verdict: judge2(matchItem2(a, facts), matchItem2(b, facts)) })
      }
      sweepDone.value = i
      if (i < samples.length) { setTimeout(step, 0); return }
      sweep.value = foldSweep(judged)
      sweeping.value = false
    }
    setTimeout(step, 0)
  }

  // A new strictness, NeverSink version, price download or change of yours
  // sweeps again, once the Shadow tab has asked for one.
  watch([() => main.doc.value, doc], () => {
    if (wanted) runSweep()
  })

  // Whether a row still disagrees: live rows by their last judging, sweep rows
  // by the last sweep. A row in neither is unknown and counts as open.
  function stillDiffers (key: string): boolean {
    const live = shadow().live.find(r => r.key === key)
    if (live) return live.diff != null
    const sw = sweep.value
    if (sw) return sw.some(r => r.key === key)
    return true
  }

  return { state: shadow, doc, judge, logLive, sweep, sweepDone, sweepTotal, sweeping, runSweep, stillDiffers, priceOf }
}

export type Shadow2 = ReturnType<typeof useShadow2>
