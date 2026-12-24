// Each unique's base, level and mod lines for "a vs b" (price-compare.ts),
// per game, fetched the first time a compare is typed: PoE 1 from the
// tooltip's unique file, PoE 2 from its wiki pack (poe2/uniques.json).
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { liveJson } from '@/web/woke/app/live-json'
import { loadTipUniques } from '../../ui/tooltip/item-tip'
import { compareData } from './price-compare'
import type { CompareData, Poe1Unique } from './price-compare'

const poe2Uniques = liveJson('poe2/uniques.json', async (j: { uniques?: Parameters<typeof compareData>[1] }) => {
  const { shownLines } = await import('../../ui/tooltip/poe2/hidden-lines')
  return compareData(null, j.uniques ?? {}, shownLines)
})
const data = shallowRef<CompareData | null>(null)
let asked = false
let generation = 0
onSharedDataChange(() => { generation++; data.value = null; asked = false })

/** The loaded facts, or null while they load (asking starts the load). */
export function loadCompareData (): CompareData | null {
  if (!data.value && !asked) {
    asked = true
    const mine = generation
    const job = isPoe2Data()
      ? poe2Uniques.load()
      : loadTipUniques().then(u => compareData((u ?? {}) as Record<string, Poe1Unique>, null))
    job.then(d => { if (mine === generation) data.value = d }, e => { if (mine === generation) asked = false; console.warn('[search] compare data', e) })
  }
  return data.value
}
