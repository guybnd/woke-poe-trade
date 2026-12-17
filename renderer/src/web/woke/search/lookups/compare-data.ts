// Each unique's base, level and mod lines for "a vs b" (price-compare.ts),
// per game, fetched the first time a compare is typed: PoE 1 from the
// tooltip's unique file, PoE 2 from its wiki pack (poe2/uniques.json).
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { loadTipUniques } from '../../ui/tooltip/item-tip'
import { compareData } from './price-compare'
import type { CompareData, Poe1Unique } from './price-compare'

const data = shallowRef<CompareData | null>(null)
let asked = false
onSharedDataChange(() => { data.value = null; asked = false })

/** The loaded facts, or null while they load (asking starts the load). */
export function loadCompareData (): CompareData | null {
  if (!data.value && !asked) {
    asked = true
    const job = isPoe2Data()
      ? fetch(dataFileUrl('poe2/uniques.json')).then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json() }).then(j => compareData(null, j.uniques ?? {}))
      : loadTipUniques().then(u => compareData((u ?? {}) as Record<string, Poe1Unique>, null))
    job.then(d => { data.value = d }, e => { asked = false; console.warn('[search] compare data', e) })
  }
  return data.value
}
